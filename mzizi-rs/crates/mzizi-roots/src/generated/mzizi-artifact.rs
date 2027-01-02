// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-artifact.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! ARTIFACT — N3 brand, Mzizi Roots.
//!
//! The one build of `contracts/ui/artifact.contract.json`: something that was made, to be looked at, kept and
//! passed on. A document, code, a table, a picture, a file, a page, a chart, slides or a diagram, under one
//! head with its name, its versions and what can be done with it. Beside a chat it is a panel, and on a
//! phone a sheet over the whole screen.
//!
//! The app keeps the thing, decides who may see it, and says what can be done: only what it says is drawn.
//! What is in it was often written by a person or an assistant that the app does not control, so all of it
//! is text, and a page is shown in a frame of its own that can reach nothing ([`Page`]).
//!
//! What can't be drawn never takes the head with it: a chart with no figures in it is the failed version in
//! the body, and the name, the versions and the way out are still there.
//!
//! Unstyled: `styles/pattern/mzizi-artifact.css` draws it, over the sheets of the parts it holds.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::{Json, fill};

use crate::components::section_error_boundary::{self, State};
use crate::components::{bar_chart, diagram, dropdown_menu, empty, markdown_renderer, table, tabs};
use crate::draw::Given;
use crate::kit::{address, heading, icon, part, with, words};
use crate::node::{Node, render_to_string};

/// What was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Kind {
    /// Words to read, in Markdown.
    #[default]
    Document,
    /// Code, or any text to be read letter by letter.
    Code,
    /// Rows and columns.
    Table,
    /// A picture.
    Image,
    /// A file that is not shown here.
    File,
    /// A page or a small app.
    Page,
    /// Figures as bars.
    Chart,
    /// Slides.
    Slides,
    /// Boxes and the lines between them.
    Diagram,
}

impl Kind {
    /// All of them.
    pub const ALL: &[Self] = &[
        Self::Document,
        Self::Code,
        Self::Table,
        Self::Image,
        Self::File,
        Self::Page,
        Self::Chart,
        Self::Slides,
        Self::Diagram,
    ];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Document => "document",
            Self::Code => "code",
            Self::Table => "table",
            Self::Image => "image",
            Self::File => "file",
            Self::Page => "page",
            Self::Chart => "chart",
            Self::Slides => "slides",
            Self::Diagram => "diagram",
        }
    }

    /// What a reader calls it, and its icon.
    const fn own(self) -> (&'static str, &'static str) {
        match self {
            Self::Document => ("Document", "file"),
            Self::Code => ("Code", "code"),
            Self::Table => ("Table", "grid"),
            Self::Image => ("Picture", "image"),
            Self::File => ("File", "paperclip"),
            Self::Page => ("Page", "globe"),
            Self::Chart => ("Chart", "chart"),
            Self::Slides => ("Slides", "layers"),
            Self::Diagram => ("Diagram", "workflow"),
        }
    }
}

/// Where it stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Status {
    /// It is here.
    #[default]
    Ready,
    /// It is being fetched.
    Loading,
    /// It is being made, and what there is of it is shown.
    Making,
    /// There is nothing in it yet.
    Empty,
    /// It can't be shown.
    Failed,
}

impl Status {
    /// All of them.
    pub const ALL: &[Self] = &[
        Self::Ready,
        Self::Loading,
        Self::Making,
        Self::Empty,
        Self::Failed,
    ];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::Loading => "loading",
            Self::Making => "making",
            Self::Empty => "empty",
            Self::Failed => "failed",
        }
    }
}

/// What can be done with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Does {
    /// Copies what it says. The part does this itself.
    Copy,
    /// Saves it as a file.
    Download,
    /// Changes it, as a new version.
    Edit,
    /// Says who may see it.
    Share,
    /// Runs it, where the app says it may.
    Run,
    /// Shows the slides one at a time, over the whole screen. The part does this itself.
    Present,
}

