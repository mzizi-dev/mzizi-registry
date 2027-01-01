//! `mzizi-core` for a host that is not Rust.
//!
//! Both faces do one thing: take the name of a part and its input as JSON, and give back the answer
//! as JSON ([`mzizi_core::step`]). Nothing is kept between two calls.
//!
//! - Swift, Kotlin and anything else that can call C: `include/mzizi_core.h`.
//! - A browser: the WebAssembly module, which `mzizi-core.ts` in the registry loads.

#![cfg_attr(all(target_arch = "wasm32", not(feature = "parts")), no_std)]

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use std::ffi::{CStr, CString, c_char};

    /// One step of a part. Give the answer back to [`mzizi_core_free`].
    ///
    /// Null for either text, or a text that is not UTF-8, is answered with an `error` like any other
    /// wrong input.
    ///
    /// # Safety
    ///
    /// Each pointer is null or a text that ends in a zero byte and is not changed during the call.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn mzizi_core_step(
        part: *const c_char,
        input: *const c_char,
    ) -> *mut c_char {
        let text = |at: *const c_char| {
            if at.is_null() {
                return "";
            }
            // SAFETY: the caller promises a text that ends in a zero byte.
            // nosemgrep: rust.lang.security.unsafe-usage.unsafe-usage (the caller promises a C string, as SAFETY says)
            unsafe { CStr::from_ptr(at) }.to_str().unwrap_or_default()
        };
        // The answer is JSON, which writes a zero byte as an escape, so it always fits.
        CString::new(mzizi_core::step(text(part), text(input)))
            .unwrap_or_default()
            .into_raw()
    }

    /// Free an answer.
    ///
    /// # Safety
    ///
    /// `answer` is null or came from [`mzizi_core_step`], and is given back once.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn mzizi_core_free(answer: *mut c_char) {
        if !answer.is_null() {
            // SAFETY: the caller promises it is ours and is given back once.
            // nosemgrep: rust.lang.security.unsafe-usage.unsafe-usage (it is the pointer `mzizi_core_step` gave, as SAFETY says)
            drop(unsafe { CString::from_raw(answer) });
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub use native::{mzizi_core_free, mzizi_core_step};

/// The browser's side.
///
/// The page asks for memory with `alloc`, writes the name of the part and its input there one after
/// the other, and calls `step`. The answer starts with its length, in four bytes. When it has read
/// it, `done` gives all the memory back at once: nothing outlives a call, so there is nothing to keep
/// count of, and the allocator is a pointer that moves forward. That, and no `std`, is most of the
/// difference between this module and one of three times the size.
#[cfg(all(target_arch = "wasm32", not(feature = "parts")))]
mod page {
    extern crate alloc;

    use alloc::vec::Vec;
    use core::alloc::{GlobalAlloc, Layout};
    use core::arch::wasm32::{memory_grow, memory_size};
    use core::sync::atomic::{AtomicUsize, Ordering::Relaxed};

    const PAGE: usize = 65_536;

    /// Where the next memory comes from. Zero before the first.
    struct Forward(AtomicUsize);

    #[global_allocator]
    static MEMORY: Forward = Forward(AtomicUsize::new(0));

    unsafe extern "C" {
        /// The end of the module's own data, from the linker.
        static __heap_base: u8;
    }

    // SAFETY: each answer is past the one before it and inside memory the module has; a WebAssembly
    // module has one thread.
    unsafe impl GlobalAlloc for Forward {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            let from = match self.0.load(Relaxed) {
                0 => &raw const __heap_base as usize,
                at => at,
            };
            let at = from.next_multiple_of(layout.align());
            let Some(end) = at.checked_add(layout.size()) else {
                return core::ptr::null_mut();
            };
            let short = end.saturating_sub(memory_size(0) * PAGE);
            if short > 0 && memory_grow(0, short.div_ceil(PAGE)) == usize::MAX {
                return core::ptr::null_mut();
            }
            self.0.store(end, Relaxed);
            at as *mut u8
        }

        unsafe fn dealloc(&self, _: *mut u8, _: Layout) {}
    }

    /// A bug stops the module, and the page carries on with the form it already has.
    #[panic_handler]
    fn stop(_: &core::panic::PanicInfo<'_>) -> ! {
        core::arch::wasm32::unreachable()
    }

    /// Memory for `len` bytes.
    #[unsafe(no_mangle)]
    pub extern "C" fn alloc(len: usize) -> *mut u8 {
        Vec::with_capacity(len).leak().as_mut_ptr()
    }

    /// One step. The name of the part is the first `part` bytes at `at`, and its input the rest.
    ///
    /// # Safety
    ///
    /// `at` came from [`alloc`] with this length since the last [`done`], and was filled.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn step(at: *const u8, len: usize, part: usize) -> *const u8 {
        // SAFETY: the page promises it is ours and was filled.
        // nosemgrep: rust.lang.security.unsafe-usage.unsafe-usage (the page fills what `alloc` gave it, as SAFETY says)
        let given = unsafe { core::slice::from_raw_parts(at, len) };
        let (name, input) = given.split_at(part.min(len));
        let text = |bytes| core::str::from_utf8(bytes).unwrap_or_default();
        let answer = mzizi_core::step(text(name), text(input));
        let mut out = Vec::with_capacity(answer.len() + 4);
        out.extend_from_slice(&(answer.len() as u32).to_le_bytes());
        out.extend_from_slice(answer.as_bytes());
        out.leak().as_ptr()
    }

    /// The answer was read. Every pointer from before this is over.
    #[unsafe(no_mangle)]
    pub extern "C" fn done() {
        MEMORY.0.store(0, Relaxed);
    }
}

