// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-profile-parts.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! PROFILE PARTS — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/app/profile-parts.contract.json`: what goes inside the tabs of the
//! profile and settings pages. The theme, the devices, the organizations, the interests, the
//! activities, an address, the list of apps, and the one screen after a first sign-in.
//!
//! What a person can change is a form, so it works with no script: a device's "Sign out" sends its
//! id as `device`, a chip sends its own as `add` or `remove`, and the server draws the page again
//! with what came of it in `said`. A part whose things could not be read says so, and never "none".
//!
//! Which activities are offered is `mzizi_core::account::person::activities`, the initials are
//! `mzizi_core::account::person::initials`, and the words are `mzizi-profile-words`.
//!
//! Unstyled: `styles/pattern/mzizi-profile.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust; parts inside parts; json.

use mzizi_core::Error;
use mzizi_core::account::person::{Interest as Offer, activities, initials};
use mzizi_core::account::theme::Theme;
use mzizi_core::json::{Json, need, said};

use super::app_switcher::{App, read_apps};
use super::markdown_renderer::{MarkdownLinks, safe_href};
use super::profile_words::{Words, about, fill};
use super::site_icon;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// A device that is signed in.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Device {
    /// What the app knows it by.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// Where and when, in the app's words, such as "Harare, today".
    pub detail: Option<String>,
    /// The device in the person's hand: it gets no sign-out here.
    pub current: bool,
    /// The name of its icon. A phone unless given.
    pub icon: Option<String>,
}

/// An organization a person is in.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Organization {
    /// What it is called.
    pub name: String,
    /// The role in plain words, such as "Editor".
    pub role: String,
    /// What the role lets the person do, in one line.
    pub allows: Option<String>,
    /// Its picture.
    pub logo: Option<String>,
    /// Where it is.
    pub href: Option<String>,
}

/// Something to choose.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Choice {
    /// What the app knows it by.
    pub id: String,
    /// What it is called.
    pub label: String,
}

/// An interest with its activities.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Interest {
    /// What the app knows it by.
    pub id: String,
    /// What it is called.
    pub label: String,
    /// What a person can do in it.
    pub activities: Vec<Choice>,
}

/// For someone who is signed out: their choices work, and this says how to keep them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SignIn {
    /// Where "Sign in" goes.
    pub href: String,
    /// The line beside it.
    pub text: Option<String>,
}

/// What is read from somewhere.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Read<T> {
    /// It is here. None is an answer too.
    Here(T),
    /// It is not here yet.
    Loading,
    /// It could not be read.
    Failed {
        /// Where "Try again" goes: this page's own address.
        retry_href: Option<String>,
    },
}

/// Which part, and what is in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    /// The theme as three small previews, so that every choice is on the screen.
    Theme {
        /// The one chosen.
        value: Theme,
    },
    /// The devices that are signed in.
    Devices(Read<Vec<Device>>),
    /// The organizations the person is in.
    Organizations(Read<Vec<Organization>>),
    /// The interests, as chips.
    Interests {
        /// Every interest. Its activities are not drawn here.
        list: Read<Vec<Choice>>,
        /// The ids of the ones chosen.
        chosen: Vec<String>,
        /// Nobody is signed in.
        sign_in: Option<SignIn>,
    },
    /// The activities under each interest the person chose.
    Activities {
        /// Every interest, with its activities.
        list: Read<Vec<Interest>>,
        /// The ids of the interests chosen.
        interests: Vec<String>,
        /// The ids of the activities chosen.
        chosen: Vec<String>,
        /// Where another interest is added.
        add_href: Option<String>,
        /// Nobody is signed in.
        sign_in: Option<SignIn>,
    },
    /// One address as one field.
    Address {
        /// "Home address" or "Work address".
        label: String,
        /// What it is now.
        value: Read<String>,
        /// Who can see it, in the app's words.
        description: Option<String>,
    },
    /// The apps a person can move to, as rows: `app_switcher::bundu_apps`.
    Apps {
        /// The apps.
        apps: Vec<App>,
        /// The id of the app this is: marked, and not a link.
        current: Option<String>,
    },
    /// One screen after the first sign-in: the name, and a picture if the person wants one.
    Welcome {
        /// Filled in when it is known.
        name: String,
        /// Filled in when it is known.
        photo: Option<String>,
        /// Ask for a picture. Never on a TV.
        asks_photo: bool,
    },
}

