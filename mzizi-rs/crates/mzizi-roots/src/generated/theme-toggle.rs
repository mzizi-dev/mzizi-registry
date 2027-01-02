// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n7-shell/theme-toggle.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! THEME TOGGLE — N7 shell, Mzizi Roots.
//!
//! One button that steps through automatic, light and dark, and says which one is on. It is a form: the
//! app keeps what it is sent in a cookie and draws the page in it, so nothing flashes and it needs no
//! script.
//!
//! Unstyled: `styles/pattern/mzizi-theme.css` draws its button.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::parts::{address, given, icon, keep};
use mzizi_core::Error;

/// The theme a page is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    /// What the device is set to.
    #[default]
    System,
    /// Light.
    Light,
    /// Dark.
    Dark,
}

impl Theme {
    /// Its name in a form, a cookie and `data-theme`.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    /// The theme with a name. Any other name is automatic.
    #[must_use]
    pub fn parse(name: &str) -> Self {
        match name {
            "light" => Self::Light,
            "dark" => Self::Dark,
            _ => Self::System,
        }
    }

    /// The one a press goes to.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::System => Self::Light,
            Self::Light => Self::Dark,
            Self::Dark => Self::System,
        }
    }

    const fn icon(self) -> &'static str {
        match self {
            Self::System => "monitor",
            Self::Light => "sun",
            Self::Dark => "moon",
        }
    }
}

/// What the button is called while each theme is on. Each says which is on, and what a press does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Labels {
    /// While it is automatic.
    pub system: String,
    /// While it is light.
    pub light: String,
    /// While it is dark.
    pub dark: String,
}

impl Default for Labels {
    fn default() -> Self {
        Self {
            system: "Theme: automatic. Press for light.".to_owned(),
            light: "Theme: light. Press for dark.".to_owned(),
            dark: "Theme: dark. Press for automatic.".to_owned(),
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderProps {
    /// The one that is on.
    pub theme: Theme,
    /// Where the app keeps it.
    pub action: String,
    /// Its name in the form. `theme`, unless it is given.
    pub name: Option<String>,
    /// The page to come back to.
    pub back: Option<String>,
    /// What the button is called.
    pub labels: Labels,
}

/// The props, from what an app that is not Rust gives, by the names in the contract.
///
/// # Errors
///
/// What is missing, or is not one of the values it may have.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok(RenderProps {
        theme: Theme::parse(&given.text("theme").unwrap_or_default()),
        action: given.must("action")?,
        name: given.text("name"),
        back: given.text("back"),
        labels: {
            let own = Labels::default();
            let g = given.of("labels");
            Labels {
                system: g.text_or("system", own.system),
                light: g.text_or("light", own.light),
                dark: g.text_or("dark", own.dark),
            }
        },
    })
}

/// The toggle as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let label = match props.theme {
        Theme::System => &props.labels.system,
        Theme::Light => &props.labels.light,
        Theme::Dark => &props.labels.dark,
    };
    let back: Vec<_> = given(&props.back)
        .map(|back| ("back".to_owned(), back.to_owned()))
        .into_iter()
        .collect();
    el("form")
        .attr("data-slot", "theme-toggle")
        .attr("data-theme-now", props.theme.slug())
        .attr("method", "post")
        .attr_opt("action", address(&Some(props.action.clone())))
        .child(keep(&back))
        .child(
            el("button")
                .attr("type", "submit")
                .attr("name", given(&props.name).unwrap_or("theme"))
                .attr("value", props.theme.next().slug())
                .attr("data-slot", "button")
                .attr("data-variant", "secondary")
                .attr("data-size", "icon")
                .attr("aria-label", label)
                .child(icon(props.theme.icon())),
        )
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/theme-toggle.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "theme-toggle"
  uses button
end"#;
