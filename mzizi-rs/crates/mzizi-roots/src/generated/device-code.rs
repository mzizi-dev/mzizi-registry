// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/device-code.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! DEVICE CODE — N2 primitive, Mzizi Roots.
//!
//! The device side of OAuth 2.0 Device Authorization (RFC 8628 §3.3): the user code (large,
//! monospace, read across a room), the short verification address, a QR code of the complete
//! address drawn on the device, a countdown, and a status line that is a polite live region.
//!
//! The one build of `contracts/ui/device-code.contract.json`. It draws one frame, from the time the app
//! gives it: a page's own script counts down, and an app that draws in Rust draws it again each second.
//!
//! Unstyled: `styles/pattern/mzizi-device-code.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::Json;

use super::qr_code::{self, QrEcc};
use crate::draw::Given;
use crate::event::Event;
use crate::kit::address;
use crate::node::{Node, el, render_to_string};

/// Where the pairing stands. A `Pending` code past `expires_at` shows as `Expired`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DeviceCodeStatus {
    /// Waiting for the person to approve on another device.
    #[default]
    Pending,
    /// Approved: the device is linked.
    Approved,
    /// The code lapsed.
    Expired,
    /// The person declined.
    Denied,
    /// The pairing failed.
    Error,
}

impl DeviceCodeStatus {
    /// Every one.
    pub const ALL: &[Self] = &[
        Self::Pending,
        Self::Approved,
        Self::Expired,
        Self::Denied,
        Self::Error,
    ];

    /// The `data-status` value.
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
            Self::Expired => "expired",
            Self::Denied => "denied",
            Self::Error => "error",
        }
    }
}

/// `Phone` for a hand-held or windowed screen; `Tv` for a screen read from across a room.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DeviceCodeSize {
    /// A hand-held or windowed screen.
    #[default]
    Phone,
    /// A screen read from across a room (10-foot UI).
    Tv,
}

impl DeviceCodeSize {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Phone, Self::Tv];

    /// The `data-size` value.
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Phone => "phone",
            Self::Tv => "tv",
        }
    }
}

/// The control's words, and the root's accessible name (as `DEVICE_CODE_TEXT` in TypeScript).
pub mod text {
    /// The root's accessible name.
    pub const LABEL: &str = "Link this device";
    /// Before the address.
    pub const GO_TO: &str = "On your phone, go to";
    /// Before the code.
    pub const ENTER: &str = "and enter this code";
    /// Before the spoken code.
    pub const SPOKEN_PREFIX: &str = "Code: ";
    /// Before the countdown.
    pub const EXPIRES_IN: &str = "Expires in ";
    /// Under the QR code.
    pub const SCAN: &str = "Or scan this with your phone's camera";
    /// The refresh control.
    pub const REFRESH: &str = "Get a new code";
    /// Said once the code has a minute or less left.
    pub const LAST_MINUTE: &str = "Less than a minute left to enter the code.";
}

// ─── Formatting ─────────────────────────────────────────────────────────────────────────────