/// What came of the last change, once the server drew the page again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    /// It is done, in words.
    Saved(String),
    /// It is not, in words.
    Failed(String),
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// Which part, and what is in it.
    pub part: Part,
    /// Where its form goes. With none, nothing in it can be changed.
    pub action: Option<String>,
    /// What came of the last change.
    pub said: Option<Said>,
    /// The words.
    pub words: Words,
    /// What the ids start with, one of its own on the page.
    pub id: String,
}

impl RenderProps {
    /// This part, with everything else at its default.
    #[must_use]
    pub fn new(part: Part) -> Self {
        Self {
            part,
            action: None,
            said: None,
            words: Words::default(),
            id: "profile-part".to_owned(),
        }
    }
}

fn given(text: &Option<String>) -> Option<&str> {
    text.as_deref().filter(|t| !t.is_empty())
}

fn safe(href: &str) -> Option<String> {
    safe_href(href, MarkdownLinks::Safe)
}

fn slot(tag: &'static str, name: &str, children: Vec<Node>) -> Node {
    Node::element(tag, &[("data-slot", name)], children)
}

fn plain(tag: &'static str, text: &str) -> Node {
    Node::element(tag, &[], vec![Node::text(text)])
}

fn hint(text: impl Into<String>) -> Node {
    slot("span", "profile-hint", vec![Node::text(text)])
}

fn icon(name: &str) -> Node {
    site_icon::node(&site_icon::RenderProps {
        name: name.to_owned(),
        ..site_icon::RenderProps::default()
    })
}

fn photo(name: &str, src: Option<&str>, size: &str) -> Node {
    let letters = initials(name);
    let inside = match src.and_then(safe) {
        Some(src) => Node::element("img", &[("src", src.as_str()), ("alt", "")], vec![]),
        None if letters.is_empty() => icon("user"),
        None => Node::element(
            "span",
            &[("aria-hidden", "true")],
            vec![Node::text(letters)],
        ),
    };
    Node::element(
        "span",
        &[("data-slot", "profile-photo"), ("data-size", size)],
        vec![inside],
    )
}

/// A button of the part's form. What it sends is its name and its value.
fn button(variant: &str, label: Option<&str>, sends: Option<(&str, &str)>, text: &str) -> Node {
    Node::with(
        "button",
        &[
            ("type", Some("submit")),
            ("aria-label", label),
            ("name", sends.map(|(name, _)| name)),
            ("value", sends.map(|(_, value)| value)),
            ("data-slot", Some("button")),
            ("data-variant", Some(variant)),
            ("data-size", Some("default")),
        ],
        vec![Node::text(text)],
    )
}

fn link_button(href: &str, children: Vec<Node>) -> Node {
    Node::with(
        "a",
        &[
            ("href", safe(href).as_deref()),
            ("data-slot", Some("button")),
            ("data-variant", Some("outline")),
            ("data-size", Some("default")),
        ],
        children,
    )
}

/// What came of the last change. It is there from the start, so a change in it is read out.
fn status(props: &RenderProps) -> Node {
    let (state, text) = match &props.said {
        Some(Said::Saved(text)) => (Some("saved"), text.as_str()),
        Some(Said::Failed(text)) => (Some("failed"), text.as_str()),
        None => (None, ""),
    };
    Node::with(
        "p",
        &[
            ("role", Some("status")),
            ("data-slot", Some("save-status")),
            ("data-state", state),
        ],
        if text.is_empty() {
            vec![]
        } else {
            vec![Node::text(text)]
        },
    )
}

/// The children in a form that goes to the part's action, or as they are where there is none.
fn form(props: &RenderProps, name: Option<&str>, children: Vec<Node>) -> Node {
    match given(&props.action).and_then(safe) {
        Some(action) => Node::with(
            "form",
            &[
                ("method", Some("post")),
                ("action", Some(&action)),
                ("data-slot", Some(name.unwrap_or("profile-form"))),
            ],
            children,
        ),
        None => Node::with("div", &[("data-slot", name)], children),
    }
}

