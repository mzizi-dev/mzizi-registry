// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n1-tokens/qr-code.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! QR CODE, Mzizi Roots.
//!
//! The one build of `contracts/ui/qr-code.contract.json`: a text as a QR code, drawn in one path. It is
//! made where the page is made and goes to no service, because what it holds is often a ticket or a way
//! to sign in. `qr-code.ts` draws the same squares for an app that has no server.
//!
//! Unstyled: `styles/pattern/mzizi-parts.css` draws it, dark on white in either theme, so that any
//! camera reads it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use qrcode::bits::Bits;
use qrcode::{Color, EcLevel, QrCode, Version};

use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// How much of the code can be dirty or torn and still be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QrEcc {
    /// 7%.
    L,
    /// 15%.
    #[default]
    M,
    /// 25%.
    Q,
    /// 30%.
    H,
}

impl QrEcc {
    /// Every level.
    pub const ALL: &[Self] = &[Self::L, Self::M, Self::Q, Self::H];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::L => "L",
            Self::M => "M",
            Self::Q => "Q",
            Self::H => "H",
        }
    }
}

/// The squares, row by row. `true` is dark.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrMatrix {
    /// How many to a side.
    pub size: usize,
    /// Every one of them.
    pub dark: Vec<bool>,
}

/// The squares of a text: its bytes, in the smallest code that holds them. Nothing where it is too long
/// for any.
#[must_use]
pub fn matrix(text: &str, ecc: QrEcc) -> Option<QrMatrix> {
    let level = match ecc {
        QrEcc::L => EcLevel::L,
        QrEcc::M => EcLevel::M,
        QrEcc::Q => EcLevel::Q,
        QrEcc::H => EcLevel::H,
    };
    (1..=40).find_map(|version| {
        let mut bits = Bits::new(Version::Normal(version));
        bits.push_byte_data(text.as_bytes()).ok()?;
        bits.push_terminator(level).ok()?;
        let code = QrCode::with_bits(bits, level).ok()?;
        Some(QrMatrix {
            size: code.width(),
            dark: code
                .to_colors()
                .into_iter()
                .map(|c| c == Color::Dark)
                .collect(),
        })
    })
}

/// The dark squares as a path: one piece for each run of them, as `qrPath` in `qr-code.ts` writes it.
#[must_use]
pub fn path(m: &QrMatrix, quiet: usize) -> String {
    let mut d = String::new();
    for (y, row) in m.dark.chunks(m.size).enumerate() {
        let mut x = 0;
        for run in row.chunk_by(|a, b| a == b) {
            if run[0] {
                let len = run.len();
                d.push_str(&format!("M{} {}h{len}v1h-{len}z", x + quiet, y + quiet));
            }
            x += run.len();
        }
    }
    d
}

/// The white round it that a camera needs to find it, in squares.
const QUIET: usize = 4;

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// What it holds.
    pub value: String,
    /// What a screen reader calls it. Say what it is for, not what is in it.
    pub label: String,
    /// How much of it can be lost.
    pub ecc: QrEcc,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// `value` or `label` is missing, or there is no such level.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok(RenderProps {
        value: given.need("value")?,
        label: given.need("label")?,
        ecc: given.one_of("ecc", QrEcc::ALL, QrEcc::slug)?,
    })
}

/// The code as a node tree, or nothing where the text is too long for one.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    picture(
        ("data-slot", "qr-code"),
        &props.value,
        &props.label,
        props.ecc,
    )
    .unwrap_or(Node::fragment(vec![]))
}

/// A text as a code, for a part that holds one and has a `data-slot` of its own for it.
pub(super) fn picture(slot: (&str, &str), value: &str, label: &str, ecc: QrEcc) -> Option<Node> {
    let m = matrix(value, ecc)?;
    let side = m.size + 2 * QUIET;
    Some(Node::element(
        "svg",
        &[
            slot,
            ("role", "img"),
            ("aria-label", label),
            ("viewBox", &format!("0 0 {side} {side}")),
            ("shape-rendering", "crispEdges"),
        ],
        vec![Node::element(
            "path",
            &[("fill", "currentColor"), ("d", &path(&m, QUIET))],
            vec![],
        )],
    ))
}

/// Render a code to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/qr-code.contract.json`, the one contract its builds share: edit the contract file, never this
/// copy.
pub const CONTRACT: &str = r#"contract
  slot is "qr-code"
  role is "img"
  label is "QR code for this event"
end"#;
