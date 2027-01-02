//! What the cards and pages of the Work, Health and Developer families have in common, so each is
//! written once: what stands there while the record is on its way or can't be had, the top of a card, its
//! figures, a state in words, the form its buttons send, and the frame of a page.
//! `styles/pattern/mzizi-records.css` draws them, over `mzizi-parts.css`.

use mzizi_core::Error;
use mzizi_core::json::fill;
use mzizi_core::number::Decimal;
use mzizi_resilience::section_error::State;

use crate::components::app_page_header;
use crate::components::empty::EmptyLook;
use crate::components::empty_state;
use crate::components::section_error_boundary;
use crate::draw::Given;
use crate::kit::{address, heading, said, submit};
use crate::node::{El, Node, el};
use crate::parts::{icon, keep, words};

/// What a colour says. The words beside it always say it too.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tone {
    /// Nothing.
    #[default]
    Plain,
    /// It is under way, or good to know.
    Info,
    /// It is well.
    Good,
    /// Somebody should look.
    Warning,
    /// It is wrong.
    Bad,
}

impl Tone {
    /// The `data-tone` value.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Info => "info",
            Self::Good => "good",
            Self::Warning => "warning",
            Self::Bad => "bad",
        }
    }
}

// ── Nothing to show yet ──────────────────────────────────────────────────────

/// What stands in the place of a part whose record is on its way or can't be had.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Instead {
    /// It is not here yet.
    pub loading: bool,
    /// It went wrong, or there is no such thing.
    pub failed: Option<State>,
    /// What the part is called where it stands: "Your vitals".
    pub label: String,
    /// What a screen reader says while it loads.
    pub loading_word: String,
    /// The title of the failed version, in place of "<label> couldn't load".
    pub title: Option<String>,
    /// What to do next, in place of the usual words.
    pub message: Option<String>,
    /// The words of the link that tries again.
    pub retry_word: String,
    /// Where trying again leads: the page's own address.
    pub retry_href: String,
}

impl Instead {
    /// Read `loading`, `state`, `label`, `retryHref` and the words for them.
    ///
    /// # Errors
    ///
    /// `state` is not one of `failed` and `missing`.
    pub fn read(given: &Given<'_>, own: &str) -> Result<Self, Error> {
        let label = given.some("label").unwrap_or_else(|| own.to_owned());
        let loading = given.word("loading", "Loading: {label}");
        Ok(Self {
            loading: given.flag("loading"),
            failed: match given.text("state").as_deref() {
                None => None,
                Some("failed") => Some(State::Failed),
                Some("missing") => Some(State::Missing),
                Some(other) => return Err(Error::new(format!("state can't be \"{other}\""))),
            },
            loading_word: fill(&loading, &[("label", &label)]),
            title: given
                .props
                .get("words")
                .get("failed")
                .text()
                .map(str::to_owned),
            message: given
                .props
                .get("words")
                .get("failedMessage")
                .text()
                .map(str::to_owned),
            retry_word: given.word("retry", "Try again"),
            retry_href: given.text("retryHref").unwrap_or_default(),
            label,
        })
    }

    /// Whether it stands there now.
    #[must_use]
    pub const fn is(&self) -> bool {
        self.loading || self.failed.is_some()
    }

    /// A text the part can't do without, which there is none of yet while this stands there.
    ///
    /// # Errors
    ///
    /// It is missing, and the part is to be drawn.
    pub fn need(&self, given: &Given<'_>, name: &str) -> Result<String, Error> {
        if self.is() {
            Ok(given.text(name).unwrap_or_default())
        } else {
            given.need(name)
        }
    }

    /// The part's own frame with this in it, or nothing where the part is to be drawn.
    #[must_use]
    pub fn draw(&self, frame: El, lines: usize) -> Option<Node> {
        let held = self.held(lines, true, 3)?;
        Some(self.wait(frame).child(held).into())
    }