/// The thing, once it is here, or the words for why it is not.
fn answer<T>(
    props: &RenderProps,
    given_as: &Read<T>,
    loading: &str,
    failed: &str,
    draw: impl FnOnce(&T) -> Node,
) -> Node {
    match given_as {
        Read::Here(thing) => draw(thing),
        Read::Loading => {
            let bone = || {
                Node::element(
                    "span",
                    &[("aria-hidden", "true"), ("data-slot", "profile-bone")],
                    vec![],
                )
            };
            Node::element(
                "div",
                &[("role", "status"), ("data-slot", "profile-loading")],
                vec![
                    slot("span", "profile-spoken", vec![Node::text(loading)]),
                    bone(),
                    bone(),
                ],
            )
        }
        Read::Failed { retry_href } => {
            let mut children = vec![plain("p", failed)];
            children.extend(
                given(retry_href)
                    .map(|href| link_button(href, vec![Node::text(&*props.words.retry)])),
            );
            Node::element(
                "div",
                &[("role", "alert"), ("data-slot", "profile-failed")],
                children,
            )
        }
    }
}

fn empty(text: &str) -> Node {
    slot("p", "profile-empty", vec![Node::text(text)])
}

fn list(name: &str, items: Vec<Node>) -> Node {
    Node::element("ul", &[("role", "list"), ("data-slot", name)], items)
}

// ── The theme ────────────────────────────────────────────────────────────────

fn theme(props: &RenderProps, value: Theme) -> Node {
    let words = &props.words;
    let saves = given(&props.action).is_some();
    let option = |theme: Theme, name: &str, label: &str| {
        let mut pictures = Vec::new();
        for shown in ["light", "dark"] {
            if name == shown || name == "system" {
                pictures.push(Node::element(
                    "span",
                    &[("data-theme-preview", shown)],
                    vec![],
                ));
            }
        }
        slot(
            "label",
            "theme-choice-option",
            vec![
                Node::with(
                    "input",
                    &[
                        ("type", Some("radio")),
                        ("name", Some("theme")),
                        ("value", Some(name)),
                        ("checked", (theme == value).then_some("")),
                    ],
                    vec![],
                ),
                // A picture of the two themes, so the same black and white in both.
                Node::element(
                    "span",
                    &[
                        ("aria-hidden", "true"),
                        ("data-slot", "theme-choice-preview"),
                    ],
                    pictures,
                ),
                slot("span", "theme-choice-label", vec![Node::text(label)]),
            ],
        )
    };
    let options = Node::element(
        "div",
        &[
            ("role", "radiogroup"),
            ("aria-label", &*words.theme),
            ("data-slot", "theme-choice"),
        ],
        vec![
            option(Theme::System, "system", &words.theme_system),
            option(Theme::Light, "light", &words.theme_light),
            option(Theme::Dark, "dark", &words.theme_dark),
        ],
    );
    let mut children = vec![options];
    if saves {
        children.push(slot(
            "div",
            "profile-actions",
            vec![button("outline", None, None, &words.save)],
        ));
    }
    children.push(status(props));
    form(props, None, children)
}

// ── Devices and organizations ────────────────────────────────────────────────

fn devices(props: &RenderProps, all: &[Device]) -> Node {
    let words = &props.words;
    if all.is_empty() {
        return empty(&words.devices_empty);
    }
    let signs_out = given(&props.action).is_some();
    let rows = all
        .iter()
        .map(|device| {
            let detail: Vec<&str> = device
                .current
                .then_some(&*words.this_device)
                .into_iter()
                .chain(given(&device.detail))
                .collect();
            let mut text = vec![plain("span", &device.name)];
            if !detail.is_empty() {
                text.push(hint(detail.join(", ")));
            }
            let mut children = vec![
                Node::element(
                    "span",
                    &[("aria-hidden", "true"), ("data-slot", "profile-row-icon")],
                    vec![icon(given(&device.icon).unwrap_or("smartphone"))],
                ),
                slot("span", "profile-row-text", text),
            ];
            if signs_out && !device.current {
                let name = fill(&words.sign_out_device, &[("name", &device.name)]);
                children.push(button(
                    "outline",
                    Some(&name),
                    Some(("device", &device.id)),
                    &words.sign_out,
                ));
            }
            slot("li", "profile-row", children)
        })
        .collect();
    form(props, None, vec![list("device-list", rows), status(props)])
}