impl Does {
    /// All of them.
    pub const ALL: &[Self] = &[
        Self::Copy,
        Self::Download,
        Self::Edit,
        Self::Share,
        Self::Run,
        Self::Present,
    ];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Copy => "copy",
            Self::Download => "download",
            Self::Edit => "edit",
            Self::Share => "share",
            Self::Run => "run",
            Self::Present => "present",
        }
    }

    const fn own(self) -> (&'static str, &'static str) {
        match self {
            Self::Copy => ("Copy", "copy"),
            Self::Download => ("Save", "download"),
            Self::Edit => ("Edit", "pencil"),
            Self::Share => ("Share", "share"),
            Self::Run => ("Run", "play"),
            Self::Present => ("Present", "maximize"),
        }
    }
}

/// Where a press leads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Way {
    /// The part does it.
    Own,
    /// An address.
    To(String),
    /// The id of a popover on the page, such as the dialog that shares it.
    Opens(String),
    /// A button with this on `data-action`, for the app to listen for.
    Press(String),
}

/// One thing that can be done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Action {
    /// What it does.
    pub does: Does,
    /// What the button says.
    pub label: String,
    /// Where a press leads.
    pub way: Way,
}

/// One version. A version never changes: an edit makes a new one.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Version {
    /// What it is called: "Version 3".
    pub label: String,
    /// When it was made, and by whom, in words.
    pub about: Option<String>,
    /// Its own address.
    pub href: String,
    /// It is the one shown.
    pub current: bool,
}

/// A page or a small app, in a frame of its own. The frame has no origin, so it can read nothing of the
/// app's: no cookie, no storage, no page round it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Page {
    /// Its markup. It runs no script and asks nothing of any other site: what it holds is all it shows.
    Markup(String),
    /// Its address, which the app serves for this. It runs its scripts only where `runs` says so.
    At {
        /// The address.
        src: String,
        /// Its scripts run, and its forms can be sent.
        runs: bool,
    },
}

/// One slide.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Slide {
    /// Its heading.
    pub title: String,
    /// What it says, in Markdown.
    pub text: String,
    /// A picture beside the words.
    pub src: Option<String>,
    /// What the picture shows.
    pub alt: String,
}

/// What it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Body {
    /// Markdown.
    Document(String),
    /// Text, as it is.
    Code(String),
    /// Rows and columns.
    Table(Box<table::RenderProps>),
    /// A picture, and what it shows.
    Image {
        /// Its address.
        src: String,
        /// What it shows.
        alt: String,
    },
    /// The name of a file, and its kind and size in words.
    File {
        /// Its name.
        name: String,
        /// Its kind and its size, in words.
        about: Option<String>,
    },
    /// A page.
    Page(Page),
    /// A chart.
    Chart(Box<bar_chart::RenderProps>),
    /// Slides.
    Slides(Vec<Slide>),
    /// A diagram.
    Diagram(Box<diagram::RenderProps>),
    /// What the app draws itself.
    Own(Vec<Node>),
    /// Nothing was given, or what was given can't be drawn.
    Nothing,
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// Unique on the page, with no space.
    pub id: String,
    /// What it is called.
    pub title: String,
    /// What was made.
    pub kind: Kind,
    /// Where it stands.
    pub status: Status,
    /// What a reader calls a thing of this kind.
    pub kind_label: String,
    /// When it was made, and by whom, in words.
    pub about: Option<String>,
    /// What it holds.
    pub body: Body,
    /// What Copy copies and what the source shows: the text it was made from.
    pub text: Option<String>,
    /// Its text can be read beside what it makes.
    pub source: bool,
    /// The address of the page shown, with its query: which of the two views is open is read from it.
    pub at: String,
    /// Its versions, the newest first.
    pub versions: Vec<Version>,
    /// What can be done with it.
    pub actions: Vec<Action>,
    /// It opens over the page, beside the app's main part: any button opens it with `popovertarget`.
    pub panel: bool,
    /// Where the button that closes it leads, where it is a page of its own.
    pub close_href: Option<String>,
    /// Where trying again leads.
    pub retry_href: String,
    /// The level of its heading.
    pub level: u8,
    /// Its own words.
    pub words: Words,
}

