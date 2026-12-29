// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/app-money.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! APP MONEY — N2 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/app/money.contract.json`, beside `app-money.astro` and
//! `app-money.tsx`: an amount written for a locale, inside a `<data>` element whose `value` is the
//! exact decimal and `data-currency` the code, so a machine reads it without parsing the words.
//! The amount and its rules are `money.rs`. No default currency and no default locale.

use super::money::{CurrencyDisplay, Money};
use crate::node::{Node, render_to_string};

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// The amount.
    pub money: Money,
    /// A BCP 47 locale, such as `en-ZW` or `sn-ZW`.
    pub locale: String,
    /// How the currency is shown.
    pub display: CurrencyDisplay,
    /// Extra classes, passed through as the `class` attribute when not empty.
    pub class: String,
}

/// The amount as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let value = props.money.value();
    let mut attrs = vec![
        ("data-slot", "money"),
        ("data-currency", props.money.currency.code()),
        ("value", value.as_str()),
    ];
    if !props.class.is_empty() {
        attrs.push(("class", props.class.as_str()));
    }
    let words = props.money.format(&props.locale, props.display);
    Node::element("data", &attrs, vec![Node::text(words)])
}

/// Render an amount to an HTML string, with no Dioxus and no WASM.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/money.contract.json`, the one contract the Astro, React and Rust builds share:
/// edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "money"
  when default shows data "12.50"
  when zero-digit shows data "1,235"
end"#;