fn organizations(props: &RenderProps, all: &[Organization]) -> Node {
    if all.is_empty() {
        return empty(&props.words.organizations_empty);
    }
    let rows = all
        .iter()
        .map(|one| {
            let mut role = vec![plain("strong", &one.role)];
            role.extend(given(&one.allows).map(|line| Node::text(format!(". {line}"))));
            let href = given(&one.href).and_then(safe);
            let mut children = vec![
                photo(&one.name, given(&one.logo), "sm"),
                slot(
                    "span",
                    "profile-row-text",
                    vec![plain("span", &one.name), slot("span", "profile-hint", role)],
                ),
            ];
            if href.is_some() {
                children.push(icon("chevron-right"));
            }
            Node::element(
                "li",
                &[],
                vec![Node::with(
                    if href.is_some() { "a" } else { "span" },
                    &[
                        ("href", href.as_deref()),
                        ("data-slot", Some("profile-row")),
                    ],
                    children,
                )],
            )
        })
        .collect();
    list("organization-list", rows)
}

// ── Interests and activities ─────────────────────────────────────────────────

fn chips(props: &RenderProps, label: &str, options: &[&Choice], chosen: &[String]) -> Node {
    let fixed = given(&props.action).is_none();
    Node::element(
        "div",
        &[
            ("role", "group"),
            ("aria-label", label),
            ("data-slot", "profile-chips"),
        ],
        options
            .iter()
            .map(|option| {
                let on = chosen.contains(&option.id);
                let mut children: Vec<Node> = on.then(|| icon("check")).into_iter().collect();
                children.push(Node::text(option.label.as_str()));
                Node::with(
                    "button",
                    &[
                        ("type", Some("submit")),
                        ("name", Some(if on { "remove" } else { "add" })),
                        ("value", Some(&option.id)),
                        ("aria-pressed", Some(if on { "true" } else { "false" })),
                        ("disabled", fixed.then_some("")),
                        ("data-slot", Some("profile-chip")),
                    ],
                    children,
                )
            })
            .collect(),
    )
}

fn sign_in_line(props: &RenderProps, sign_in: &SignIn) -> Node {
    slot(
        "div",
        "profile-sign-in",
        vec![
            plain(
                "p",
                given(&sign_in.text).unwrap_or(&props.words.sign_in_to_keep),
            ),
            link_button(&sign_in.href, vec![Node::text(&*props.words.sign_in)]),
        ],
    )
}

fn interests(
    props: &RenderProps,
    all: &[Choice],
    chosen: &[String],
    sign_in: Option<&SignIn>,
) -> Node {
    if all.is_empty() {
        return empty(&props.words.interests_empty);
    }
    let mut children: Vec<Node> = sign_in
        .map(|s| sign_in_line(props, s))
        .into_iter()
        .collect();
    let options: Vec<&Choice> = all.iter().collect();
    children.push(chips(props, &props.words.interests, &options, chosen));
    children.push(status(props));
    form(props, Some("interest-picker"), children)
}