/// The part's own words.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(missing_docs, reason = "each is the sentence below")]
pub struct Words {
    pub actions: String,
    pub copied: String,
    pub not_copied: String,
    pub close: String,
    pub wide: String,
    pub versions: String,
    pub older: String,
    pub newest: String,
    pub views: String,
    pub preview: String,
    pub source: String,
    pub loading: String,
    pub making: String,
    pub empty: String,
    pub empty_help: String,
    pub failed: String,
    pub failed_help: String,
    pub retry: String,
    pub slide: String,
    pub back: String,
    pub next: String,
    pub end: String,
}

impl Default for Words {
    fn default() -> Self {
        let own = str::to_owned;
        Self {
            actions: own("What you can do"),
            copied: own("Copied"),
            not_copied: own("It can't be copied here. Select the words instead."),
            close: own("Close"),
            wide: own("Wider"),
            versions: own("Versions"),
            older: own("You are looking at {version}."),
            newest: own("Open the newest"),
            views: own("What is shown"),
            preview: own("Preview"),
            source: own("Source"),
            loading: own("Loading"),
            making: own("Still being made. You can read it as it grows."),
            empty: own("Nothing here yet"),
            empty_help: own("It shows here once there is something in it."),
            failed: own("{title} can't be shown"),
            failed_help: own("What was made is safe. Try again, or open another version."),
            retry: own("Try again"),
            slide: own("Slide {n} of {all}"),
            back: own("Back"),
            next: own("Next"),
            end: own("Stop"),
        }
    }
}

impl Words {
    fn read(given: Given<'_>) -> Self {
        let own = Self::default();
        let of = |name: &str, own: String| given.word(name, &own);
        Self {
            actions: of("actions", own.actions),
            copied: of("copied", own.copied),
            not_copied: of("notCopied", own.not_copied),
            close: of("close", own.close),
            wide: of("wide", own.wide),
            versions: of("versions", own.versions),
            older: of("older", own.older),
            newest: of("newest", own.newest),
            views: of("views", own.views),
            preview: of("preview", own.preview),
            source: of("source", own.source),
            loading: of("loading", own.loading),
            making: of("making", own.making),
            empty: of("empty", own.empty),
            empty_help: of("emptyHelp", own.empty_help),
            failed: of("failed", own.failed),
            failed_help: of("failedHelp", own.failed_help),
            retry: of("retry", own.retry),
            slide: of("slide", own.slide),
            back: of("back", own.back),
            next: of("next", own.next),
            end: of("end", own.end),
        }
    }
}

/// An address on the web or on this site, and nothing else: no mail, no telephone.
fn web(to: &str) -> Option<String> {
    address(to).filter(|to| !to.starts_with("mailto:") && !to.starts_with("tel:"))
}

/// What it holds, read by its kind. What can't be read is [`Body::Nothing`]: the head still stands.
fn body(given: Given<'_>, kind: Kind, text: Option<&String>) -> Body {
    let of = |name: &str| given.of(name);
    let held = match kind {
        Kind::Document => text.cloned().map(Body::Document),
        Kind::Code => text.cloned().map(Body::Code),
        Kind::Table => table::read(of("table")).ok().map(Box::new).map(Body::Table),
        Kind::Image => {
            let image = of("image");
            image
                .text("src")
                .and_then(|src| web(&src))
                .map(|src| Body::Image {
                    src,
                    alt: image.text("alt").unwrap_or_default(),
                })
        }
        Kind::File => of("file").some("name").map(|name| Body::File {
            name,
            about: of("file").some("about"),
        }),
        Kind::Page => {
            let page = of("page");
            match (page.some("html"), page.text("src")) {
                (Some(html), _) => Some(Body::Page(Page::Markup(html))),
                (None, Some(src)) => web(&src).map(|src| {
                    Body::Page(Page::At {
                        src,
                        runs: page.flag("runs"),
                    })
                }),
                (None, None) => None,
            }
        }
        Kind::Chart => bar_chart::read(of("chart"))
            .ok()
            .map(Box::new)
            .map(Body::Chart),
        Kind::Slides => {
            let slide = |of: &Json| {
                let of = given.reading(of);
                Slide {
                    title: of.text("title").unwrap_or_default(),
                    text: of.text("text").unwrap_or_default(),
                    src: of.text("src").and_then(|src| web(&src)),
                    alt: of.text("alt").unwrap_or_default(),
                }
            };
            let slides: Vec<Slide> = given.props.get("slides").list().iter().map(slide).collect();
            (!slides.is_empty()).then_some(Body::Slides(slides))
        }
        Kind::Diagram => diagram::read(of("diagram"))
            .ok()
            .map(Box::new)
            .map(Body::Diagram),
    };
    held.unwrap_or(Body::Nothing)
}