/// The code as people read it: upper case, ASCII letters and digits only, in groups of four
/// (`ktqb4rmx` → `KTQB-4RMX`).
pub fn format_user_code(code: &str) -> String {
    let clean: Vec<char> = code
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .collect();
    clean
        .chunks(4)
        .map(|g| g.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("-")
}

/// The code for a screen reader: one character at a time, a pause between groups
/// (`K T Q B, 4 R M X`).
pub fn spoken_user_code(code: &str) -> String {
    format_user_code(code)
        .split('-')
        .map(|g| g.chars().map(String::from).collect::<Vec<_>>().join(" "))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The verification address without its scheme or a trailing slash: what a person types.
pub fn display_uri(uri: &str) -> String {
    let lower = uri.to_ascii_lowercase();
    let rest = if lower.starts_with("https://") {
        &uri[8..]
    } else if lower.starts_with("http://") {
        &uri[7..]
    } else {
        uri
    };
    rest.strip_suffix('/').unwrap_or(rest).to_owned()
}

/// Time left as `m:ss`, rounded up to the second; `0:00` once it has passed.
pub fn format_remaining(ms: i64) -> String {
    let s = if ms <= 0 { 0 } else { (ms + 999) / 1000 };
    format!("{}:{:02}", s / 60, s % 60)
}

/// The status the component shows: a `Pending` code whose time has passed is `Expired`.
pub fn effective_status(status: DeviceCodeStatus, remaining_ms: i64) -> DeviceCodeStatus {
    if status == DeviceCodeStatus::Pending && remaining_ms <= 0 {
        DeviceCodeStatus::Expired
    } else {
        status
    }
}

/// The live status message for a (shown) status and the time left.
pub fn status_message(status: DeviceCodeStatus, remaining_ms: i64) -> &'static str {
    match status {
        DeviceCodeStatus::Pending if remaining_ms <= 60_000 => text::LAST_MINUTE,
        DeviceCodeStatus::Pending => "Waiting for approval on your phone.",
        DeviceCodeStatus::Approved => "This device is linked.",
        DeviceCodeStatus::Expired => "This code has expired.",
        DeviceCodeStatus::Denied => "The request was declined.",
        DeviceCodeStatus::Error => "Something went wrong.",
    }
}

/// Unix milliseconds for an RFC 3339 time (`2026-10-07T12:10:00Z`, fractional seconds and a
/// `±hh:mm` offset allowed), or `None` when it does not parse.
pub fn rfc3339_to_unix_ms(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    let num = |from: usize, len: usize| -> Option<i64> {
        let part = s.get(from..from + len)?;
        if part.bytes().all(|c| c.is_ascii_digit()) {
            part.parse().ok()
        } else {
            None
        }
    };
    if b.len() < 20
        || b[4] != b'-'
        || b[7] != b'-'
        || !matches!(b[10], b'T' | b't' | b' ')
        || b[13] != b':'
        || b[16] != b':'
    {
        return None;
    }
    let (year, month, day) = (num(0, 4)?, num(5, 2)?, num(8, 2)?);
    let (hour, minute, second) = (num(11, 2)?, num(14, 2)?, num(17, 2)?);
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || minute > 59
        || second > 60
    {
        return None;
    }
    let mut i = 19;
    let mut millis = 0;
    if b.get(i) == Some(&b'.') {
        i += 1;
        let start = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == start {
            return None;
        }
        let frac = &s[start..i.min(start + 3)];
        millis = frac.parse::<i64>().ok()? * 10_i64.pow(3 - u32::try_from(frac.len()).ok()?);
    }
    let offset_min = match b.get(i) {
        Some(b'Z' | b'z') if i + 1 == b.len() => 0,
        Some(sign @ (b'+' | b'-')) if i + 6 == b.len() && b[i + 3] == b':' => {
            let m = num(i + 1, 2)? * 60 + num(i + 4, 2)?;
            if *sign == b'+' { m } else { -m }
        }
        _ => return None,
    };
    // Days from the civil date (Howard Hinnant's algorithm).
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let secs = days * 86_400 + hour * 3_600 + minute * 60 + second - offset_min * 60;
    Some(secs * 1_000 + millis)
}

// ─── The component ──────────────────────────────────────────────────────────────────────────

/// This component's contract (RFC-0006 clause grammar). WRITTEN BY `pnpm contracts:sync` from
/// `contracts/ui/device-code.contract.json`, the one contract the Astro, React and Rust builds
/// share: edit the contract file, never this copy. `tests/contracts_styled.rs` renders every state
/// the contract declares and evaluates every clause and check against the markup.
pub const CONTRACT: &str = r#"contract
  slot is "device-code"
  portal is "https://mzizi.dev/components/device-code"
  role is "group"
  label is "Link this device"
  class contains "bg-card"
  when default shows p "KTQB-4RMX"
  when default shows p "mukoko.com/link"
  when default shows span "9:42"
  when default shows span "Waiting for approval on your phone."
  when tv class contains "p-10"
  when last-minute shows span "Less than a minute left to enter the code."
  when lapsed shows button "Get a new code"
  when expired shows span "This code has expired."
  when expired shows button "Get a new code"
  when refresh-link shows a "Get a new code"
  when approved shows span "This device is linked."
  when denied shows span "The request was declined."
  when error shows span "Something went wrong."
  button "Get a new code" min_height 48
end"#;

/// What a person can do on a device code. The markup names each one: see [`crate::event`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// The control for a new code was pressed. With `refresh_href` it is a link and works by itself.
    Refresh,
}

