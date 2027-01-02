//! The components in `written/`, lowered by `mz` (RFC-0014 §6.7). Do not edit;
//! regenerate it with `mz build written/ --out <dir> --lib`.

// The runtime's helpers are emitted whole, a program may declare a `fn` it never calls
// or a `var` it never changes (MZ0924 is a warning), and `return` is how Mzizi returns.
// None of these is a defect, so an inherited `-D warnings` must not fail the build.
#![allow(unused, clippy::needless_return)]
#![no_std]
#![cfg_attr(not(feature = "page"), forbid(unsafe_code))]

#[macro_use]
extern crate alloc as std;

use std::string::{String, ToString as _};
use std::vec::Vec;

/// Where a trap happened, in the `.mz` source.
struct MzAt {
    file: &'static str,
    line: u32,
    col: u32,
    text: &'static str,
}

/// A trap stops the module.
#[cfg(all(target_arch = "wasm32", feature = "page"))]
#[cold]
fn mz_trap(_: &MzAt, _: &str) -> ! {
    core::arch::wasm32::unreachable()
}

#[cfg(not(all(target_arch = "wasm32", feature = "page")))]
/// RFC-0014 §6.7: a trap in a library panics, with the line a program would write.
#[cold]
fn mz_trap(at: &MzAt, what: &str) -> ! {
    panic!(
        "mz: trap MZ0991 at {}:{}:{}: {} in `{}`",
        at.file, at.line, at.col, what, at.text
    )
}

fn mz_add(a: i64, b: i64, at: &MzAt) -> i64 {
    match a.checked_add(b) {
        Some(v) => v,
        None => mz_trap(at, "integer overflow"),
    }
}

fn mz_sub(a: i64, b: i64, at: &MzAt) -> i64 {
    match a.checked_sub(b) {
        Some(v) => v,
        None => mz_trap(at, "integer overflow"),
    }
}

fn mz_mul(a: i64, b: i64, at: &MzAt) -> i64 {
    match a.checked_mul(b) {
        Some(v) => v,
        None => mz_trap(at, "integer overflow"),
    }
}

/// Truncates toward zero, as RFC-0013 §4.1 specifies.
fn mz_div(a: i64, b: i64, at: &MzAt) -> i64 {
    if b == 0 {
        mz_trap(at, "integer division by zero")
    }
    match a.checked_div(b) {
        Some(v) => v,
        None => mz_trap(at, "integer overflow"),
    }
}

/// Takes the sign of the dividend, as RFC-0013 §4.1 specifies. Only a zero divisor traps:
/// `int` minimum `% -1` is 0, which fits, so it is `wrapping_rem`'s exact answer.
fn mz_rem(a: i64, b: i64, at: &MzAt) -> i64 {
    if b == 0 {
        mz_trap(at, "integer division by zero")
    }
    a.wrapping_rem(b)
}

fn mz_neg(a: i64, at: &MzAt) -> i64 {
    match a.checked_neg() {
        Some(v) => v,
        None => mz_trap(at, "integer overflow"),
    }
}

fn mz_abs(a: i64, at: &MzAt) -> i64 {
    match a.checked_abs() {
        Some(v) => v,
        None => mz_trap(at, "integer overflow"),
    }
}

/// `x.pow(n)` on `int` (RFC-0013 §4.4, §14.2): `checked_pow` takes a `u32`, so a negative
/// `n` traps, and above `u32::MAX` only `0`, `1` and `-1` have an answer that fits.
fn mz_pow(x: i64, n: i64, at: &MzAt) -> i64 {
    if n < 0 {
        mz_trap(at, "negative exponent")
    }
    match u32::try_from(n) {
        Ok(n) => match x.checked_pow(n) {
            Some(v) => v,
            None => mz_trap(at, "integer overflow"),
        },
        Err(_) => match x {
            0 | 1 => x,
            -1 => {
                if n % 2 == 0 {
                    1
                } else {
                    -1
                }
            }
            _ => mz_trap(at, "integer overflow"),
        },
    }
}

/// `s.repeat(n)` (RFC-0013 §10): traps on a negative `n` or a result too long to hold.
fn mz_repeat(s: &str, n: i64, at: &MzAt) -> String {
    match mz_text_repeat(s, n) {
        Ok(v) => v,
        Err(what) => mz_trap(at, what),
    }
}

/// `s.split(sep)` (RFC-0013 §10): traps on an empty separator, which a literal one is
/// `MZ0915` for, so only a separator that is empty at run time gets here.
fn mz_split(s: &str, sep: &str, at: &MzAt) -> Vec<String> {
    match mz_text_split(s, sep) {
        Ok(v) => v,
        Err(what) => mz_trap(at, what),
    }
}

