// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/order-summary.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! ORDER SUMMARY — N2 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/order-summary.contract.json`, beside `order-summary.astro` and
//! `order-summary.tsx`: what a person pays for, line by line, and the total. The whole order is in
//! one currency, so amounts are integers in its minor unit and two currencies cannot be mixed. It
//! adds nothing up: the total is the one the payment is made for, given by the caller.
//!
//! Unstyled: `styles/pattern/mzizi-payment.css` draws it, as it draws the Astro build.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use super::app_money;
use super::money::{Currency, CurrencyDisplay, Money};
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// What a line is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LineKind {
    /// Something bought.
    #[default]
    Item,
    /// A fee.
    Fee,
    /// A tax.
    Tax,
    /// Something taken off. Its amount is negative.
    Discount,
}

impl LineKind {
    /// Every kind.
    pub const ALL: &[Self] = &[Self::Item, Self::Fee, Self::Tax, Self::Discount];

    /// The `data-kind` value.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Item => "item",
            Self::Fee => "fee",
            Self::Tax => "tax",
            Self::Discount => "discount",
        }
    }
}

/// One line of an order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OrderLine {
    /// What it is, in the reader's language.
    pub label: String,
    /// More about it, such as "2 × US$10.00".
    pub detail: Option<String>,
    /// Its amount in the currency's minor unit.
    pub amount_minor: i64,
    /// What kind of line it is.
    pub kind: LineKind,
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// The heading. Leave it out where something round it already names it.
    pub title: Option<String>,
    /// The lines, in order.
    pub lines: Vec<OrderLine>,
    /// What is paid, in the currency's minor unit.
    pub total_minor: i64,
    /// The currency of the whole order.
    pub currency: Currency,
    /// A BCP 47 locale, such as `en-ZW` or `sn-ZW`.
    pub locale: String,
    /// The word beside the total, in the reader's language.
    pub total_label: String,
    /// The id the heading's is built from.
    pub id: String,
    /// The heading's level, 2 to 4.
    pub heading_level: u8,
}

impl RenderProps {
    /// An order in one currency, with English words where a word has a default.
    #[must_use]
    pub fn new(
        lines: Vec<OrderLine>,
        total_minor: i64,
        currency: Currency,
        locale: impl Into<String>,
    ) -> Self {
        Self {
            title: None,
            lines,
            total_minor,
            currency,
            locale: locale.into(),
            total_label: "Total".to_owned(),
            id: "order-summary".to_owned(),
            heading_level: 2,
        }
    }
}

/// The lines of an order, as a host that is not Rust gives them.
///
/// # Errors
///
/// One has no name, no whole amount, or a kind there is no word for.
pub(super) fn lines(given: Given<'_>) -> Result<Vec<OrderLine>, Error> {
    let lines = given.props.get("lines").list().iter();
    lines
        .map(|line| {
            let line = given.reading(line);
            Ok(OrderLine {
                label: line.need("label")?,
                detail: line.some("detail"),
                amount_minor: line.minor("amountMinor")?,
                kind: line.one_of("kind", LineKind::ALL, LineKind::slug)?,
            })
        })
        .collect()
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// A line, the total, the currency or the locale is missing, or an amount is not whole.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok(RenderProps {
        title: given.some("title"),
        total_label: given.or("totalLabel", "Total"),
        id: given.or("id", "order-summary"),
        heading_level: given.level(2)?,
        ..RenderProps::new(
            lines(given)?,
            given.minor("totalMinor")?,
            given.currency()?,
            given.need("locale")?,
        )
    })
}

/// The heading tag of a level, held to 2 to 4.
pub(super) const fn heading(level: u8) -> &'static str {
    match level {
        0..=2 => "h2",
        3 => "h3",
        _ => "h4",
    }
}

/// The order as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let amount = |amount_minor| {
        app_money::node(&app_money::RenderProps {
            money: Money::new(amount_minor, props.currency),
            locale: props.locale.clone(),
            display: CurrencyDisplay::Symbol,
            class: String::new(),
        })
    };
    let mut rows: Vec<Node> = props
        .lines
        .iter()
        .map(|line| {
            let mut words = vec![Node::element(
                "span",
                &[("data-slot", "order-summary-label")],
                vec![Node::text(line.label.as_str())],
            )];
            if let Some(detail) = line.detail.as_deref().filter(|d| !d.is_empty()) {
                words.push(Node::element(
                    "span",
                    &[("data-slot", "order-summary-detail")],
                    vec![Node::text(detail)],
                ));
            }
            Node::element(
                "div",
                &[
                    ("data-slot", "order-summary-line"),
                    ("data-kind", line.kind.slug()),
                ],
                vec![
                    Node::element("dt", &[], words),
                    Node::element("dd", &[], vec![amount(line.amount_minor)]),
                ],
            )
        })
        .collect();
    rows.push(Node::element(
        "div",
        &[("data-slot", "order-summary-total")],
        vec![
            Node::element("dt", &[], vec![Node::text(props.total_label.as_str())]),
            Node::element("dd", &[], vec![amount(props.total_minor)]),
        ],
    ));

    let title_id = format!("{}-title", props.id);
    let title = props.title.as_deref().filter(|t| !t.is_empty());
    let mut attrs = vec![("data-slot", "order-summary")];
    let mut children = Vec::new();
    if let Some(title) = title {
        attrs.push(("aria-labelledby", title_id.as_str()));
        children.push(Node::element(
            heading(props.heading_level),
            &[
                ("data-slot", "order-summary-title"),
                ("id", title_id.as_str()),
            ],
            vec![Node::text(title)],
        ));
    }
    children.push(Node::element(
        "dl",
        &[("data-slot", "order-summary-lines")],
        rows,
    ));
    Node::element("section", &attrs, children)
}

/// Render an order to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/order-summary.contract.json`, the one contract the Astro, React and Rust builds
/// share: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "order-summary"
  uses money
  uses order-summary-total
  when default shows h2 "Your order"
  when discount shows h3 "Your order"
  when localised shows dt "Mari yese"
end"#;