fn activity_groups(
    props: &RenderProps,
    all: &[Interest],
    interests: &[String],
    chosen: &[String],
    add_href: Option<&str>,
    sign_in: Option<&SignIn>,
) -> Node {
    let words = &props.words;
    let offers: Vec<Offer> = all
        .iter()
        .map(|i| Offer {
            id: i.id.clone(),
            activities: i.activities.iter().map(|a| a.id.clone()).collect(),
        })
        .collect();
    let shown = activities(&offers, interests, chosen);
    let mut children: Vec<Node> = sign_in
        .map(|s| sign_in_line(props, s))
        .into_iter()
        .collect();
    if shown.groups.is_empty() {
        children.push(slot(
            "p",
            "profile-hint",
            vec![Node::text(if interests.is_empty() {
                &*words.activities_first
            } else {
                &*words.activities_none
            })],
        ));
    }
    let group = |label: &str, options: &[&Choice]| {
        slot(
            "div",
            "activity-group",
            vec![plain("h3", label), chips(props, label, options, chosen)],
        )
    };
    for one in all
        .iter()
        .filter(|i| shown.groups.iter().any(|g| g.id == i.id))
    {
        let options: Vec<&Choice> = one.activities.iter().collect();
        children.push(group(&one.label, &options));
    }
    // Still chosen under an interest that no longer is, so that they can be taken off.
    let others: Vec<&Choice> = shown
        .others
        .iter()
        .filter_map(|id| all.iter().flat_map(|i| &i.activities).find(|a| a.id == *id))
        .collect();
    if !others.is_empty() {
        children.push(group(&words.activities_other, &others));
    }
    children.extend(
        add_href
            .map(|href| link_button(href, vec![icon("plus"), Node::text(&*words.add_interest)])),
    );
    children.push(status(props));
    form(props, Some("activity-picker"), children)
}

// ── An address ───────────────────────────────────────────────────────────────

fn address(props: &RenderProps, label: &str, value: &str, description: Option<&str>) -> Node {
    let words = &props.words;
    let field = format!("{}-field", props.id);
    let below = format!("{}-hint", props.id);
    let fixed = given(&props.action).is_none();
    let mut children = vec![
        Node::element("label", &[("for", field.as_str())], vec![Node::text(label)]),
        Node::with(
            "input",
            &[
                ("id", Some(&field)),
                ("name", Some("address")),
                ("autocomplete", Some("street-address")),
                ("value", Some(value)),
                ("aria-describedby", description.map(|_| below.as_str())),
                ("readonly", fixed.then_some("")),
                ("data-slot", Some("input")),
            ],
            vec![],
        ),
    ];
    children.extend(description.map(|text| {
        Node::element(
            "p",
            &[("id", below.as_str()), ("data-slot", "profile-hint")],
            vec![Node::text(text)],
        )
    }));
    if !fixed {
        let mut buttons = vec![button("default", None, None, &words.save)];
        if !value.is_empty() {
            buttons.push(button(
                "ghost",
                None,
                Some(("remove", "address")),
                &words.remove,
            ));
        }
        children.push(slot("div", "profile-actions", buttons));
    }
    children.push(status(props));
    form(props, Some("address-form"), children)
}

// ── The apps ─────────────────────────────────────────────────────────────────

fn apps(props: &RenderProps, all: &[App], current: Option<&str>) -> Node {
    let rows = all
        .iter()
        .map(|app| {
            let here = current == Some(app.id.as_str());
            let mut text = vec![plain("span", &app.name)];
            if here {
                text.push(hint(&*props.words.you_are_here));
            }
            let mut children = vec![
                Node::with(
                    "span",
                    &[
                        ("aria-hidden", Some("true")),
                        ("data-slot", Some("app-list-icon")),
                        ("data-mineral", app.tone.as_deref()),
                    ],
                    vec![icon(&app.icon)],
                ),
                slot("span", "profile-row-text", text),
            ];
            if !here {
                children.push(icon("chevron-right"));
            }
            let href = (!here).then(|| safe(&app.href)).flatten();
            Node::element(
                "li",
                &[],
                vec![Node::with(
                    if here { "span" } else { "a" },
                    &[
                        ("href", href.as_deref()),
                        ("aria-current", here.then_some("true")),
                        ("data-slot", Some("profile-row")),
                    ],
                    children,
                )],
            )
        })
        .collect();
    list("app-list", rows)
}

// ── Welcome ──────────────────────────────────────────────────────────────────

