// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/invoice.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! INVOICE — N3 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/invoice.contract.json`, beside `invoice.astro` and `invoice.tsx`:
//! what is owed, to whom, for what and by when. Its number, its state in a word, its dates, who it
//! is from and to, the lines and the total, and what is still to pay. It prints.
//!
//! A receipt ([`super::payment_receipt`]) says a payment was made; this asks for one. It adds nothing
//! up and knows no tax rule: every line and amount is the app's.
//!
//! Unstyled: `styles/pattern/mzizi-payment.css` draws it, as it draws the Astro build.

use mzizi_core::Error;
use mzizi_core::json::Json;

use super::app_money;
use super::money::{Currency, CurrencyDisplay, Money};
use super::order_summary::{self, OrderLine, heading};
use super::payment_method_picker::{set, words};
use super::payment_receipt::ReceiptDetail;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// Where an invoice stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InvoiceState {
    /// Not sent yet.
    Draft,
    /// Waiting to be paid.
    Open,
    /// Paid.
    Paid,
    /// Not paid in time.
    Overdue,
    /// Cancelled: nobody has to pay it.
    Void,
}

impl InvoiceState {
    /// Every state.
    pub const ALL: [Self; 5] = [
        Self::Draft,
        Self::Open,
        Self::Paid,
        Self::Overdue,
        Self::Void,
    ];

    /// The `data-state` value.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Open => "open",
            Self::Paid => "paid",
            Self::Overdue => "overdue",
            Self::Void => "void",
        }
    }

    /// The state a word names, or none: an invoice in a state nobody knows says nothing about it.
    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|state| state.slug() == slug)
    }

    /// Its word in English.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Draft => "Draft",
            Self::Open => "To pay",
            Self::Paid => "Paid",
            Self::Overdue => "Overdue",
            Self::Void => "Cancelled",
        }
    }
}

/// Who an invoice is from or to.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InvoiceParty {
    /// Their name.
    pub name: String,
    /// The lines under it, such as an address and a tax number.
    pub lines: Vec<String>,
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// The heading, in the reader's language.
    pub title: String,
    /// Its number.
    pub number: String,
    /// Where it stands.
    pub state: Option<InvoiceState>,
    /// The state's word. Without it, the state's own in English.
    pub state_label: Option<String>,
    /// When it was made out, for machines: an ISO 8601 date.
    pub date: String,
    /// The same date for the reader.
    pub date_text: String,
    /// When it is to be paid by, for machines.
    pub due: Option<String>,
    /// The same date for the reader. The date is drawn when both are given.
    pub due_text: Option<String>,
    /// Who asks for the money.
    pub from: InvoiceParty,
    /// Who is asked.
    pub to: InvoiceParty,
    /// More facts, in order, such as an order number.
    pub details: Vec<ReceiptDetail>,
    /// The lines, in order.
    pub lines: Vec<OrderLine>,
    /// What it comes to, in the currency's minor unit.
    pub total_minor: i64,
    /// What is still to pay, when that is not the total.
    pub owed_minor: Option<i64>,
    /// The currency of the whole invoice.
    pub currency: Currency,
    /// A BCP 47 locale, such as `en-ZW` or `sn-ZW`.
    pub locale: String,
    /// A sentence under it, such as how to pay.
    pub note: Option<String>,
    /// The heading over the lines.
    pub lines_title: Option<String>,
    /// The word beside the number.
    pub number_label: String,
    /// The word beside the date.
    pub date_label: String,
    /// The words beside the day it is to be paid by.
    pub due_label: String,
    /// The word over who it is from.
    pub from_label: String,
    /// The word over who it is to.
    pub to_label: String,
    /// The word beside the total.
    pub total_label: String,
    /// The words beside what is still to pay.
    pub owed_label: String,
    /// The id the headings' are built from.
    pub id: String,
    /// The heading's level, 2 or 3.
    pub heading_level: u8,
    /// What a person can do next. Not printed.
    pub actions: Vec<Node>,
}

impl RenderProps {
    /// An invoice in one currency with no lines yet, in English words.
    #[must_use]
    pub fn new(
        number: impl Into<String>,
        from: InvoiceParty,
        to: InvoiceParty,
        currency: Currency,
        locale: impl Into<String>,
    ) -> Self {
        Self {
            title: "Invoice".to_owned(),
            number: number.into(),
            state: None,
            state_label: None,
            date: String::new(),
            date_text: String::new(),
            due: None,
            due_text: None,
            from,
            to,
            details: Vec::new(),
            lines: Vec::new(),
            total_minor: 0,
            owed_minor: None,
            currency,
            locale: locale.into(),
            note: None,
            lines_title: None,
            number_label: "Invoice number".to_owned(),
            date_label: "Date".to_owned(),
            due_label: "Pay by".to_owned(),
            from_label: "From".to_owned(),
            to_label: "To".to_owned(),
            total_label: "Total".to_owned(),
            owed_label: "Still to pay".to_owned(),
            id: "invoice".to_owned(),
            heading_level: 2,
            actions: Vec::new(),
        }
    }
}

/// Who it is from or to, as a host that is not Rust gives them.
fn party_of(given: Given<'_>, name: &str) -> Result<InvoiceParty, Error> {
    let party = given.props.get(name);
    let party = given.reading(party);
    Ok(InvoiceParty {
        name: party
            .some("name")
            .ok_or_else(|| Error::new(format!("{name} has no name")))?,
        lines: party.texts("lines"),
    })
}