    /// The frame, which says while it loads that it does.
    pub fn wait(&self, frame: El) -> El {
        if self.loading && self.failed.is_none() {
            frame.attr("data-loading", "true").attr("aria-busy", "true")
        } else {
            frame
        }
    }

    /// What stands in the frame, or nothing where the part is to be drawn. It is `plain` inside a card,
    /// which has the edge already.
    #[must_use]
    pub fn held(&self, lines: usize, plain: bool, level: u8) -> Option<Node> {
        if let Some(state) = self.failed {
            return Some(section_error_boundary::node(
                &section_error_boundary::RenderProps {
                    plain,
                    level,
                    title: self.title.clone(),
                    message: self.message.clone(),
                    retry_label: self.retry_word.clone(),
                    retry_href: self.retry_href.clone(),
                    ..section_error_boundary::RenderProps::new(self.label.as_str())
                },
                state,
            ));
        }
        self.loading.then(|| {
            let line = |_| {
                el("span")
                    .attr("data-slot", "skeleton")
                    .attr("aria-hidden", "true")
            };
            Node::fragment(vec![said(&self.loading_word), Node::each(0..lines, line)])
        })
    }
}

/// What a list says when there is nothing in it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Nothing {
    /// That there is none.
    pub title: String,
    /// What will show up here, or what to do.
    pub message: Option<String>,
}

impl Nothing {
    /// Read `emptyTitle` and `emptyMessage`.
    #[must_use]
    pub fn read(given: &Given<'_>, title: &str, message: &str) -> Self {
        Self {
            title: given.or("emptyTitle", title),
            message: Some(given.or("emptyMessage", message)).filter(|m| !m.is_empty()),
        }
    }

    /// It, with a picture of what is not there.
    #[must_use]
    pub fn node(&self, glyph: &str, level: u8) -> Node {
        empty_state::node(&empty_state::RenderProps {
            title: self.title.clone(),
            message: self.message.clone(),
            icon: Some(glyph.to_owned()),
            level,
            look: EmptyLook::Plain,
            ..empty_state::RenderProps::default()
        })
    }
}

// ── A card ───────────────────────────────────────────────────────────────────

/// The frame of a card about one record.
pub fn card(tag: &'static str, slot: &str) -> El {
    el(tag).attr("data-slot", slot).attr("data-record", "card")
}

/// The top of a card: a mark, its name and what stands under it, and what stands at the end.
#[must_use]
pub fn top(mark: Option<Node>, named: Vec<Node>, end: Vec<Node>) -> Node {
    el("div")
        .attr("data-slot", "record-top")
        .child(mark)
        .child(el("div").attr("data-slot", "record-named").child(named))
        .child((!end.is_empty()).then(|| el("div").attr("data-slot", "record-end").child(end)))
        .into()
}

/// A quiet line.
pub fn note(text: &str) -> El {
    words("p", "record-note", text)
}

/// Short facts in one line, each with a dot between it and the one before.
#[must_use]
pub fn facts(of: &[Option<&str>]) -> Option<Node> {
    let of: Vec<&str> = of
        .iter()
        .copied()
        .flatten()
        .filter(|t| !t.is_empty())
        .collect();
    (!of.is_empty()).then(|| {
        el("p")
            .attr("data-slot", "record-facts")
            .child(Node::each(of, |text| el("span").text(text).text(" ")))
            .into()
    })
}

/// An icon on a quiet square, for a card with no picture.
#[must_use]
pub fn mark(glyph: &str) -> Node {
    el("span")
        .attr("data-slot", "record-mark")
        .child(icon(glyph))
        .into()
}

/// A word on a tint.
pub fn pill(tone: Tone, text: &str) -> El {
    words("span", "pill", text).attr("data-tone", tone.slug())
}

/// How something stands: a dot and the word for it.
pub fn state(tone: Tone, text: &str) -> El {
    words("span", "record-state", text).attr("data-tone", tone.slug())
}