/// A value's text form (RFC-0013 §3.8), and its form inside a collection, where text is
/// quoted.
trait MzText {
    fn mz_text(&self) -> String;
    fn mz_text_in(&self) -> String {
        self.mz_text()
    }
}

impl MzText for i64 {
    fn mz_text(&self) -> String {
        mz_digits(*self)
    }
}

/// A whole number, as it is written.
fn mz_digits(n: i64) -> String {
    let mut out = String::new();
    let mut left = n.unsigned_abs();
    loop {
        out.insert(0, char::from(b'0' + (left % 10) as u8));
        left /= 10;
        if left == 0 {
            break;
        }
    }
    if n < 0 {
        out.insert(0, '-');
    }
    out
}

impl MzText for bool {
    fn mz_text(&self) -> String {
        String::from(if *self { "true" } else { "false" })
    }
}

impl MzText for String {
    fn mz_text(&self) -> String {
        self.clone()
    }
    fn mz_text_in(&self) -> String {
        mz_quote(self)
    }
}

// ---- collections (RFC-0013 §9) ----

/// A size as an `int`. No collection holds more than `i64::MAX` elements.
fn mz_len(n: usize) -> i64 {
    match i64::try_from(n) {
        Ok(v) => v,
        Err(_) => i64::MAX,
    }
}

/// `xs[i]` (RFC-0013 §3.7): the element, or `None` outside the list.
fn mz_index<T: Clone>(xs: &[T], i: i64) -> Option<T> {
    usize::try_from(i).ok().and_then(|u| xs.get(u)).cloned()
}

/// `xs[i] = v` (RFC-0013 §9.2): replaces the element, and traps outside the list (§4.3).
fn mz_set_index<T>(xs: &mut Vec<T>, i: i64, v: T, at: &MzAt) {
    match usize::try_from(i).ok().and_then(|u| xs.get_mut(u)) {
        Some(slot) => *slot = v,
        None => mz_trap(at, "index out of range"),
    }
}

/// `xs.slice(a, to = b)`: `None` when either end is outside the list or `a` is past `b`.
fn mz_slice<T: Clone>(xs: &[T], a: i64, b: i64) -> Option<Vec<T>> {
    let a = usize::try_from(a).ok()?;
    let b = usize::try_from(b).ok()?;
    if a > b {
        return None;
    }
    xs.get(a..b).map(|s| s.to_vec())
}

/// The value of an option a `when` above found there (RFC-0013 §8). The checker proves the
/// `None` arm is never taken, so it is a trap and not a default.
fn mz_there<T>(x: &Option<T>) -> &T {
    const AT: MzAt = MzAt {
        file: "mz",
        line: 0,
        col: 0,
        text: "is not none",
    };
    match x {
        Some(v) => v,
        None => mz_trap(
            &AT,
            "an option was none after it was found there, a bug in mz",
        ),
    }
}

/// A list with room for `n` elements, or a trap (§4.3) when that much cannot be held: the
/// allocation is asked for up front, so a list too long for memory is `MZ0991`, never the
/// allocator's abort or a capacity-overflow panic.
fn mz_vec_with<T>(n: usize, at: &MzAt) -> Vec<T> {
    let mut v = Vec::new();
    if v.try_reserve_exact(n).is_err() {
        mz_trap(at, "a list too long to hold in memory");
    }
    v
}

/// `range(a, to = b)` as a list: its length computed with checked arithmetic, and the
/// whole list reserved before it is filled.
fn mz_range(a: i64, b: i64, at: &MzAt) -> Vec<i64> {
    if b <= a {
        return Vec::new();
    }
    let n = match b.checked_sub(a).and_then(|n| usize::try_from(n).ok()) {
        Some(n) => n,
        None => mz_trap(at, "a list too long to hold in memory"),
    };
    let mut v = mz_vec_with(n, at);
    v.extend(a..b);
    v
}

/// `xs.map(f)`: as long as `xs`, its elements possibly larger, so reserved up front too.
fn mz_map<T, U>(xs: &[T], f: impl Fn(&T) -> U, at: &MzAt) -> Vec<U> {
    let mut v = mz_vec_with(xs.len(), at);
    v.extend(xs.iter().map(f));
    v
}

fn mz_filter<T: Clone>(xs: &[T], f: impl Fn(&T) -> bool) -> Vec<T> {
    xs.iter().filter(|x| f(x)).cloned().collect()
}

fn mz_count<T>(xs: &[T], f: impl Fn(&T) -> bool) -> i64 {
    mz_len(xs.iter().filter(|x| f(x)).count())
}