/// The props, as a host that is not Rust gives them. Its `actions` slot is what a person can do next.
///
/// # Errors
///
/// What it is of, its number, its date, who it is from or to, a line, the total, the currency or the
/// locale is missing, or an amount is not whole.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::new(
        given.need("number")?,
        party_of(given, "from")?,
        party_of(given, "to")?,
        given.currency()?,
        given.need("locale")?,
    );
    Ok(RenderProps {
        title: given.need("title")?,
        state: given
            .text("state")
            .and_then(|state| InvoiceState::from_slug(&state)),
        state_label: given.text("stateLabel"),
        date: given.need("date")?,
        date_text: given.need("dateText")?,
        due: given.some("due"),
        due_text: given.some("dueText"),
        details: given.each("details", |d| {
            Ok(ReceiptDetail {
                label: d.need("label")?,
                value: d.need("value")?,
            })
        })?,
        lines: order_summary::lines(given)?,
        total_minor: given.minor("totalMinor")?,
        owed_minor: if *given.props.get("owedMinor") == Json::Null {
            None
        } else {
            Some(given.minor("owedMinor")?)
        },
        note: given.some("note"),
        lines_title: given.some("linesTitle"),
        number_label: given.or("numberLabel", &own.number_label),
        date_label: given.or("dateLabel", &own.date_label),
        due_label: given.or("dueLabel", &own.due_label),
        from_label: given.or("fromLabel", &own.from_label),
        to_label: given.or("toLabel", &own.to_label),
        total_label: given.or("totalLabel", &own.total_label),
        owed_label: given.or("owedLabel", &own.owed_label),
        id: given.or("id", "invoice"),
        heading_level: given.level(2)?,
        actions: given.content("actions"),
        ..own
    })
}

/// A row of a description list.
fn row(slot: &str, label: &str, value: Vec<Node>) -> Node {
    Node::element(
        "div",
        &[("data-slot", slot)],
        vec![
            Node::element("dt", &[], vec![Node::text(label)]),
            Node::element("dd", &[], value),
        ],
    )
}

/// A date for machines and for the reader.
fn day(date: &str, text: &str) -> Vec<Node> {
    vec![Node::element(
        "time",
        &[("datetime", date)],
        vec![Node::text(text)],
    )]
}

fn party(label: &str, party: &InvoiceParty) -> Node {
    let mut said = vec![words("span", "invoice-party-name", &party.name)];
    said.extend(
        party
            .lines
            .iter()
            .map(|line| words("span", "invoice-party-line", line)),
    );
    row("invoice-party", label, said)
}

/// The invoice as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let title_id = format!("{}-title", props.id);
    let level = if props.heading_level >= 3 { 3 } else { 2 };
    let mut head = vec![Node::element(
        heading(level),
        &[("data-slot", "invoice-title"), ("id", title_id.as_str())],
        vec![Node::text(props.title.as_str())],
    )];
    if let Some(state) = props.state {
        let word = props.state_label.as_deref().unwrap_or(state.word());
        head.push(words("span", "payment-tag", word));
    }

    let mut facts = vec![
        row(
            "invoice-fact",
            &props.number_label,
            vec![words("span", "invoice-number", &props.number)],
        ),
        row(
            "invoice-fact",
            &props.date_label,
            day(&props.date, &props.date_text),
        ),
    ];
    if let (Some(due), Some(text)) = (set(&props.due), set(&props.due_text)) {
        facts.push(row("invoice-fact", &props.due_label, day(due, text)));
    }
    facts.extend(
        props
            .details
            .iter()
            .map(|d| row("invoice-fact", &d.label, vec![Node::text(d.value.as_str())])),
    );

    let mut children = vec![
        Node::element("div", &[("data-slot", "invoice-head")], head),
        Node::element("dl", &[("data-slot", "invoice-facts")], facts),
        Node::element(
            "dl",
            &[("data-slot", "invoice-parties")],
            vec![
                party(&props.from_label, &props.from),
                party(&props.to_label, &props.to),
            ],
        ),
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
    if let Some(owed) = props.owed_minor {
        let amount = app_money::node(&app_money::RenderProps {
            money: Money::new(owed, props.currency),
            locale: props.locale.clone(),
            display: CurrencyDisplay::Symbol,
            class: String::new(),
        });
        children.push(Node::element(
            "dl",
            &[("data-slot", "invoice-owed")],
            vec![row("invoice-owed-row", &props.owed_label, vec![amount])],
        ));
    }
    if let Some(note) = set(&props.note) {
        children.push(words("p", "invoice-note", note));
    }
    if !props.actions.is_empty() {
        children.push(Node::element(
            "div",
            &[("data-slot", "invoice-actions")],
            props.actions.clone(),
        ));
    }

    let mut attrs = vec![("data-slot", "invoice")];
    if let Some(state) = props.state {
        attrs.push(("data-state", state.slug()));
    }
    attrs.push(("aria-labelledby", title_id.as_str()));
    Node::element("section", &attrs, children)
}

/// Render an invoice to an HTML string, with no WASM.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/invoice.contract.json`, the one contract the Astro, React and Rust builds share: edit the
/// contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "invoice"
  uses invoice-number
  uses order-summary
  uses money
  when default shows h2 "Invoice"
  when default shows span "To pay"
  when default shows h3 "What it is for"
  when bare shows h3 "Invoice"
  when localised shows span "Yabhadharwa"
  when localised shows dt "Yasara"
end"#;
