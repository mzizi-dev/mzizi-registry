// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/plan-picker.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! PLAN PICKER — N3 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/plan-picker.contract.json`, beside `plan-picker.astro` and
//! `plan-picker.tsx`: which plan a person wants, each with its name, who it is for, its price and
//! what it includes. It is a `<fieldset>` of radio buttons, to stand inside the app's own `<form>`, so
//! it works with no script. None is chosen unless the app says so, and none is pushed.
//!
//! Unstyled: `styles/pattern/mzizi-payment.css` draws it, as it draws the Astro build.

use mzizi_core::Error;
use mzizi_core::json::Json;

use super::app_money;
use super::money::{Currency, CurrencyDisplay, Money};
use super::payment_method_picker::{set, words};
use super::site_icon;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// How often a price is charged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanInterval {
    /// Every day.
    Day,
    /// Every week.
    Week,
    /// Every month.
    Month,
    /// Every year.
    Year,
}

impl PlanInterval {
    /// The interval a word names (`day`, `week`, `month`, `year`), or none.
    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        Some(match slug {
            "day" => Self::Day,
            "week" => Self::Week,
            "month" => Self::Month,
            "year" => Self::Year,
            _ => return None,
        })
    }
}

/// The words after a price that is charged again and again, in the reader's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerWords {
    /// After a price for a day.
    pub day: String,
    /// After a price for a week.
    pub week: String,
    /// After a price for a month.
    pub month: String,
    /// After a price for a year.
    pub year: String,
}

impl Default for PerWords {
    fn default() -> Self {
        Self {
            day: "per day".to_owned(),
            week: "per week".to_owned(),
            month: "per month".to_owned(),
            year: "per year".to_owned(),
        }
    }
}

impl PerWords {
    fn of(&self, interval: PlanInterval) -> &str {
        match interval {
            PlanInterval::Day => &self.day,
            PlanInterval::Week => &self.week,
            PlanInterval::Month => &self.month,
            PlanInterval::Year => &self.year,
        }
    }
}

/// One plan to choose.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlanOption {
    /// What the form sends when it is chosen.
    pub id: String,
    /// Its name.
    pub label: String,
    /// Who it is for, or what sets it apart.
    pub note: Option<String>,
    /// A word or two about it, such as "Your plan".
    pub tag: Option<String>,
    /// Its price, in the minor unit of the picker's currency.
    pub amount_minor: Option<i64>,
    /// The words in place of a price, such as "Free" or "Ask us".
    pub price_text: Option<String>,
    /// How often the price is charged. Without it, once.
    pub interval: Option<PlanInterval>,
    /// What it includes.
    pub features: Vec<String>,
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// The question it asks, in the reader's language.
    pub legend: String,
    /// The plans, in the order they are shown.
    pub plans: Vec<PlanOption>,
    /// The currency of every price.
    pub currency: Currency,
    /// A BCP 47 locale, such as `en-ZW` or `sn-ZW`.
    pub locale: String,
    /// The plan's name in the form.
    pub name: String,
    /// The id of the plan that is chosen already. None is, unless it is given.
    pub selected: Option<String>,
    /// What is wrong with the choice, in the reader's language.
    pub error: Option<String>,
    /// The words after a price.
    pub per: PerWords,
    /// The id the parts' are built from.
    pub id: String,
}

impl RenderProps {
    /// The plans under a question, with none chosen.
    #[must_use]
    pub fn new(
        legend: impl Into<String>,
        plans: Vec<PlanOption>,
        currency: Currency,
        locale: impl Into<String>,
    ) -> Self {
        Self {
            legend: legend.into(),
            plans,
            currency,
            locale: locale.into(),
            name: "plan".to_owned(),
            selected: None,
            error: None,
            per: PerWords::default(),
            id: "plan".to_owned(),
        }
    }
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// The question, the currency or the locale is missing, or a plan has no id, no name or an amount
/// that is not whole.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let plans = given.each("plans", |plan| {
        Ok(PlanOption {
            id: plan.need("id")?,
            label: plan.need("label")?,
            note: plan.some("note"),
            tag: plan.some("tag"),
            amount_minor: if *plan.props.get("amountMinor") == Json::Null {
                None
            } else {
                Some(plan.minor("amountMinor")?)
            },
            price_text: plan.some("priceText"),
            interval: plan
                .text("interval")
                .and_then(|i| PlanInterval::from_slug(&i)),
            features: plan.texts("features"),
        })
    })?;
    let own = PerWords::default();
    let per = given.of("per");
    Ok(RenderProps {
        name: given.or("name", "plan"),
        selected: given.some("selected"),
        error: given.some("error"),
        per: PerWords {
            day: per.or("day", &own.day),
            week: per.or("week", &own.week),
            month: per.or("month", &own.month),
            year: per.or("year", &own.year),
        },
        id: given.or("id", "plan"),
        ..RenderProps::new(
            given.need("legend")?,
            plans,
            given.currency()?,
            given.need("locale")?,
        )
    })
}

