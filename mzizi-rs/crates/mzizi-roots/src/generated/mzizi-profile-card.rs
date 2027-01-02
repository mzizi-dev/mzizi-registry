// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-profile-card.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! PROFILE CARD — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/app/profile-card.contract.json`: the top of a person's own pages,
//! with the band of hexagons or their own cover, a round photo or initials, the name, one useful
//! line and the email. `View::Settings` is the same card, shorter, with the page's title. One corner
//! button leads from each page to the other.
//!
//! The camera and the pencil are links to the forms that change the photo and the name; leave the
//! address out and the control is not drawn. [`Who::Nobody`] is for someone who is not signed in,
//! and [`Who::Failed`] for details that could not be read: the card says so in words, never as an
//! empty profile.
//!
//! The initials are `mzizi_core::account::person::initials`.
//!
//! Unstyled: `styles/pattern/mzizi-profile.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust; parts inside parts; json.

use mzizi_core::Error;
use mzizi_core::account::person::initials;
use mzizi_core::json::{Json, need, said};

use super::markdown_renderer::{MarkdownLinks, safe_href};
use super::site_icon;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// Which page the card is at the top of.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum View {
    /// Their profile.
    #[default]
    Profile,
    /// Their settings: shorter, with the page's title.
    Settings,
}

/// A person, as far as the app knows them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Person {
    /// The full name, as one field.
    pub name: Option<String>,
    /// Their photo.
    pub photo: Option<String>,
    /// Their own picture in place of the hexagons.
    pub cover: Option<String>,
    /// Such as `@tendai`.
    pub handle: Option<String>,
    /// One useful line under the name, such as a town or a role.
    pub detail: Option<String>,
    /// The name of its icon.
    pub detail_icon: Option<String>,
    /// Their email.
    pub email: Option<String>,
}

/// Whose card it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Who {
    /// Someone who is signed in.
    Person(Person),
    /// Nobody is signed in.
    Nobody {
        /// Where "Sign in" goes.
        href: String,
        /// The line above it.
        text: Option<String>,
    },
    /// The details could not be read.
    Failed {
        /// Where "Try again" goes: this page's own address.
        retry_href: Option<String>,
    },
}

/// The card's own words, in the reader's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    /// The card's name, and the name of someone who has given none.
    pub your_profile: String,
    /// Said where the details could not be read.
    pub failed: String,
    /// The link that reads them again.
    pub retry: String,
    /// The heading, and the line in Settings, where nobody is signed in.
    pub not_signed_in: String,
    /// The line on the profile where nobody is signed in.
    pub sign_in_to: String,
    /// The button.
    pub sign_in: String,
    /// The camera, where there is a photo.
    pub change_photo: String,
    /// The camera, where there is none.
    pub add_photo: String,
    /// The pencil.
    pub change_name: String,
}