fn welcome(props: &RenderProps, name: &str, src: Option<&str>, asks_photo: bool) -> Node {
    let words = &props.words;
    let field = format!("{}-name", props.id);
    let file = format!("{}-photo", props.id);
    let action = given(&props.action).and_then(safe);
    let mut children = vec![
        slot(
            "div",
            "welcome-step-intro",
            vec![
                plain("h1", &words.welcome),
                plain("p", &words.welcome_reason),
            ],
        ),
        photo(name, src, "lg"),
    ];
    if asks_photo {
        children.push(slot(
            "div",
            "welcome-step-photo",
            vec![
                Node::element(
                    "input",
                    &[
                        ("type", "file"),
                        ("id", file.as_str()),
                        ("name", "photo"),
                        ("accept", "image/*"),
                        ("data-slot", "profile-spoken"),
                    ],
                    vec![],
                ),
                Node::element(
                    "label",
                    &[
                        ("for", file.as_str()),
                        ("data-slot", "button"),
                        ("data-variant", "outline"),
                        ("data-size", "default"),
                    ],
                    vec![
                        icon("camera"),
                        Node::text(if src.is_some() {
                            &*words.welcome_change_photo
                        } else {
                            &*words.welcome_add_photo
                        }),
                    ],
                ),
            ],
        ));
    }
    children.push(slot(
        "div",
        "welcome-step-field",
        vec![
            Node::element(
                "label",
                &[("for", field.as_str())],
                vec![Node::text(&*words.full_name)],
            ),
            Node::element(
                "input",
                &[
                    ("id", field.as_str()),
                    ("name", "name"),
                    ("autocomplete", "name"),
                    ("required", ""),
                    ("value", name),
                    ("data-slot", "input"),
                ],
                vec![],
            ),
        ],
    ));
    children.push(Node::element(
        "button",
        &[
            ("type", "submit"),
            ("data-slot", "button"),
            ("data-variant", "default"),
            ("data-size", "lg"),
        ],
        vec![Node::text(&*words.welcome_continue)],
    ));
    children.push(status(props));
    Node::with(
        "form",
        &[
            ("method", Some("post")),
            ("enctype", asks_photo.then_some("multipart/form-data")),
            ("action", action.as_deref()),
            ("data-slot", Some("welcome-step")),
        ],
        children,
    )
}

fn texts(value: &Json) -> Vec<String> {
    let all = value.list().iter().filter_map(Json::text);
    all.map(str::to_owned).collect()
}

fn each<T>(value: &Json, one: impl Fn(&Json) -> Result<T, Error>) -> Result<Vec<T>, Error> {
    value.list().iter().map(one).collect()
}

fn read_choice(value: &Json) -> Result<Choice, Error> {
    Ok(Choice {
        id: need(value, "id")?,
        label: need(value, "label")?,
    })
}