fn mz_any<T>(xs: &[T], f: impl Fn(&T) -> bool) -> bool {
    xs.iter().any(|x| f(x))
}

fn mz_all<T>(xs: &[T], f: impl Fn(&T) -> bool) -> bool {
    xs.iter().all(|x| f(x))
}

fn mz_first<T: Clone>(xs: &[T], f: impl Fn(&T) -> bool) -> Option<T> {
    xs.iter().find(|x| f(x)).cloned()
}

fn mz_fold<T, A>(xs: &[T], init: A, f: impl Fn(A, &T) -> A) -> A {
    xs.iter().fold(init, f)
}

/// A stable sort: elements with equal keys keep their order (RFC-0013 §9.4).
fn mz_sort_by<T: Clone, K: Ord>(xs: &[T], f: impl Fn(&T) -> K) -> Vec<T> {
    let mut v = xs.to_vec();
    v.sort_by_key(|x| f(x));
    v
}

fn mz_group_by<T: Clone, K: Ord>(
    xs: &[T],
    f: impl Fn(&T) -> K,
) -> ::std::collections::BTreeMap<K, Vec<T>> {
    let mut m = ::std::collections::BTreeMap::new();
    for x in xs {
        m.entry(f(x)).or_insert_with(Vec::new).push(x.clone());
    }
    m
}

/// An `int` sum traps on overflow, as `+` does.
fn mz_sum_int(xs: &[i64], at: &MzAt) -> i64 {
    let mut total = 0i64;
    for x in xs {
        total = mz_add(total, *x, at);
    }
    total
}

fn mz_join(xs: &[String], sep: &str) -> String {
    xs.join(sep)
}

/// Text inside a collection is quoted, with the escapes it was written with (§3.8).
fn mz_quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '{' => out.push_str("\\{"),
            '}' => out.push_str("\\}"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

impl<T: MzText> MzText for Vec<T> {
    fn mz_text(&self) -> String {
        let items: Vec<String> = self.iter().map(MzText::mz_text_in).collect();
        format!("[{}]", items.join(", "))
    }
}

impl<T: MzText> MzText for ::std::collections::BTreeSet<T> {
    fn mz_text(&self) -> String {
        let items: Vec<String> = self.iter().map(MzText::mz_text_in).collect();
        format!("[{}]", items.join(", "))
    }
}

impl<K: MzText, V: MzText> MzText for ::std::collections::BTreeMap<K, V> {
    fn mz_text(&self) -> String {
        let items: Vec<String> = self
            .iter()
            .map(|(k, v)| format!("{}: {}", k.mz_text_in(), v.mz_text_in()))
            .collect();
        format!("[{}]", items.join(", "))
    }
}

/// An option prints only inside a collection (§3.8): its value, or `none`.
impl<T: MzText> MzText for Option<T> {
    fn mz_text(&self) -> String {
        match self {
            Some(v) => v.mz_text_in(),
            None => String::from("none"),
        }
    }
}

// Text operations (RFC-0013 §10) that need more than one call to `std`. This file is
// compiled twice: as part of the compiler (`crate::text`), where its tests run, and
// verbatim inside every lowered program's `main.rs` (`crate::run`), so what the tests pin
// is what a program runs. It uses only `std`, and holds none of what §14.3 keeps out of
// the generated code.

/// `s.length()`: the number of Unicode scalar values, not bytes (RFC-0013 §10), so
/// `"héllo".length()` is `5`. A `String` holds at most `isize::MAX` bytes, so the count
/// always fits in an `i64` and the cast is exact.
pub fn mz_text_length(s: &str) -> i64 {
    s.chars().count() as i64
}

/// `s.repeat(n)`, or the trap's reason (RFC-0013 §4.3): a negative `n`, or a result longer
/// than a `String` can hold. Checking the length first keeps `str::repeat` from panicking
/// on a capacity overflow. A result that fits but cannot be allocated still stops the
/// process the way any allocation failure does; that is not a trap.
pub fn mz_text_repeat(s: &str, n: i64) -> Result<String, &'static str> {
    if n < 0 {
        return Err("negative repeat count");
    }
    // Above `usize::MAX` (a 32-bit target) only the empty text has a result that fits.
    let Ok(times) = usize::try_from(n) else {
        return if s.is_empty() {
            Ok(String::new())
        } else {
            Err("text too long")
        };
    };
    match s.len().checked_mul(times) {
        Some(total) if total <= isize::MAX as usize => Ok(s.repeat(times)),
        _ => Err("text too long"),
    }
}