/// A figure and what it is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Figure {
    /// What it is: "Uptime".
    pub label: String,
    /// What it comes to: "99.98%".
    pub value: String,
    /// What the colour of it says, where a word beside it says so too.
    pub tone: Tone,
}

impl Figure {
    /// A figure with no colour.
    #[must_use]
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            tone: Tone::Plain,
        }
    }
}

/// The figures of a card, side by side where there is room for each.
#[must_use]
pub fn figures(of: &[Figure]) -> Option<Node> {
    (!of.is_empty()).then(|| {
        el("dl")
            .attr("data-slot", "figures")
            .child(Node::each(of, |one| {
                el("div")
                    .attr("data-slot", "figure")
                    .attr("data-tone", one.tone.slug())
                    .child(el("dt").text(&one.label))
                    .child(el("dd").text(&one.value))
            }))
            .into()
    })
}

/// Short words with an edge of their own: skills, tags, events. Every one is there.
#[must_use]
pub fn chips(of: &[String], label: &str) -> Option<Node> {
    (!of.is_empty()).then(|| {
        el("ul")
            .attr("data-slot", "record-chips")
            .attr("aria-label", label)
            .attr("role", "list")
            .child(Node::each(of, |one| words("li", "record-chip", one)))
            .into()
    })
}

/// How far something is, as a bar with its words.
#[must_use]
pub fn bar(value: &str, max: &str, tone: Tone, name: &str, shown: &str) -> Node {
    el("div")
        .attr("data-slot", "record-bar")
        .attr("data-tone", tone.slug())
        .child(
            el("progress")
                .attr("value", value)
                .attr("max", max)
                .attr("aria-label", name)
                .attr("aria-valuetext", shown),
        )
        .child(el("span").attr("aria-hidden", "true").text(shown))
        .into()
}

// ── What can be done ─────────────────────────────────────────────────────────

/// Where the buttons of a part send what they ask for, and what goes with it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Form {
    /// The app's own address that takes it. With none, nothing can be pressed.
    pub action: Option<String>,
    /// What else is sent, such as the id of the record or the page's token.
    pub fields: Vec<(String, String)>,
}

impl Form {
    /// Read `action` and `fields`.
    #[must_use]
    pub fn read(given: &Given<'_>) -> Self {
        Self {
            action: given.some("action").as_deref().and_then(address),
            fields: given.pairs("fields"),
        }
    }

    /// The form, where there is somewhere to send it.
    #[must_use]
    pub fn start(&self) -> Option<El> {
        self.action.as_ref().map(|to| {
            el("form")
                .attr("method", "post")
                .attr("action", to)
                .child(keep(&self.fields))
        })
    }

    /// The form with a row of buttons in it: each its look, the value it sends as `do`, and its word.
    #[must_use]
    pub fn buttons(&self, of: &[(&str, &str, &str)]) -> Option<Node> {
        let form = self.start().filter(|_| !of.is_empty())?;
        Some(
            form.attr("data-slot", "card-controls")
                .child(Node::each(of, |(variant, value, word)| {
                    submit(
                        variant,
                        "default",
                        Some(("do", value)),
                        vec![Node::text(*word)],
                    )
                }))
                .into(),
        )
    }
}

/// A link drawn as a button, or nothing where the address is none.
#[must_use]
pub fn go(variant: &str, href: &str, word: &str) -> Option<Node> {
    address(href).map(|href| {
        el("a")
            .attr("data-slot", "button")
            .attr("data-variant", variant)
            .attr("data-size", "default")
            .attr("href", href)
            .text(word)
            .into()
    })
}

/// The words of a button that copies.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CopyWords {
    /// What it copies.
    pub label: String,
    /// Said once it is copied.
    pub copied: String,
    /// Said where the browser refuses, after the text is selected.
    pub refused: String,
}