/// The props, as a host that is not Rust gives them. The `default` slot is what the app draws itself, in
/// place of what the part would.
///
/// # Errors
///
/// The id or the title is missing, there is no such kind, status or action, or an action leads nowhere.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let kind: Kind = given.one_of("kind", Kind::ALL, Kind::slug)?;
    let text = given.text("text");
    let own = given.content("default");
    let body = if own.is_empty() {
        body(given, kind, text.as_ref())
    } else {
        Body::Own(own)
    };
    let action = |of: &Json| -> Result<Option<Action>, Error> {
        let of = given.reading(of);
        let name = of.need("does")?;
        let does = *Does::ALL
            .iter()
            .find(|d| d.slug() == name)
            .ok_or_else(|| Error::new(format!("does can't be \"{name}\"")))?;
        let way = match (of.some("href"), of.some("opens"), of.some("action")) {
            // One that would run a script is left out, and the rest still stand.
            (Some(href), _, _) => match web(&href) {
                Some(href) => Way::To(href),
                None => return Ok(None),
            },
            (None, Some(id), _) => Way::Opens(id),
            (None, None, Some(action)) => Way::Press(action),
            (None, None, None) if does == Does::Copy => Way::Own,
            (None, None, None) if does == Does::Present && kind == Kind::Slides => Way::Own,
            _ => {
                return Err(Error::new(format!(
                    "{name} leads nowhere. Give it an href, the id it opens or an action."
                )));
            }
        };
        Ok(Some(Action {
            does,
            label: of.some("label").unwrap_or_else(|| does.own().0.to_owned()),
            way,
        }))
    };
    let version = |of: &Json| {
        let of = given.reading(of);
        Ok(Version {
            label: of.need("label")?,
            about: of.some("about"),
            href: of.text("href").unwrap_or_default(),
            current: of.flag("current"),
        })
    };
    let list = |name: &str| given.props.get(name).list().iter();
    Ok(RenderProps {
        id: given.need("id")?,
        title: given.need("title")?,
        status: given.one_of("status", Status::ALL, Status::slug)?,
        kind_label: given.word(kind.slug(), kind.own().0),
        about: given.some("about"),
        source: given.flag("source"),
        at: given.text("at").unwrap_or_default(),
        versions: list("versions")
            .map(version)
            .collect::<Result<_, Error>>()?,
        actions: list("actions")
            .filter_map(|of| action(of).transpose())
            .collect::<Result<_, Error>>()?,
        panel: given.flag("panel"),
        close_href: given.text("closeHref").and_then(|to| web(&to)),
        retry_href: given.text("retryHref").unwrap_or_default(),
        level: given.level(2)?,
        words: Words::read(given),
        kind,
        body,
        text,
    })
}