/// `s[i]` (RFC-0013 §3.7, §10): the `i`th Unicode scalar value as a one-character text, or
/// `None` when `i` is negative or past the end. It walks the characters, so no byte index is
/// taken and no character is cut.
pub fn mz_text_index(s: &str, i: i64) -> Option<String> {
    let u = usize::try_from(i).ok()?;
    s.chars().nth(u).map(String::from)
}

/// `s.slice(a, to = b)` (RFC-0013 §10): the scalar values from `a` up to, not including,
/// `b`, or `None` when either end is negative or past the end, or `a` is past `b`. A slice
/// that starts and ends at the end of the text is empty, not `None`.
pub fn mz_text_slice(s: &str, a: i64, b: i64) -> Option<String> {
    let a = usize::try_from(a).ok()?;
    let b = usize::try_from(b).ok()?;
    let len = b.checked_sub(a)?;
    if b > s.chars().count() {
        return None;
    }
    Some(s.chars().skip(a).take(len).collect())
}

/// The byte offset of the first `t` in `s`, or `None`. Both are UTF-8, so a match starts and
/// ends between characters. It looks at each place in turn: `str`'s own search is about 4 KB
/// of a WebAssembly module, a quarter of what a component's rules may weigh.
pub fn mz_text_seek(s: &str, t: &str) -> Option<usize> {
    if t.is_empty() {
        return Some(0);
    }
    s.as_bytes()
        .windows(t.len())
        .position(|w| w == t.as_bytes())
}

/// `s.replace(t, by = with)` (RFC-0013 §10): every `t`, left to right, none overlapping. An
/// empty `t` is between every two characters and at both ends, as `str::replace` has it.
pub fn mz_text_replace(s: &str, t: &str, with: &str) -> String {
    let mut out = String::new();
    if t.is_empty() {
        out.push_str(with);
        for c in s.chars() {
            out.push(c);
            out.push_str(with);
        }
        return out;
    }
    let mut rest = s;
    while let Some(at) = mz_text_seek(rest, t) {
        let Some((before, after)) = rest.split_at_checked(at) else {
            break;
        };
        out.push_str(before);
        out.push_str(with);
        rest = after.strip_prefix(t).map_or("", |left| left);
    }
    out.push_str(rest);
    out
}

/// `s.find(t)` (RFC-0013 §10): the scalar-value index of the first occurrence of `t`, or
/// `None`. The byte offset of a match is always a character boundary; counting the
/// characters before it turns that into a scalar-value index. `""` is found at `0`.
pub fn mz_text_find(s: &str, t: &str) -> Option<i64> {
    let at = mz_text_seek(s, t)?;
    i64::try_from(s.char_indices().take_while(|&(i, _)| i < at).count()).ok()
}

/// `s.chars()` (RFC-0013 §10): one text per Unicode scalar value, in order.
pub fn mz_text_chars(s: &str) -> Vec<String> {
    s.chars().map(String::from).collect()
}

/// The same characters, each as the part of `s` it is, for a loop over them.
pub fn mz_text_each(s: &str) -> impl Iterator<Item = &str> {
    s.char_indices()
        .map(|(i, c)| s.get(i..i + c.len_utf8()).map_or("", |part| part))
}

/// `s.split(sep)` (RFC-0013 §10), or the trap's reason: an empty `sep` (a literal one is
/// `MZ0915`, §10, and this is the same fault met at run time). Every piece is kept, empty
/// ones included, as Python's `split(sep)` keeps them.
pub fn mz_text_split(s: &str, sep: &str) -> Result<Vec<String>, &'static str> {
    if sep.is_empty() {
        return Err("empty separator");
    }
    Ok(s.split(sep).map(String::from).collect())
}

/// `s.parse_int()` (RFC-0013 §10, RFC-0011 §4.2): an optional `-`, then one or more ASCII
/// digits, and a value that fits an `int`. `"0x10"`, `"1e2"`, `" 7 "`, `"1.5"`, `"+1"`, `""`
/// and `"-"` are `None`. The same rule as a query parameter's (`serve::decode_query`), which
/// a unit test checks.
pub fn mz_text_parse_int(s: &str) -> Option<i64> {
    let digits = match s.strip_prefix('-') {
        Some(rest) => rest,
        None => s,
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse::<i64>().ok()
}

pub mod checkbox;

pub mod texts;

pub mod input;

pub mod label;

pub mod mzizi_registration_card;

pub mod money;

pub mod registration;

pub mod progress;

pub mod separator;

pub mod site_icon;

pub mod site_icons;

pub mod skeleton;

pub mod spinner;

pub mod switch;

pub mod textarea;

pub mod toggle;

pub mod toggle_group;

pub mod mz_door;
pub use mz_door::{PARTS, draw, step};