impl Action {
    /// The action an event names, or `None` when it is not one of these.
    #[must_use]
    pub fn read(event: &Event<'_>) -> Option<Self> {
        Some(match event.action {
            "refresh" => Self::Refresh,
            _ => return None,
        })
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderProps {
    /// RFC 8628 `user_code`. Shown upper case in groups of four (`KTQB-4RMX`).
    pub user_code: String,
    /// RFC 8628 `verification_uri`: the short address a person types.
    pub verification_uri: String,
    /// RFC 8628 `verification_uri_complete`: the address with the code, drawn as the QR code.
    pub verification_uri_complete: String,
    /// When the code lapses, in Unix ms ([`rfc3339_to_unix_ms`] reads an RFC 3339 string).
    pub expires_at: i64,
    /// Where the pairing stands.
    pub status: DeviceCodeStatus,
    /// `Phone` or `Tv`.
    pub size: DeviceCodeSize,
    /// The time this frame is drawn at, in Unix ms.
    pub now: i64,
    /// Makes the refresh control a link to this address.
    pub refresh_href: Option<String>,
    /// Extra classes, passed through as the `class` attribute when not empty.
    pub class: String,
}

impl RenderProps {
    /// With what it cannot do without; the rest is at its default.
    #[must_use]
    pub fn new(
        user_code: impl Into<String>,
        verification_uri: impl Into<String>,
        verification_uri_complete: impl Into<String>,
        expires_at: i64,
        now: i64,
    ) -> Self {
        Self {
            user_code: user_code.into(),
            verification_uri: verification_uri.into(),
            verification_uri_complete: verification_uri_complete.into(),
            expires_at,
            status: DeviceCodeStatus::default(),
            size: DeviceCodeSize::default(),
            now,
            refresh_href: None,
            class: String::new(),
        }
    }
}

/// A time, as Unix ms or as RFC 3339 writes one.
fn time(given: Given<'_>, name: &str) -> Result<i64, Error> {
    match given.props.get(name) {
        Json::Int(ms) => Some(*ms),
        Json::Text(text) => rfc3339_to_unix_ms(text),
        _ => None,
    }
    .ok_or_else(|| Error::new(format!("{name} is not a time")))
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// The code, an address, `expiresAt` or `now` is missing, or a time is not one.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok(RenderProps {
        status: given.one_of("status", DeviceCodeStatus::ALL, DeviceCodeStatus::slug)?,
        size: given.one_of("size", DeviceCodeSize::ALL, DeviceCodeSize::slug)?,
        refresh_href: given.some("refreshHref"),
        class: given.or("class", ""),
        ..RenderProps::new(
            given.need("userCode")?,
            given.need("verificationUri")?,
            given.need("verificationUriComplete")?,
            time(given, "expiresAt")?,
            time(given, "now")?,
        )
    })
}

/// What a person types, the code to scan, and how long they have.
fn steps(props: &RenderProps, remaining: i64) -> Node {
    let uri = &props.verification_uri_complete;
    let qr = qr_code::picture(
        ("data-slot", "device-code-qr"),
        uri,
        &format!("QR code for {uri}"),
        QrEcc::M,
    );
    let line = |slot: &str, text: String| el("p").attr("data-slot", slot).text(text);
    Node::from(
        el("div")
            .attr("data-slot", "device-code-pending")
            .child(
                el("div")
                    .child(el("p").text(text::GO_TO))
                    .child(line(
                        "device-code-uri",
                        display_uri(&props.verification_uri),
                    ))
                    .child(el("p").text(text::ENTER))
                    .child(
                        line("device-code-user-code", format_user_code(&props.user_code))
                            .attr("aria-hidden", "true"),
                    )
                    .child(line(
                        "device-code-spoken",
                        format!(
                            "{}{}",
                            text::SPOKEN_PREFIX,
                            spoken_user_code(&props.user_code)
                        ),
                    ))
                    .child(
                        el("p")
                            .attr("data-slot", "device-code-countdown")
                            .text(text::EXPIRES_IN)
                            .child(
                                el("span")
                                    .attr("data-slot", "device-code-timer")
                                    .attr("role", "timer")
                                    .text(format_remaining(remaining)),
                            ),
                    ),
            )
            .child(qr.map(|qr| {
                el("figure")
                    .child(qr)
                    .child(el("figcaption").text(text::SCAN))
            })),
    )
}

/// The control for a new code: a link where there is an address, and a button where there is none.
fn refresh(href: Option<&str>) -> Node {
    let control = match href.and_then(address) {
        Some(href) => el("a").attr("href", href),
        None => el("button").attr("type", "button"),
    };
    Node::from(
        control
            .attr("data-slot", "button")
            .attr("data-variant", "default")
            .attr("data-size", "lg")
            .attr("data-device-code-refresh", "")
            .on("click", "refresh")
            .text(text::REFRESH),
    )
}

/// The device side of an RFC 8628 pairing: code, address, QR code, countdown and status.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let remaining = props.expires_at - props.now;
    let shown = effective_status(props.status, remaining);
    let pending = shown == DeviceCodeStatus::Pending;
    Node::from(
        el("div")
            .attr("data-slot", "device-code")
            .attr("data-portal", "https://mzizi.dev/components/device-code")
            .attr("data-status", shown.slug())
            .attr("data-size", props.size.slug())
            .attr("data-expires-at", props.expires_at)
            .attr("role", "group")
            .attr("aria-label", text::LABEL)
            .extra_class(&props.class)
            .child(pending.then(|| steps(props, remaining)))
            .child(
                el("p")
                    .attr("data-slot", "device-code-status")
                    .attr("role", "status")
                    .child(el("span").attr("aria-hidden", "true"))
                    .child(
                        el("span")
                            .attr("data-slot", "device-code-message")
                            .text(status_message(shown, remaining)),
                    ),
            )
            .child((shown != DeviceCodeStatus::Approved).then(|| {
                el("div")
                    .attr("data-slot", "device-code-ended")
                    .flag("hidden", pending)
                    .child(refresh(props.refresh_href.as_deref()))
            })),
    )
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}