/// The server's side: every part, drawn ([`mzizi_roots::draw`]).
///
/// It is called the way the page's module is. It is never sent to a browser, so it keeps Rust's own
/// allocator and `std`, and gives each call's memory back itself.
#[cfg(all(target_arch = "wasm32", feature = "parts"))]
mod server {
    use std::cell::RefCell;

    thread_local! {
        /// What this call holds.
        static HELD: RefCell<Vec<Vec<u8>>> = const { RefCell::new(Vec::new()) };
    }

    fn hold(bytes: Vec<u8>) -> *mut u8 {
        HELD.with_borrow_mut(|held| {
            held.push(bytes);
            held.last_mut()
                .map_or(core::ptr::null_mut(), Vec::as_mut_ptr)
        })
    }

    /// Memory for `len` bytes.
    #[unsafe(no_mangle)]
    pub extern "C" fn alloc(len: usize) -> *mut u8 {
        hold(vec![0; len])
    }

    /// One part. Its name is the first `part` bytes at `at`, and its input the rest.
    ///
    /// # Safety
    ///
    /// `at` came from [`alloc`] with this length since the last [`done`], and was filled.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn step(at: *const u8, len: usize, part: usize) -> *const u8 {
        // SAFETY: the host promises it is ours and was filled.
        // nosemgrep: rust.lang.security.unsafe-usage.unsafe-usage (the host fills what `alloc` gave it, as SAFETY says)
        let given = unsafe { core::slice::from_raw_parts(at, len) };
        let (name, input) = given.split_at(part.min(len));
        let text = |bytes| core::str::from_utf8(bytes).unwrap_or_default();
        let answer = mzizi_roots::draw::draw(text(name), text(input));
        let mut out = Vec::with_capacity(answer.len() + 4);
        out.extend_from_slice(&(answer.len() as u32).to_le_bytes());
        out.extend_from_slice(answer.as_bytes());
        hold(out)
    }

    /// The answer was read. Every pointer from before this is over.
    #[unsafe(no_mangle)]
    pub extern "C" fn done() {
        HELD.with_borrow_mut(Vec::clear);
    }
}