/// What Copy copies, where the page does not show it letter by letter already.
fn copied(props: &RenderProps) -> Option<String> {
    if let Some(text) = &props.text {
        return Some(text.clone());
    }
    // What has rows is pasted into a sheet, with a tab between its columns.
    let cell = |text: &str| text.replace(['\t', '\n', '\r'], " ");
    let sheet = |rows: Vec<Vec<String>>| {
        let lines = rows.iter().filter(|row| !row.is_empty());
        lines
            .map(|row| row.join("\t"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    match &props.body {
        Body::Table(table) => {
            let mut rows = vec![table.columns.iter().map(|c| cell(&c.label)).collect()];
            let all = table.rows.iter().chain([&table.footer]);
            rows.extend(all.map(|row| row.iter().map(|c| cell(c)).collect()));
            Some(sheet(rows))
        }
        Body::Chart(chart) => {
            let mut rows = vec![vec![cell(&chart.label_heading), cell(&chart.value_label)]];
            rows.extend(chart.data.iter().map(|point| {
                let value = point.value.map(|v| v.value()).unwrap_or_default();
                vec![cell(point.long.as_deref().unwrap_or(&point.label)), value]
            }));
            Some(sheet(rows))
        }
        Body::Slides(slides) => {
            let slides = slides.iter().map(|slide| {
                let both = [slide.title.as_str(), slide.text.as_str()];
                let both: Vec<&str> = both.into_iter().filter(|t| !t.is_empty()).collect();
                both.join("\n")
            });
            Some(slides.collect::<Vec<_>>().join("\n\n"))
        }
        _ => None,
    }
}

/// Text, a line at a time, so that each can have its number. The numbers are drawn, and never copied.
fn code(id: &str, text: &str, label: &str) -> Node {
    let lines = text
        .strip_suffix('\n')
        .unwrap_or(text)
        .split('\n')
        .map(|line| part("span", "code-line", vec![Node::text(format!("{line}\n"))]));
    Node::element(
        "pre",
        &[
            ("data-slot", "artifact-code"),
            ("role", "region"),
            ("aria-label", label),
            ("tabindex", "0"),
        ],
        vec![Node::element("code", &[("id", id)], lines.collect())],
    )
}

/// The frame of a page. It has no origin in any case, and no script unless the app says it runs.
fn frame(page: &Page, title: &str) -> Node {
    const SEALED: &str = "<!doctype html><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\"><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'; img-src data:; font-src data:; media-src data:; form-action 'none'; base-uri 'none'\">";
    let markup;
    let (held, sandbox) = match page {
        Page::Markup(html) => {
            markup = format!("{SEALED}{html}");
            (("srcdoc", markup.as_str()), "")
        }
        Page::At { src, runs } => (
            ("src", src.as_str()),
            if *runs {
                "allow-scripts allow-forms"
            } else {
                ""
            },
        ),
    };
    Node::element(
        "iframe",
        &[
            ("data-slot", "artifact-frame"),
            ("title", title),
            ("sandbox", sandbox),
            ("referrerpolicy", "no-referrer"),
            ("loading", "lazy"),
            held,
        ],
        vec![],
    )
}

fn markdown(content: &str, level: u8) -> Node {
    markdown_renderer::node(&markdown_renderer::RenderProps {
        content: content.to_owned(),
        heading_base: level,
        ..markdown_renderer::RenderProps::default()
    })
}

fn slides(props: &RenderProps, slides: &[Slide]) -> Node {
    let all = slides.len().to_string();
    let slides = slides.iter().enumerate().map(|(i, slide)| {
        let count = fill(
            &props.words.slide,
            &[("n", &(i + 1).to_string()), ("all", &all)],
        );
        let mut say = vec![words("p", "slide-count", &count)];
        if !slide.title.is_empty() {
            say.push(words(heading(props.level + 1), "slide-title", &slide.title));
        }
        if !slide.text.is_empty() {
            say.push(markdown(&slide.text, props.level + 2));
        }
        let mut inside = vec![part("div", "slide-words", say)];
        if let Some(src) = &slide.src {
            let image = [
                ("src", src.as_str()),
                ("alt", slide.alt.as_str()),
                ("loading", "lazy"),
            ];
            let image = Node::element("img", &image, vec![]);
            inside.push(part("div", "slide-picture", vec![image]));
        }
        part("li", "slide", inside)
    });
    part("ol", "artifact-slides", slides.collect())
}

/// What it makes, as it is looked at.
fn shown(props: &RenderProps) -> Option<Node> {
    Some(match &props.body {
        Body::Document(text) => markdown(text, props.level + 1),
        Body::Code(text) => code(&format!("{}-text", props.id), text, &props.title),
        Body::Table(table) => table::node(table),
        Body::Image { src, alt } => part(
            "div",
            "artifact-picture",
            vec![
                icon("image"),
                Node::element("img", &[("src", src), ("alt", alt)], vec![]),
            ],
        ),
        Body::File { name, about } => {
            let mut inside = vec![icon("file"), words("p", "artifact-file-name", name)];
            inside.extend(about.iter().map(|a| words("p", "artifact-file-about", a)));
            part("div", "artifact-file", inside)
        }
        Body::Page(page) => frame(page, &props.title),
        Body::Chart(chart) => bar_chart::node(chart),
        Body::Slides(all) => slides(props, all),
        Body::Diagram(diagram) => diagram::node(diagram),
        Body::Own(nodes) => Node::fragment(nodes.clone()),
        Body::Nothing => return None,
    })
}

/// What it makes and, where the app asks for it, the text that made it, one press apart.
fn views(props: &RenderProps, shown: Node) -> Node {
    let source = props
        .text
        .as_deref()
        .filter(|_| props.source && props.kind != Kind::Code && props.status != Status::Making);
    let Some(source) = source else {
        return shown;
    };
    let tab = |id: &str, label: &str, panel: Node| tabs::Tab {
        id: id.to_owned(),
        label: label.to_owned(),
        count: None,
        disabled: false,
        panel: Some(vec![panel]),
    };
    let words = &props.words;
    let text = code(&format!("{}-text", props.id), source, &words.source);
    tabs::node(&tabs::RenderProps {
        tabs: vec![
            tab("preview", &words.preview, shown),
            tab("source", &words.source, text),
        ],
        label: words.views.clone(),
        at: props.at.clone(),
        param: "view".to_owned(),
        id: format!("{}-views", props.id),
        ..tabs::RenderProps::default()
    })
}

fn failed(props: &RenderProps) -> Node {
    section_error_boundary::node(
        &section_error_boundary::RenderProps {
            title: Some(fill(&props.words.failed, &[("title", &props.title)])),
            message: Some(props.words.failed_help.clone()),
            retry_label: props.words.retry.clone(),
            retry_href: props.retry_href.clone(),
            plain: true,
            level: (props.level + 1).min(4),
            ..section_error_boundary::RenderProps::new(props.title.as_str())
        },
        State::Failed,
    )
}

/// One thing that can be done. Until it is finished, nothing that takes it away can be pressed.
fn action(props: &RenderProps, action: &Action, ready: bool) -> Node {
    let (_, glyph) = action.does.own();
    let inside = vec![
        icon(glyph),
        words("span", "artifact-action-label", &action.label),
    ];
    let mut attrs = vec![
        ("data-slot", "artifact-action"),
        ("data-does", action.does.slug()),
    ];
    if let (Way::To(href), true) = (&action.way, ready) {
        attrs.push(("href", href.as_str()));
        if action.does == Does::Download {
            attrs.push(("download", ""));
        }
        return Node::element("a", &attrs, inside);
    }
    attrs.push(("type", "button"));
    let text = format!("{}-text", props.id);
    match &action.way {
        // What only a script can do is not there until the script is.
        Way::Own => {
            if action.does == Does::Copy {
                attrs.push(("data-copies", text.as_str()));
            }
            attrs.push(("hidden", ""));
        }
        Way::Opens(id) => attrs.push(("popovertarget", id.as_str())),
        Way::Press(name) => attrs.push(("data-action", name.as_str())),
        Way::To(_) => {}
    }
    if !ready {
        attrs.push(("disabled", ""));
    }
    Node::element("button", &attrs, inside)
}

/// Its name, its kind and its versions.
fn names(props: &RenderProps) -> Node {
    let title_id = format!("{}-title", props.id);
    let mut about = vec![words("span", "artifact-kind", &props.kind_label)];
    let shown = props.versions.iter().find(|v| v.current);
    if let Some(shown) = shown.filter(|_| props.versions.len() > 1) {
        let items = props.versions.iter().map(|version| dropdown_menu::Item {
            note: version.about.clone(),
            checked: Some(version.current),
            ..dropdown_menu::Item::new(
                version.label.as_str(),
                dropdown_menu::Does::Link(version.href.clone()),
            )
        });
        about.push(dropdown_menu::node(&dropdown_menu::RenderProps {
            trigger: Some(shown.label.clone()),
            icon: Some("history".to_owned()),
            ..dropdown_menu::RenderProps::new(
                format!("{}-versions", props.id),
                props.words.versions.as_str(),
                items.collect(),
            )
        }));
    } else if let Some(shown) = shown {
        about.push(words("span", "artifact-version", &shown.label));
    }
    about.extend(
        props
            .about
            .iter()
            .map(|a| words("span", "artifact-when", a)),
    );
    part(
        "header",
        "artifact-head",
        vec![
            part("span", "artifact-mark", vec![icon(props.kind.own().1)]),
            with(
                words(heading(props.level), "artifact-title", &props.title),
                "id",
                &title_id,
            ),
            part("div", "artifact-about", about),
        ],
    )
}

/// The buttons of the window: wider, and out.
fn window(props: &RenderProps) -> Option<Node> {
    let close = props.words.close.as_str();
    let mut inside = Vec::new();
    if props.panel {
        inside.push(Node::element(
            "button",
            &[
                ("type", "button"),
                ("hidden", ""),
                ("aria-pressed", "false"),
                ("aria-label", props.words.wide.as_str()),
                ("data-slot", "side-panel-wide"),
            ],
            vec![icon("arrows-left-right")],
        ));
        inside.push(Node::element(
            "button",
            &[
                ("type", "button"),
                ("popovertarget", props.id.as_str()),
                ("popovertargetaction", "hide"),
                ("aria-label", close),
                ("data-slot", "side-panel-close"),
            ],
            vec![icon("close")],
        ));
    } else if let Some(href) = &props.close_href {
        inside.push(Node::element(
            "a",
            &[
                ("href", href.as_str()),
                ("aria-label", close),
                ("data-slot", "side-panel-close"),
            ],
            vec![icon("close")],
        ));
    } else {
        return None;
    }
    Some(part("div", "artifact-window", inside))
}

/// The slides one at a time, over the whole screen. The script puts them in, and nothing opens it without.
fn show(props: &RenderProps) -> Node {
    let words = &props.words;
    let button = |does: &str, label: &str, glyph: &str| {
        Node::element(
            "button",
            &[
                ("type", "button"),
                ("data-show", does),
                ("aria-label", label),
            ],
            vec![icon(glyph)],
        )
    };
    Node::element(
        "dialog",
        &[
            ("data-slot", "artifact-show"),
            ("aria-label", props.title.as_str()),
            ("data-said", words.slide.as_str()),
        ],
        vec![
            part("div", "show-stage", vec![]),
            part(
                "div",
                "show-bar",
                vec![
                    button("back", &words.back, "chevron-left"),
                    Node::element(
                        "p",
                        &[("data-slot", "show-count"), ("role", "status")],
                        vec![],
                    ),
                    button("next", &words.next, "chevron-right"),
                    button("end", &words.end, "close"),
                ],
            ),
        ],
    )
}

/// The artifact as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let id = props.id.as_str();
    let title_id = format!("{id}-title");
    let drawn = match props.status {
        Status::Ready | Status::Making => shown(props),
        _ => None,
    };
    // Ready, and yet there is nothing in it that can be drawn.
    let status = match (props.status, &drawn) {
        (Status::Ready, None) => Status::Failed,
        (status, _) => status,
    };
    let own = &props.words;

    let mut inside = Vec::new();
    let shown_now = props.versions.iter().position(|v| v.current);
    if let (Some(at), Some(newest)) = (shown_now.filter(|at| *at > 0), props.versions.first()) {
        let label = &props.versions[at].label;
        let mut old = vec![Node::text(fill(&own.older, &[("version", label)]))];
        if let Some(href) = web(&newest.href) {
            old.push(Node::text(" "));
            let words = vec![Node::text(own.newest.as_str())];
            old.push(Node::element("a", &[("href", href.as_str())], words));
        }
        inside.push(part("p", "artifact-note", old));
    }
    if status == Status::Making {
        inside.push(Node::element(
            "p",
            &[("data-slot", "artifact-note"), ("role", "status")],
            vec![icon("sparkles"), Node::text(own.making.as_str())],
        ));
    }
    inside.push(match (status, drawn) {
        (Status::Loading, _) | (Status::Making, None) => crate::kit::loading(
            "div",
            "artifact-wait",
            if status == Status::Loading {
                &own.loading
            } else {
                ""
            },
            6,
        ),
        (Status::Empty, _) => empty::node(&empty::RenderProps {
            title: own.empty.clone(),
            message: Some(own.empty_help.clone()),
            icon: Some(props.kind.own().1.to_owned()),
            level: (props.level + 1).min(4),
            ..empty::RenderProps::default()
        }),
        (_, Some(drawn)) if status != Status::Failed => views(props, drawn),
        _ => failed(props),
    });

    let mut all = vec![names(props)];
    if !props.actions.is_empty() && status != Status::Failed {
        let ready = status == Status::Ready;
        // What is empty can be written in.
        let empty = status == Status::Empty;
        // Where there is nothing to copy, there is no button that copies.
        let text = copied(props);
        let shown = props.actions.iter();
        let shown = shown.filter(|a| a.does != Does::Copy || a.way != Way::Own || text.is_some());
        let mut buttons: Vec<Node> = shown
            .map(|a| action(props, a, ready || (empty && a.does == Does::Edit)))
            .collect();
        buttons.push(Node::element(
            "span",
            &[
                ("data-slot", "artifact-said"),
                ("role", "status"),
                ("data-copied", own.copied.as_str()),
                ("data-failed", own.not_copied.as_str()),
            ],
            vec![],
        ));
        all.push(Node::element(
            "div",
            &[
                ("data-slot", "artifact-actions"),
                ("role", "group"),
                ("aria-label", own.actions.as_str()),
            ],
            buttons,
        ));
    }
    all.extend(window(props));
    all.push(part("div", "artifact-body", inside));
    let has = |does: Does| {
        props
            .actions
            .iter()
            .any(|a| a.does == does && a.way == Way::Own)
    };
    let written = props.kind == Kind::Code || (props.source && props.text.is_some());
    if status == Status::Ready {
        if let Some(text) = copied(props).filter(|_| has(Does::Copy) && !written) {
            all.push(Node::element(
                "textarea",
                &[
                    ("id", &format!("{id}-text")),
                    ("hidden", ""),
                    ("readonly", ""),
                ],
                vec![Node::text(text)],
            ));
        }
        if has(Does::Present) {
            all.push(show(props));
        }
    }

    let busy = matches!(status, Status::Loading | Status::Making);
    let mut attrs = vec![
        ("data-slot", "mzizi-artifact"),
        ("data-kind", props.kind.slug()),
        ("data-status", status.slug()),
    ];
    if busy {
        attrs.push(("aria-busy", "true"));
    }
    let named = ("aria-labelledby", title_id.as_str());
    // Its own width decides how it is laid out, so what is laid out stands inside it.
    let grid = part("div", "artifact-grid", all);
    if !props.panel {
        attrs.insert(0, ("id", id));
        attrs.push(named);
        return Node::element("article", &attrs, vec![grid]);
    }
    // In a panel the panel is the card, and what is around it has no box of its own.
    attrs.push(("data-panel", ""));
    let panel = Node::element(
        "aside",
        &[
            ("id", id),
            ("popover", "manual"),
            named,
            ("data-slot", "mzizi-side-panel"),
            ("data-holds", "artifact"),
        ],
        vec![grid],
    );
    Node::element("div", &attrs, vec![panel])
}

/// Render an artifact to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/artifact.contract.json`, the one contract its builds share: edit the contract file, never
/// this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-artifact"
  when default shows h2 "Gwanza running order"
  when loading shows span "Loading"
  when empty shows h3 "Nothing here yet"
  when failed shows h3 "Gwanza running order can't be shown"
  when localised shows h3 "Chirongwa"
end"#;