fn price(props: &RenderProps, plan: &PlanOption) -> Option<Node> {
    if let Some(text) = set(&plan.price_text) {
        return Some(words("span", "plan-option-price", text));
    }
    let mut said = vec![app_money::node(&app_money::RenderProps {
        money: Money::new(plan.amount_minor?, props.currency),
        locale: props.locale.clone(),
        display: CurrencyDisplay::Symbol,
        class: String::new(),
    })];
    if let Some(interval) = plan.interval {
        said.push(words("span", "plan-option-per", props.per.of(interval)));
    }
    Some(Node::element(
        "span",
        &[("data-slot", "plan-option-price")],
        said,
    ))
}

fn option(props: &RenderProps, index: usize, plan: &PlanOption) -> Node {
    let features_id = format!("{}-{index}-features", props.id);
    let mut input = vec![
        ("type", "radio"),
        ("name", props.name.as_str()),
        ("value", plan.id.as_str()),
        ("required", ""),
    ];
    if props.selected.as_deref() == Some(plan.id.as_str()) {
        input.push(("checked", ""));
    }
    if !plan.features.is_empty() {
        input.push(("aria-describedby", features_id.as_str()));
    }
    let mut text = vec![words("span", "plan-option-label", &plan.label)];
    if let Some(tag) = set(&plan.tag) {
        text.push(words("span", "payment-tag", tag));
    }
    if let Some(note) = set(&plan.note) {
        text.push(words("span", "plan-option-note", note));
    }
    text.extend(price(props, plan));
    let mut children = vec![Node::element(
        "label",
        &[("data-slot", "plan-option-choice")],
        vec![
            Node::element("input", &input, vec![]),
            Node::element("span", &[("data-slot", "plan-option-text")], text),
        ],
    )];
    if !plan.features.is_empty() {
        let feature = |words: &String| {
            Node::element(
                "li",
                &[],
                vec![
                    site_icon::node(&site_icon::RenderProps {
                        name: "check".to_owned(),
                        ..site_icon::RenderProps::default()
                    }),
                    Node::element("span", &[], vec![Node::text(words.as_str())]),
                ],
            )
        };
        children.push(Node::element(
            "ul",
            &[
                ("data-slot", "plan-option-features"),
                ("id", features_id.as_str()),
            ],
            plan.features.iter().map(feature).collect(),
        ));
    }
    Node::element("div", &[("data-slot", "plan-option")], children)
}

/// The picker as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let error_id = format!("{}-error", props.id);
    let error = set(&props.error);
    let mut attrs = vec![("data-slot", "plan-picker")];
    if error.is_some() {
        attrs.push(("aria-describedby", error_id.as_str()));
    }
    let mut children = vec![words("legend", "plan-picker-legend", &props.legend)];
    if let Some(error) = error {
        children.push(Node::element(
            "p",
            &[("data-slot", "payment-error"), ("id", error_id.as_str())],
            vec![Node::text(error)],
        ));
    }
    children.push(Node::element(
        "div",
        &[("data-slot", "plan-picker-list")],
        props
            .plans
            .iter()
            .enumerate()
            .map(|(i, plan)| option(props, i, plan))
            .collect(),
    ));
    Node::element("fieldset", &attrs, children)
}

/// Render a picker to an HTML string, with no WASM.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/plan-picker.contract.json`, the one contract the Astro, React and Rust builds share: edit the
/// contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "plan-picker"
  uses plan-option
  uses money
  when default shows legend "Choose a plan"
  when default shows span "Your plan"
  when error shows p "Choose one plan"
  when localised shows span "pamwedzi"
end"#;
