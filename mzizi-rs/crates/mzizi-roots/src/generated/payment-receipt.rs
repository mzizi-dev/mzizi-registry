// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/payment-receipt.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! PAYMENT RECEIPT — N2 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/payment-receipt.contract.json`, beside `payment-receipt.astro`
//! and `payment-receipt.tsx`: what a person keeps after paying. Its reference, when it was paid,
//! what else they may want to see, what it was for and the total. It prints.
//!
//! The date is two texts, one for machines and one for the reader, because only the app knows the
//! reader's time zone.
//!
//! Unstyled: `styles/pattern/mzizi-payment.css` draws it, as it draws the Astro build.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use super::money::Currency;
use super::order_summary::{self, OrderLine, heading};
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// One more fact on a receipt, such as who was paid or how.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReceiptDetail {
    /// What it is, in the reader's language.
    pub label: String,
    /// The fact.
    pub value: String,
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// The heading, in the reader's language.
    pub title: String,
    /// The reference a person gives when they ask about the payment.
    pub reference: String,
    /// The word beside it.
    pub reference_label: String,
    /// When it was paid, for machines: an ISO 8601 date, or date and time with its offset.
    pub date: String,
    /// The same moment for the reader, in their language and time zone.
    pub date_text: String,
    /// The word beside it.
    pub date_label: String,
    /// More facts, in order.
    pub details: Vec<ReceiptDetail>,
    /// The heading over what was paid for.
    pub lines_title: Option<String>,
    /// What was paid for, in order.
    pub lines: Vec<OrderLine>,
    /// What was paid, in the currency's minor unit.
    pub total_minor: i64,
    /// The word beside the total.
    pub total_label: String,
    /// The currency of the whole receipt.
    pub currency: Currency,
    /// A BCP 47 locale, such as `en-ZW` or `sn-ZW`.
    pub locale: String,
    /// The id the headings' are built from.
    pub id: String,
    /// The heading's level, 2 or 3.
    pub heading_level: u8,
    /// What a person can do next: links and buttons. Not printed.
    pub actions: Vec<Node>,
}

/// One row of facts.
/// The props, as a host that is not Rust gives them. Its `actions` slot is what a person can do next.
///
/// # Errors
///
/// What the receipt is of, when it was paid, a line, the total, the currency or the locale is missing.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let details = given.props.get("details").list().iter();
    Ok(RenderProps {
        title: given.need("title")?,
        reference: given.need("reference")?,
        reference_label: given.or("referenceLabel", "Reference"),
        date: given.need("date")?,
        date_text: given.need("dateText")?,
        date_label: given.or("dateLabel", "Date"),
        details: details
            .map(|d| {
                Ok(ReceiptDetail {
                    label: given.reading(d).need("label")?,
                    value: given.reading(d).need("value")?,
                })
            })
            .collect::<Result<_, Error>>()?,
        lines_title: given.some("linesTitle"),
        lines: order_summary::lines(given)?,
        total_minor: given.minor("totalMinor")?,
        total_label: given.or("totalLabel", "Total"),
        currency: given.currency()?,
        locale: given.need("locale")?,
        id: given.or("id", "payment-receipt"),
        heading_level: given.level(2)?,
        actions: given.slot("actions").into_iter().collect(),
    })
}

fn fact(label: &str, value: Node) -> Node {
    Node::element(
        "div",
        &[("data-slot", "payment-receipt-fact")],
        vec![
            Node::element("dt", &[], vec![Node::text(label)]),
            Node::element("dd", &[], vec![value]),
        ],
    )
}

/// The receipt as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let title_id = format!("{}-title", props.id);
    let level = if props.heading_level >= 3 { 3 } else { 2 };
    let mut facts = vec![
        fact(
            &props.reference_label,
            Node::element(
                "span",
                &[("data-slot", "payment-receipt-reference")],
                vec![Node::text(props.reference.as_str())],
            ),
        ),
        fact(
            &props.date_label,
            Node::element(
                "time",
                &[("datetime", props.date.as_str())],
                vec![Node::text(props.date_text.as_str())],
            ),
        ),
    ];
    facts.extend(
        props
            .details
            .iter()
            .map(|d| fact(&d.label, Node::text(d.value.as_str()))),
    );
    let mut children = vec![
        Node::element(
            heading(level),
            &[
                ("data-slot", "payment-receipt-title"),
                ("id", title_id.as_str()),
            ],
            vec![Node::text(props.title.as_str())],
        ),
        Node::element("dl", &[("data-slot", "payment-receipt-facts")], facts),
        order_summary::node(&order_summary::RenderProps {
            title: props.lines_title.clone(),
            lines: props.lines.clone(),
            total_minor: props.total_minor,
            currency: props.currency,
            locale: props.locale.clone(),
            total_label: props.total_label.clone(),
            id: format!("{}-lines", props.id),
            heading_level: level + 1,
        }),
    ];
    if !props.actions.is_empty() {
        children.push(Node::element(
            "div",
            &[("data-slot", "payment-receipt-actions")],
            props.actions.clone(),
        ));
    }
    Node::element(
        "section",
        &[
            ("data-slot", "payment-receipt"),
            ("aria-labelledby", title_id.as_str()),
        ],
        children,
    )
}

/// Render a receipt to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/payment-receipt.contract.json`, the one contract the Astro, React and Rust builds
/// share: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "payment-receipt"
  uses payment-receipt-reference
  uses order-summary
  uses money
  when default shows h2 "Receipt"
  when default shows h3 "What you paid for"
  when bare shows h3 "Receipt"
  when localised shows dt "Nhamba"
  when localised shows dt "Mari yese"
end"#;