/// The props, as a host that is not Rust gives them, by the names the contract has.
/// `part` says which one, and `loading` and `failed` say where its things are.
///
/// # Errors
///
/// No such part, or a thing in it that lacks what it can't be drawn without.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let props = given.props;
    fn state<T>(props: &Json, here: T) -> Read<T> {
        if props.get("loading").is_true() {
            Read::Loading
        } else if props.get("failed").is_true() {
            Read::Failed {
                retry_href: said(props, "retryHref"),
            }
        } else {
            Read::Here(here)
        }
    }
    let sign_in = match props.get("signIn") {
        Json::Null => None,
        value => Some(SignIn {
            href: need(value, "href")?,
            text: said(value, "text"),
        }),
    };
    let chosen = texts(props.get("chosen"));
    let part = match need(props, "part")?.as_str() {
        "theme" => Part::Theme {
            value: match props.get("value").text() {
                Some("light") => Theme::Light,
                Some("dark") => Theme::Dark,
                _ => Theme::System,
            },
        },
        "devices" => Part::Devices(state(
            props,
            each(props.get("devices"), |one| {
                Ok(Device {
                    id: need(one, "id")?,
                    name: need(one, "name")?,
                    detail: said(one, "detail"),
                    current: one.get("current").is_true(),
                    icon: said(one, "icon"),
                })
            })?,
        )),
        "organizations" => Part::Organizations(state(
            props,
            each(props.get("organizations"), |one| {
                Ok(Organization {
                    name: need(one, "name")?,
                    role: need(one, "role")?,
                    allows: said(one, "allows"),
                    logo: said(one, "logo"),
                    href: said(one, "href"),
                })
            })?,
        )),
        "interests" => Part::Interests {
            list: state(props, each(props.get("list"), read_choice)?),
            chosen,
            sign_in,
        },
        "activities" => Part::Activities {
            list: state(
                props,
                each(props.get("list"), |one| {
                    Ok(Interest {
                        id: need(one, "id")?,
                        label: need(one, "label")?,
                        activities: each(one.get("activities"), read_choice)?,
                    })
                })?,
            ),
            interests: texts(props.get("interests")),
            chosen,
            add_href: given.text("addHref"),
            sign_in,
        },
        "address" => Part::Address {
            label: need(props, "label")?,
            value: state(props, given.text("value").unwrap_or_default()),
            description: given.text("description"),
        },
        "apps" => Part::Apps {
            apps: read_apps(props)?,
            current: given.text("current"),
        },
        "welcome" => Part::Welcome {
            name: given.text("name").unwrap_or_default(),
            photo: given.text("photo"),
            asks_photo: props.get("asksPhoto").is_true(),
        },
        other => return Err(Error::new(format!("part can't be \"{other}\""))),
    };
    let words = match props.get("words") {
        Json::Object(pairs) => pairs.as_slice(),
        _ => &[],
    };
    let result = props.get("said");
    let own = RenderProps::new(part);
    Ok(RenderProps {
        part: own.part,
        action: given.text("action"),
        said: match (result.get("kind").text(), said(result, "text")) {
            (Some("saved"), Some(text)) => Some(Said::Saved(text)),
            (Some("failed"), Some(text)) => Some(Said::Failed(text)),
            _ => None,
        },
        words: Words::given(
            words
                .iter()
                .filter_map(|(key, word)| Some((key.as_str(), word.text()?))),
        ),
        id: given.text("id").unwrap_or(own.id),
    })
}

/// The part as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let words = &props.words;
    let (name, inside) = match &props.part {
        Part::Theme { value } => ("theme", theme(props, *value)),
        Part::Devices(all) => (
            "devices",
            answer(
                props,
                all,
                &words.devices_loading,
                &words.devices_failed,
                |all| devices(props, all),
            ),
        ),
        Part::Organizations(all) => (
            "organizations",
            answer(
                props,
                all,
                &words.organizations_loading,
                &words.organizations_failed,
                |all| organizations(props, all),
            ),
        ),
        Part::Interests {
            list,
            chosen,
            sign_in,
        } => (
            "interests",
            answer(
                props,
                list,
                &words.interests_loading,
                &words.interests_failed,
                |all| interests(props, all, chosen, sign_in.as_ref()),
            ),
        ),
        Part::Activities {
            list,
            interests,
            chosen,
            add_href,
            sign_in,
        } => (
            "activities",
            answer(
                props,
                list,
                &words.activities_loading,
                &words.activities_failed,
                |all| {
                    activity_groups(
                        props,
                        all,
                        interests,
                        chosen,
                        given(add_href),
                        sign_in.as_ref(),
                    )
                },
            ),
        ),
        Part::Address {
            label,
            value,
            description,
        } => (
            "address",
            answer(
                props,
                value,
                &about(&words.address_loading, label),
                &about(&words.address_failed, label),
                |value| address(props, label, value, given(description)),
            ),
        ),
        Part::Apps { apps: all, current } => ("apps", apps(props, all, given(current))),
        Part::Welcome {
            name,
            photo,
            asks_photo,
        } => ("welcome", welcome(props, name, given(photo), *asks_photo)),
    };
    Node::element(
        "div",
        &[("data-slot", "mzizi-profile-parts"), ("data-part", name)],
        vec![inside],
    )
}

/// Render the part to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/profile-parts.contract.json`, the one contract every build shares: edit the contract file, never
/// this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-profile-parts"
  uses device-list
  uses button
  when default shows button "Sign out"
  when theme shows label "Device"
  when organizations shows a "Mutare Growers"
  when welcome shows h1 "Welcome"
  when address shows label "Home address"
  when localised shows button "Buda"
end"#;