impl Default for Words {
    fn default() -> Self {
        Self {
            your_profile: "Your profile".to_owned(),
            failed: "Your details did not load.".to_owned(),
            retry: "Try again".to_owned(),
            not_signed_in: "You are not signed in".to_owned(),
            sign_in_to: "Sign in to see your profile in every app".to_owned(),
            sign_in: "Sign in".to_owned(),
            change_photo: "Change your photo".to_owned(),
            add_photo: "Add a photo".to_owned(),
            change_name: "Change your name".to_owned(),
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// Which page it is at the top of.
    pub view: View,
    /// Whose card it is.
    pub who: Who,
    /// The title in Settings.
    pub title: String,
    /// Where the corner button leads: Settings from the profile, and the profile from Settings.
    pub switch_href: Option<String>,
    /// Its words. "Settings" or "Profile" unless given.
    pub switch_label: Option<String>,
    /// The form that changes the photo. Draws the camera.
    pub photo_href: Option<String>,
    /// The form that changes the name. Draws the pencil.
    pub name_href: Option<String>,
    /// Beside the name: `mzizi-verified-badge`.
    pub badge: Vec<Node>,
    /// The card's own words.
    pub words: Words,
}

impl RenderProps {
    /// A card for this person, with everything else at its default.
    #[must_use]
    pub fn new(who: Who) -> Self {
        Self {
            view: View::Profile,
            who,
            title: "Settings".to_owned(),
            switch_href: None,
            switch_label: None,
            photo_href: None,
            name_href: None,
            badge: Vec::new(),
            words: Words::default(),
        }
    }
}

const TONES: [&str; 7] = [
    "cobalt",
    "tanzanite",
    "malachite",
    "gold",
    "terracotta",
    "sodalite",
    "copper",
];
const RADIUS: f64 = 35.0;

/// To one place, and a half away from zero, as the TypeScript writes it.
fn place(n: f64) -> String {
    format!("{:.1}", (n * 10.0).round() / 10.0)
}

/// The seven minerals as hexagons, 1080 wide and 150 high: the same ones as `MINERAL_HEXAGONS` in
/// `mzizi-identity.ts`.
#[must_use]
pub fn band() -> Node {
    let hexagon = |column: u8, row: u8| {
        let x = f64::from(column) * 1.5 * RADIUS;
        let y = (f64::from(row) + f64::from(column % 2) / 2.0) * 3_f64.sqrt() * RADIUS;
        let points: Vec<String> = (0..6)
            .map(|corner| {
                let angle = std::f64::consts::PI / 3.0 * f64::from(corner);
                format!(
                    "{},{}",
                    place(x + RADIUS * 0.95 * angle.cos()),
                    place(y + RADIUS * 0.95 * angle.sin())
                )
            })
            .collect();
        let tone = TONES[usize::from((column * 3 + row * 2) % 7)];
        Node::element(
            "polygon",
            &[("points", &points.join(" ")), ("data-mineral", tone)],
            vec![],
        )
    };
    Node::element(
        "svg",
        &[
            ("viewBox", "0 0 1080 150"),
            ("preserveAspectRatio", "xMidYMid slice"),
            ("aria-hidden", "true"),
            ("data-slot", "profile-band"),
        ],
        (0..22)
            .flat_map(|column| (0..4).map(move |row| (column, row)))
            .map(|(column, row)| hexagon(column, row))
            .collect(),
    )
}

fn given(text: &Option<String>) -> Option<&str> {
    text.as_deref().filter(|t| !t.is_empty())
}

/// An address to follow, where it is one.
fn address(href: &Option<String>) -> Option<String> {
    given(href).and_then(|to| safe_href(to, MarkdownLinks::Safe))
}

fn slot(tag: &'static str, name: &str, children: Vec<Node>) -> Node {
    Node::element(tag, &[("data-slot", name)], children)
}

fn line(name: &str, text: &str) -> Node {
    slot("p", name, vec![Node::text(text)])
}

fn heading(text: &str) -> Node {
    Node::element("h1", &[], vec![Node::text(text)])
}

fn icon(name: &str) -> Node {
    site_icon::node(&site_icon::RenderProps {
        name: name.to_owned(),
        ..site_icon::RenderProps::default()
    })
}

fn picture(src: &str) -> Vec<(&str, &str)> {
    vec![("src", src), ("alt", "")]
}

/// A link that is only an icon.
fn control(name: &str, href: &str, label: &str, glyph: &str) -> Node {
    Node::element(
        "a",
        &[("data-slot", name), ("href", href), ("aria-label", label)],
        vec![icon(glyph)],
    )
}

fn photo(props: &RenderProps, person: Option<&Person>) -> Node {
    let src = person.and_then(|p| address(&p.photo));
    let named = person.and_then(|p| given(&p.name).or(given(&p.email)));
    let letters = named.map(initials).filter(|i| !i.is_empty());
    let shown = match (&src, letters) {
        (Some(src), _) => Node::element("img", &picture(src), vec![]),
        (None, Some(letters)) => Node::element(
            "span",
            &[("aria-hidden", "true")],
            vec![Node::text(letters)],
        ),
        (None, None) => icon("user"),
    };
    let mut children = vec![slot("span", "profile-photo", vec![shown])];
    if let (View::Profile, Some(_), Some(href)) = (props.view, person, address(&props.photo_href)) {
        let words = &props.words;
        let label = if src.is_some() {
            &words.change_photo
        } else {
            &words.add_photo
        };
        children.push(control("profile-card-camera", &href, label, "camera"));
    }
    slot("div", "profile-card-photo", children)
}

fn about(props: &RenderProps, person: &Person) -> Vec<Node> {
    let email = given(&person.email);
    let shown = given(&person.name)
        .or(email)
        .unwrap_or(&props.words.your_profile);
    if props.view == View::Settings {
        return vec![heading(&props.title), line("profile-card-note", shown)];
    }
    let mut name = vec![heading(shown)];
    name.extend(props.badge.iter().cloned());
    if let Some(href) = address(&props.name_href) {
        name.push(control(
            "profile-card-pencil",
            &href,
            &props.words.change_name,
            "pencil",
        ));
    }
    let mut out = vec![slot("div", "profile-card-name", name)];
    out.extend(given(&person.handle).map(|handle| line("profile-card-note", handle)));
    if let Some(detail) = given(&person.detail) {
        let mut children: Vec<Node> = given(&person.detail_icon).map(icon).into_iter().collect();
        children.push(Node::element("span", &[], vec![Node::text(detail)]));
        out.push(slot("p", "profile-card-detail", children));
    }
    out.extend(
        email
            .filter(|email| *email != shown)
            .map(|email| line("profile-card-note", email)),
    );
    out
}

fn text(props: &RenderProps) -> Vec<Node> {
    let words = &props.words;
    let settings = props.view == View::Settings;
    let title = |own: &str| heading(if settings { &props.title } else { own });
    match &props.who {
        Who::Person(person) => about(props, person),
        Who::Nobody { href, text } => {
            let own = if settings {
                &words.not_signed_in
            } else {
                &words.sign_in_to
            };
            let href = safe_href(href, MarkdownLinks::Safe);
            vec![
                title(&words.not_signed_in),
                line("profile-card-note", given(text).unwrap_or(own)),
                slot(
                    "div",
                    "profile-actions",
                    vec![Node::with(
                        "a",
                        &[
                            ("href", href.as_deref()),
                            ("data-slot", Some("button")),
                            ("data-variant", Some("default")),
                            ("data-size", Some("default")),
                        ],
                        vec![Node::text(words.sign_in.as_str())],
                    )],
                ),
            ]
        }
        Who::Failed { retry_href } => {
            let mut children = vec![
                title(&words.your_profile),
                Node::element("p", &[], vec![Node::text(words.failed.as_str())]),
            ];
            children.extend(address(retry_href).map(|href| {
                Node::element(
                    "a",
                    &[
                        ("href", href.as_str()),
                        ("data-slot", "button"),
                        ("data-variant", "outline"),
                        ("data-size", "default"),
                    ],
                    vec![Node::text(words.retry.as_str())],
                )
            }));
            vec![Node::element(
                "div",
                &[("role", "alert"), ("data-slot", "profile-failed")],
                children,
            )]
        }
    }
}

/// The props, as a host that is not Rust gives them, by the names the contract has.
/// The `badge` slot stands beside the name.
///
/// # Errors
///
/// A `view` that there is not, or a `signIn` with no address.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let sign_in = given.props.get("signIn");
    let own = RenderProps::new(if given.props.get("failed").is_true() {
        Who::Failed {
            retry_href: given.text("retryHref"),
        }
    } else if *sign_in == Json::Null {
        Who::Person(Person {
            name: given.text("name"),
            photo: given.text("photo"),
            cover: given.text("cover"),
            handle: given.text("handle"),
            detail: given.text("detail"),
            detail_icon: given.text("detailIcon"),
            email: given.text("email"),
        })
    } else {
        Who::Nobody {
            href: need(sign_in, "href")?,
            text: said(sign_in, "text"),
        }
    });
    let words = given.props.get("words");
    let word = |name: &str, default: String| said(words, name).unwrap_or(default);
    Ok(RenderProps {
        view: match given.text("view").as_deref() {
            None | Some("profile") => View::Profile,
            Some("settings") => View::Settings,
            Some(other) => return Err(Error::new(format!("view can't be \"{other}\""))),
        },
        who: own.who,
        title: given.text("title").unwrap_or(own.title),
        switch_href: given.text("switchHref"),
        switch_label: given.text("switchLabel"),
        photo_href: given.text("photoHref"),
        name_href: given.text("nameHref"),
        badge: given.slot("badge").into_iter().collect(),
        // By the names `mzizi-profile-words` has for them.
        words: Words {
            your_profile: word("yourProfile", own.words.your_profile),
            failed: word("detailsFailed", own.words.failed),
            retry: word("retry", own.words.retry),
            not_signed_in: word("signedOut", own.words.not_signed_in),
            sign_in_to: word("signInReason", own.words.sign_in_to),
            sign_in: word("signIn", own.words.sign_in),
            change_photo: word("changePhoto", own.words.change_photo),
            add_photo: word("addPhoto", own.words.add_photo),
            change_name: word("changeName", own.words.change_name),
        },
    })
}

/// The card as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let settings = props.view == View::Settings;
    let person = match &props.who {
        Who::Person(person) => Some(person),
        _ => None,
    };
    let top = match person.and_then(|p| address(&p.cover)) {
        Some(cover) => {
            let mut attrs = vec![("data-slot", "profile-band")];
            attrs.extend(picture(&cover));
            Node::element("img", &attrs, vec![])
        }
        None => band(),
    };
    let mut children = vec![
        top,
        slot(
            "div",
            "profile-card-body",
            vec![
                photo(props, person),
                slot("div", "profile-card-text", text(props)),
            ],
        ),
    ];
    if let Some(href) = address(&props.switch_href) {
        let (glyph, own) = if settings {
            ("user", "Profile")
        } else {
            ("settings", "Settings")
        };
        children.push(Node::element(
            "a",
            &[
                ("data-slot", "profile-card-switch"),
                ("href", href.as_str()),
            ],
            vec![
                icon(glyph),
                Node::text(given(&props.switch_label).unwrap_or(own)),
            ],
        ));
    }
    Node::element(
        "section",
        &[
            ("data-slot", "mzizi-profile-card"),
            ("data-view", if settings { "settings" } else { "profile" }),
            (
                "aria-label",
                if settings {
                    &props.title
                } else {
                    &props.words.your_profile
                },
            ),
        ],
        children,
    )
}

/// Render the card to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/profile-card.contract.json`, the one contract every build shares: edit the contract file, never
/// this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-profile-card"
  label is "Your profile"
  uses profile-photo
  when default shows a "Settings"
  when settings shows a "Profile"
  when anonymous shows a "Sign in"
  when failed shows a "Try again"
end"#;
