// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/filter-bar.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! FILTER BAR — N2 primitive, Mzizi Roots.
//!
//! A row of chips that narrows a list. It is a form that gets a page, so a filtered list has an address
//! and it needs no script. An app that filters in place listens for `change`.
//!
//! Unstyled: `styles/pattern/mzizi-actions.css` draws its chips and `styles/pattern/mzizi-forms.css`
//! the rest.
//!
//! Mzizi next, once the language has: option types; calls from Rust; parts inside parts.

use super::toggle::{self, ToggleKind, ToggleSize};
use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::parts::{address, given, keep, words};
use mzizi_core::Error;

/// One of the chips.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FilterOption {
    /// What is in the address when it is on.
    pub value: String,
    /// Its words.
    pub label: String,
    /// How many there are of it.
    pub count: Option<u32>,
    /// Its picture, by name.
    pub icon: Option<String>,
    /// It cannot be pressed.
    pub disabled: bool,
}

/// The words on the chip for all of them, on the button and on the link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Labels {
    /// The first chip, where one of them can be on.
    pub all: String,
    /// The button.
    pub apply: String,
    /// The link back to no filter.
    pub clear: String,
}

impl Default for Labels {
    fn default() -> Self {
        Self {
            all: "All".to_owned(),
            apply: "Apply".to_owned(),
            clear: "Clear".to_owned(),
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderProps {
    /// What they filter.
    pub legend: String,
    /// The name they share in the address.
    pub name: String,
    /// The chips, in order.
    pub options: Vec<FilterOption>,
    /// What is on.
    pub value: Vec<String>,
    /// One of them can be on, not any.
    pub single: bool,
    /// The page it filters. This one, unless it is given.
    pub action: Option<String>,
    /// What else is in the address and stays there.
    pub keep: Vec<(String, String)>,
    /// Where the list is with no filter.
    pub clear_href: Option<String>,
    /// What the filters found, in words.
    pub found: Option<String>,
    /// The words on the rest.
    pub labels: Labels,
}

/// The props, from what an app that is not Rust gives, by the names in the contract.
///
/// # Errors
///
/// What is missing, or is not one of the values it may have.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok(RenderProps {
        legend: given.must("legend")?,
        name: given.must("name")?,
        options: given.each("options", |o| {
            Ok(FilterOption {
                value: o.must("value")?,
                label: o.must("label")?,
                count: o.count("count")?,
                icon: o.text("icon"),
                disabled: o.is("disabled"),
            })
        })?,
        value: given.texts("value"),
        single: given.text("type").as_deref() == Some("single"),
        action: given.text("action"),
        keep: given.pairs("keep"),
        clear_href: given.text("clearHref"),
        found: given.text("found"),
        labels: {
            let own = Labels::default();
            let g = given.of("labels");
            Labels {
                all: g.text_or("all", own.all),
                apply: g.text_or("apply", own.apply),
                clear: g.text_or("clear", own.clear),
            }
        },
    })
}

/// The bar as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let on: Vec<&str> = props
        .options
        .iter()
        .map(|o| o.value.as_str())
        .filter(|v| props.value.iter().any(|on| on == v))
        .take(if props.single { 1 } else { usize::MAX })
        .collect();
    let chip = |option: &FilterOption, checked: bool| {
        let mut toggle = toggle::RenderProps {
            kind: if props.single {
                ToggleKind::Radio
            } else {
                ToggleKind::Checkbox
            },
            value: option.value.clone(),
            on: checked,
            disabled: option.disabled,
            icon: option.icon.clone(),
            size: ToggleSize::Sm,
            ..toggle::defaults(&option.label, &props.name)
        };
        if let Some(n) = option.count {
            let count = el("span").attr("data-slot", "filter-count").text(n);
            toggle.more = (&Node::from(count)).into();
        }
        toggle::node(&toggle)
    };
    let all = props.single.then(|| {
        let all = FilterOption {
            label: props.labels.all.clone(),
            ..FilterOption::default()
        };
        chip(&all, on.is_empty())
    });
    let chips = (!props.options.is_empty()).then(|| {
        el("fieldset")
            .attr("data-slot", "filter-chips")
            .child(words("legend", "filter-legend", &props.legend).flag("data-hidden", true))
            .child(all)
            .child(Node::each(&props.options, |option| {
                chip(option, on.contains(&option.value.as_str()))
            }))
    });
    let apply = (!props.options.is_empty()).then(|| {
        el("button")
            .attr("type", "submit")
            .attr("data-slot", "button")
            .attr("data-variant", "secondary")
            .attr("data-size", "sm")
            .text(&props.labels.apply)
    });
    let clear = address(&props.clear_href)
        .filter(|_| !on.is_empty())
        .map(|to| {
            el("a")
                .attr("href", to)
                .attr("data-slot", "button")
                .attr("data-variant", "link")
                .attr("data-size", "sm")
                .text(&props.labels.clear)
        });
    el("form")
        .attr("data-slot", "filter-bar")
        .attr("role", "search")
        .attr("method", "get")
        .attr_opt("action", address(&props.action))
        .attr("aria-label", &props.legend)
        .child(keep(&props.keep))
        .child(chips)
        .child(
            el("div")
                .attr("data-slot", "filter-end")
                .child(
                    words("p", "filter-found", given(&props.found).unwrap_or_default())
                        .attr("role", "status"),
                )
                .child(clear)
                .child(apply),
        )
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/filter-bar.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "filter-bar"
  when default shows legend "Filter events"
  when default shows button "Apply"
  when default shows p "12 events"
end"#;