impl CopyWords {
    /// Read `copy`, `copied` and `copyRefused` from the part's words.
    #[must_use]
    pub fn read(given: &Given<'_>, own: &str) -> Self {
        Self {
            label: given.word("copy", own),
            copied: given.word("copied", "Copied"),
            refused: given.word("copyRefused", "Selected. Copy it with your keyboard."),
        }
    }

    /// The button, which copies the text of the element with this id. It can't work without a script, so
    /// it is hidden until the script of `mzizi-copy-button` shows it, and the text can be selected by hand.
    #[must_use]
    pub fn node(&self, target: &str) -> Node {
        el("span")
            .attr("data-slot", "mzizi-copy-button")
            .attr("data-target", target)
            .attr("data-copied", &self.copied)
            .attr("data-failed", &self.refused)
            .attr("hidden", "")
            .child(
                el("button")
                    .attr("type", "button")
                    .attr("aria-label", &self.label)
                    .attr("title", &self.label)
                    .attr("data-slot", "copy-button-press")
                    .child(icon("copy")),
            )
            .child(
                el("span")
                    .attr("role", "status")
                    .attr("data-slot", "copy-said"),
            )
            .into()
    }
}

/// A whole number, as a reader of `locale` writes it.
#[must_use]
pub fn counted(n: u32, locale: &str) -> String {
    Decimal::from(n).format(locale)
}

// ── A page ───────────────────────────────────────────────────────────────────

/// What every page of these families takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Page {
    /// Its `<h1>`.
    pub title: String,
    /// One line about it.
    pub description: Option<String>,
    /// The shell round it has the page's `<main>` already.
    pub in_shell: bool,
    /// What stands there while it loads or where it can't be had.
    pub instead: Instead,
    /// What can be done.
    pub actions: Vec<Node>,
}

impl Page {
    /// Read `title`, `description`, `inShell` and the slot `actions`. `own` is its heading where the app gives
    /// none, and `what` is what didn't come then: "The jobs couldn't load" under the heading "Jobs".
    ///
    /// # Errors
    ///
    /// `state` is not one there is.
    pub fn read(given: &Given<'_>, own: &str, what: &str) -> Result<Self, Error> {
        let title = given.some("title");
        Ok(Self {
            description: given.some("description"),
            in_shell: given.flag("inShell"),
            instead: Instead::read(given, title.as_deref().unwrap_or(what))?,
            actions: given.content("actions"),
            title: title.unwrap_or_else(|| own.to_owned()),
        })
    }

    /// The page: its heading, what `stays` when its data can't be had, such as a search, and then what is
    /// on it, or what stands there instead.
    #[must_use]
    pub fn node(&self, slot: &str, stays: Vec<Node>, inside: Vec<Node>) -> Node {
        let frame = el(if self.in_shell { "div" } else { "main" })
            .attr("data-slot", slot)
            .attr("data-record", "page");
        self.instead
            .wait(frame)
            .child(app_page_header::node(&app_page_header::RenderProps {
                description: self.description.clone(),
                actions: self.actions.clone(),
                ..app_page_header::RenderProps::new(self.title.as_str())
            }))
            .child(stays)
            .child(match self.instead.held(6, false, 2) {
                Some(instead) => instead,
                None => Node::fragment(inside),
            })
            .into()
    }
}

/// A slot of a page that the app filled, in an element with a name of its own.
#[must_use]
pub fn held(slot: &str, inside: &[Node]) -> Option<Node> {
    (!inside.is_empty()).then(|| {
        el("div")
            .attr("data-slot", slot)
            .child(Node::fragment(inside.to_vec()))
            .into()
    })
}

/// A part of a page with its own heading, where there is something in it.
#[must_use]
pub fn section(title: &str, level: u8, inside: &[Node]) -> Option<Node> {
    (!inside.is_empty()).then(|| {
        el("section")
            .attr("data-slot", "record-section")
            .attr("aria-label", title)
            .child(words(heading(level), "record-heading", title))
            .child(Node::fragment(inside.to_vec()))
            .into()
    })
}
