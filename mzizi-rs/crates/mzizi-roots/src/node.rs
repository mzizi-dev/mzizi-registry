//! The element-tree model and its serialisation: the runtime core of Mzizi Roots.
//!
//! This is the same node shape the Mzizi language's renderer uses (`compiler/src/render.rs`
//! in `mzizi-dev/mzizi`, RFC-0017): an element is a tag, its attributes in source order and
//! its children; text is a run of text. A fragment is a list of nodes with no element around
//! them. A component's Rust build and a component compiled from `.mz` both produce a tree of
//! these, and [`render_to_string`] is the one serialiser.
//!
//! Escaping is total. Every text node and every attribute value passes through [`escape`] when
//! it is serialised, so there is no way to write unescaped output through this module. The
//! escaping rules are the language's: `&`, `<`, `>`, `"` and `'` become decimal references
//! (`&#38;`, `&#60;`, `&#62;`, `&#34;`, `&#39;`), and everything else, including non-ASCII, is
//! written unchanged.
//!
//! Tags are `&'static str`, so a tag can only be one a component wrote in its source. Attribute
//! names are checked when a node is built: a name that is not a plain HTML name panics, because a
//! name is written by the component, never by a reader.
//!
//! [`Node`] is a public enum, so a caller can also build one directly, and the serialiser does not
//! trust it. [`render_to_string`] enforces the same rules as a second line of defence:
//!
//! - an attribute whose name is not a plain HTML name is skipped; a tag that is not one drops its
//!   whole element;
//! - `script` and `style` elements are never written, children included: entity escaping is the
//!   wrong context inside a raw-text element, so they are refused rather than escaped. A style sheet
//!   the host generated goes in [`Node::Style`], and what a page tells a search engine in
//!   [`Node::Data`]. Neither can close its own element, and the second is never run;
//! - subtrees nested deeper than [`MAX_DEPTH`] are dropped, so a deep tree cannot overflow the
//!   stack while it is serialised.
//!
//! URL attributes (`href`, `src` and the rest) are NOT filtered here. Escaping keeps a value inside
//! its attribute, but says nothing about the scheme. A caller that puts a URL into one must pass it
//! through `markdown-renderer`'s `safe_link` first, as the components in this crate do.
//!
//! Nothing here depends on a UI framework or on any renderer. Components produce a [`Node`] and call
//! [`render_to_string`]; a browser or a server does the rest.
//!
//! # Writing a tree
//!
//! [`el`] starts an element and its methods add to it, in the order they are called:
//!
//! ```
//! use mzizi_roots::node::{Node, el, render_to_string};
//!
//! let count: Option<u32> = None;
//! let bell = el("button")
//!     .attr("type", "button")
//!     .flag("disabled", true)
//!     .on("click", "open")
//!     .text("Notifications")
//!     .child(count.map(|n| el("span").text(n)));
//! assert_eq!(
//!     render_to_string(&[Node::from(bell)]),
//!     r#"<button type="button" disabled="" data-on-click="open">Notifications</button>"#
//! );
//! ```
//!
//! # Classes
//!
//! [`El::class`] writes a component's OWN classes, and only with the crate's `tailwind` feature (on
//! by default): without it a component carries its attributes and no class, for a project that styles
//! them from `tokens.css`. [`El::extra_class`] writes the classes its caller passed, always.

use std::fmt::Display;

use mzizi_core::json::Json;

/// One node of an element tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node {
    /// An element: a tag, its attributes in the order they were written, and its children.
    Element {
        /// The markup tag. Static, so it comes only from a component's own source.
        tag: &'static str,
        /// `(name, value)` pairs, in source order. Values are unescaped here; [`render_to_string`]
        /// escapes them.
        attrs: Vec<(String, String)>,
        /// Child nodes, in order.
        children: Vec<Node>,
    },
    /// A run of text. Unescaped here; [`render_to_string`] escapes it.
    Text(String),
    /// Nodes with no element around them, written one after another.
    Fragment(Vec<Node>),
    /// A `<style>` element holding CSS the host generated, such as a theme's custom properties. The
    /// CSS is not escaped, because entities mean nothing in CSS; every `</` in it is written `<\/`,
    /// which means the same inside a CSS string and cannot close the element.
    Style(String),
    /// What a page tells a machine that reads it, as JSON-LD: a `<script type="application/ld+json">`,
    /// which is data and is never run. JSON writes every `<` in a text as `\u003c`, so nothing in it can
    /// close the element, and no other kind of script can be written this way.
    Data(Json),
    /// A place for content the host has and this crate never sees: an Astro slot, a React child. It
    /// holds the place's name. [`render_to_string`] writes `<!--mzizi-slot:name-->`, which no text
    /// or attribute can forge, because both have their `<` escaped; the host puts its content there.
    Slot(String),
}

/// Tags with no closing tag and no children, as the language's renderer writes them.
const VOID_TAGS: &[&str] = &["img", "input", "br", "hr", "link", "meta"];

/// The type of a [`Node::Data`], which keeps a browser from running it.
pub(crate) const DATA_TYPE: &str = "application/ld+json";

/// Elements whose content is raw text, which entity escaping does not protect. They are never
/// written, children included.
const RAW_TEXT_TAGS: &[&str] = &["script", "style"];

/// How deep [`render_to_string`] writes. Every element and fragment is one level; a node nested
/// at this depth or deeper is dropped, with its subtree. Real trees are far shallower.
pub const MAX_DEPTH: usize = 256;

impl Node {
    /// An element with the given tag, attributes and children.
    ///
    /// # Panics
    ///
    /// Panics if an attribute name is not a plain HTML name (ASCII letters, digits and `-`,
    /// starting with a letter). Names are written by components, so a bad one is a bug in the
    /// component, found the first time it renders.
    #[must_use]
    pub fn element(tag: &'static str, attrs: &[(&str, &str)], children: Vec<Node>) -> Self {
        Self::Element {
            tag,
            attrs: attrs
                .iter()
                .map(|(name, value)| {
                    assert!(is_plain_name(name), "invalid attribute name `{name}`");
                    ((*name).to_owned(), (*value).to_owned())
                })
                .collect(),
            children,
        }
    }

    /// An element whose attributes may be missing: one with no value is left out, and one with an
    /// empty value is a flag (`disabled`, `data-columns`).
    ///
    /// # Panics
    ///
    /// As [`Node::element`].
    #[must_use]
    pub fn with(tag: &'static str, attrs: &[(&str, Option<&str>)], children: Vec<Node>) -> Self {
        let given: Vec<(&str, &str)> = attrs
            .iter()
            .filter_map(|(name, value)| value.map(|value| (*name, value)))
            .collect();
        Self::element(tag, &given, children)
    }

    /// A text node.
    #[must_use]
    pub fn text(value: impl Into<String>) -> Self {
        Self::Text(value.into())
    }

    /// A fragment of nodes.
    #[must_use]
    pub fn fragment(nodes: Vec<Node>) -> Self {
        Self::Fragment(nodes)
    }
}

impl Node {
    /// Nothing at all.
    #[must_use]
    pub const fn empty() -> Self {
        Self::Fragment(Vec::new())
    }

    /// One node for each item, side by side.
    pub fn each<I, N>(items: I, mut one: impl FnMut(I::Item) -> N) -> Self
    where
        I: IntoIterator,
        N: Into<Self>,
    {
        Self::Fragment(items.into_iter().map(|item| one(item).into()).collect())
    }
}

impl From<El> for Node {
    fn from(el: El) -> Self {
        Self::Element {
            tag: el.tag,
            attrs: el.attrs,
            children: el.children,
        }
    }
}

impl From<&Node> for Node {
    fn from(node: &Node) -> Self {
        node.clone()
    }
}

impl From<&str> for Node {
    fn from(text: &str) -> Self {
        Self::text(text)
    }
}

impl From<String> for Node {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

impl From<Vec<Node>> for Node {
    fn from(nodes: Vec<Node>) -> Self {
        Self::Fragment(nodes)
    }
}

impl From<&Vec<Node>> for Node {
    fn from(nodes: &Vec<Node>) -> Self {
        Self::Fragment(nodes.clone())
    }
}

/// `None` is nothing at all.
impl From<&Option<Node>> for Node {
    fn from(node: &Option<Node>) -> Self {
        node.clone().unwrap_or_else(Self::empty)
    }
}

/// `None` is nothing at all.
impl<N: Into<Node>> From<Option<N>> for Node {
    fn from(node: Option<N>) -> Self {
        node.map_or_else(Self::empty, Into::into)
    }
}

/// An element being written. Start one with [`el`]; it turns into a [`Node`] where one is taken.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use]
pub struct El {
    tag: &'static str,
    attrs: Vec<(String, String)>,
    children: Vec<Node>,
}

/// Start an element.
pub const fn el(tag: &'static str) -> El {
    El {
        tag,
        attrs: Vec::new(),
        children: Vec::new(),
    }
}

impl El {
    /// Add an attribute.
    ///
    /// # Panics
    ///
    /// Panics if `name` is not a plain HTML name, as [`Node::element`] does.
    pub fn attr(mut self, name: &str, value: impl Display) -> Self {
        assert!(is_plain_name(name), "invalid attribute name `{name}`");
        self.attrs.push((name.to_owned(), value.to_string()));
        self
    }

    /// Add an attribute when there is a value for it.
    pub fn attr_opt(self, name: &str, value: Option<impl Display>) -> Self {
        match value {
            Some(value) => self.attr(name, value),
            None => self,
        }
    }

    /// Add an attribute that is there or not, such as `disabled`.
    pub fn flag(self, name: &str, on: bool) -> Self {
        if on { self.attr(name, "") } else { self }
    }

    /// Add the attributes a caller passed. A name that is not a plain HTML name is left out when the
    /// tree is written.
    pub fn attrs(mut self, attributes: &[(String, String)]) -> Self {
        self.attrs.extend_from_slice(attributes);
        self
    }

    /// The component's own classes. Written with the `tailwind` feature only: see the module docs.
    pub fn class(self, own: impl Display) -> Self {
        if cfg!(feature = "tailwind") {
            self.attr("class", own)
        } else {
            self
        }
    }

    /// The classes a caller passed, after the component's own.
    pub fn extra_class(mut self, extra: &str) -> Self {
        if extra.is_empty() {
            return self;
        }
        match self.attrs.iter_mut().find(|(name, _)| name == "class") {
            Some((_, class)) if !class.is_empty() => {
                class.push(' ');
                class.push_str(extra);
                self
            }
            Some((_, class)) => {
                extra.clone_into(class);
                self
            }
            None => self.attr("class", extra),
        }
    }

    /// Name what an event on this element means, for [`crate::event`]: `on("click", "dismiss")`.
    pub fn on(self, event: &str, action: &str) -> Self {
        self.attr(&format!("data-on-{event}"), action)
    }

    /// What the action is about, such as the id of the row a button stands in.
    pub fn arg(self, arg: impl Display) -> Self {
        self.attr(crate::event::ARG, arg)
    }

    /// Add a child. `None` adds nothing.
    pub fn child(mut self, child: impl Into<Node>) -> Self {
        match child.into() {
            Node::Fragment(nodes) => self.children.extend(nodes),
            node => self.children.push(node),
        }
        self
    }

    /// Add text.
    pub fn text(mut self, text: impl Display) -> Self {
        self.children.push(Node::Text(text.to_string()));
        self
    }
}

/// CSS that cannot close the `<style>` it stands in: see [`Node::Style`].
pub(crate) fn safe_css(css: &str) -> String {
    css.replace("</", "<\\/")
}

/// Whether `name` is a plain HTML name, for an attribute or a tag: an ASCII letter, then ASCII
/// letters, digits and `-`. Nothing else (no space, quote, `=`, `>` or `/`) can end a tag or an
/// attribute early.
pub(crate) fn is_plain_name(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// Whether `name` can name a slot: ASCII letters, digits, `-` and `_`, in any order. None of them can
/// end the comment that marks the place.
#[must_use]
pub fn is_slot_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Whether an element with this tag is written at all: see the module docs.
pub(crate) fn is_written(tag: &str) -> bool {
    is_plain_name(tag)
        && !RAW_TEXT_TAGS
            .iter()
            .any(|raw| tag.eq_ignore_ascii_case(raw))
}

/// Whether an element with this tag has no children and no closing tag.
pub(crate) fn is_void(tag: &str) -> bool {
    VOID_TAGS.contains(&tag)
}

/// Whether a node is ever written: an element this crate would leave out is not.
pub(crate) fn is_drawn(node: &Node) -> bool {
    match node {
        Node::Element { tag, .. } => is_written(tag),
        _ => true,
    }
}

/// Escape `value` for text and for double-quoted attribute values.
///
/// `&`, `<`, `>`, `"` and `'` become decimal references; everything else is written unchanged.
/// The same five, in the same form, as the language's renderer.
#[must_use]
pub fn escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '&' => out.push_str("&#38;"),
            '<' => out.push_str("&#60;"),
            '>' => out.push_str("&#62;"),
            '"' => out.push_str("&#34;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// Serialise a list of nodes to markup.
///
/// Attributes are written in order, double-quoted, with their values escaped. Every text node is
/// escaped. Void tags (`img`, `input`, `br`, `hr`, `link`, `meta`) have no closing tag.
///
/// The serialiser refuses what [`Node::element`] would not have built, because [`Node`] can be
/// constructed directly: an attribute name or tag that is not a plain name is skipped (a bad tag
/// drops its element), `script` and `style` elements are dropped with their children, and nodes
/// nested deeper than [`MAX_DEPTH`] are dropped with their subtrees.
///
/// Recursion is used for the tree, so building, cloning and dropping a [`Node`] recurse too. That
/// is fine for trees a component builds; a caller that builds one thousands of levels deep must
/// not clone or drop it on a small stack.
#[must_use]
pub fn render_to_string(nodes: &[Node]) -> String {
    let mut out = String::new();
    for node in nodes {
        write_node(&mut out, node, 0);
    }
    out
}

fn write_node(out: &mut String, node: &Node, depth: usize) {
    if depth >= MAX_DEPTH {
        return;
    }
    match node {
        Node::Text(text) => out.push_str(&escape(text)),
        Node::Slot(name) => {
            if is_slot_name(name) {
                out.push_str("<!--mzizi-slot:");
                out.push_str(name);
                out.push_str("-->");
            }
        }
        Node::Fragment(nodes) => {
            for child in nodes {
                write_node(out, child, depth + 1);
            }
        }
        Node::Style(css) => {
            out.push_str("<style>");
            out.push_str(&safe_css(css));
            out.push_str("</style>");
        }
        Node::Data(json) => {
            out.push_str("<script type=\"");
            out.push_str(DATA_TYPE);
            out.push_str("\">");
            out.push_str(&json.to_string());
            out.push_str("</script>");
        }
        Node::Element {
            tag,
            attrs,
            children,
        } => {
            if !is_written(tag) {
                return;
            }
            out.push('<');
            out.push_str(tag);
            for (name, value) in attrs {
                if !is_plain_name(name) {
                    continue;
                }
                out.push(' ');
                out.push_str(name);
                out.push_str("=\"");
                out.push_str(&escape(value));
                out.push('"');
            }
            out.push('>');
            if is_void(tag) {
                return;
            }
            for child in children {
                write_node(out, child, depth + 1);
            }
            out.push_str("</");
            out.push_str(tag);
            out.push('>');
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_the_five_characters_as_decimal_references() {
        assert_eq!(escape(r#"&<>"'"#), "&#38;&#60;&#62;&#34;&#39;");
    }

    #[test]
    fn a_slot_is_a_place_no_text_can_forge() {
        let forged = "<!--mzizi-slot:default-->";
        let node = Node::element(
            "p",
            &[("title", forged)],
            vec![Node::text(forged), Node::Slot("default".to_owned())],
        );
        assert_eq!(
            render_to_string(&[node]).matches(forged).count(),
            1,
            "only the slot itself"
        );
    }

    #[test]
    fn data_for_a_search_engine_can_t_close_its_element() {
        let name = "</script><script>alert(1)</script>";
        let data = Node::Data(Json::object(vec![("name", name.into())]));
        assert_eq!(
            render_to_string(&[data]),
            r#"<script type="application/ld+json">{"name":"\u003c/script>\u003cscript>alert(1)\u003c/script>"}</script>"#
        );
    }

    #[test]
    fn leaves_non_ascii_and_ordinary_text_alone() {
        assert_eq!(escape("Ubuntu — ngwenya ✓"), "Ubuntu — ngwenya ✓");
    }

    #[test]
    fn escapes_every_text_node_and_attribute_value() {
        let node = Node::element(
            "p",
            &[("title", "a \"quote\" & <tag>")],
            vec![Node::text("<script>alert(1)</script>")],
        );
        assert_eq!(
            render_to_string(&[node]),
            "<p title=\"a &#34;quote&#34; &#38; &#60;tag&#62;\">&#60;script&#62;alert(1)&#60;/script&#62;</p>"
        );
    }

    #[test]
    fn writes_attributes_in_source_order() {
        let node = Node::element(
            "div",
            &[("data-slot", "x"), ("role", "alert"), ("id", "a")],
            vec![],
        );
        assert_eq!(
            render_to_string(&[node]),
            "<div data-slot=\"x\" role=\"alert\" id=\"a\"></div>"
        );
    }

    #[test]
    fn void_tags_have_no_closing_tag() {
        let node = Node::element("hr", &[("role", "separator")], vec![]);
        assert_eq!(render_to_string(&[node]), "<hr role=\"separator\">");
    }

    #[test]
    fn a_fragment_writes_its_children_with_no_wrapper() {
        let nodes = vec![Node::fragment(vec![Node::text("a"), Node::text("b")])];
        assert_eq!(render_to_string(&nodes), "ab");
    }

    #[test]
    #[should_panic(expected = "invalid attribute name")]
    fn an_attribute_name_that_is_not_a_plain_name_panics() {
        let _ = Node::element("div", &[("on click", "x")], vec![]);
    }

    fn element(tag: &'static str, attrs: &[(&str, &str)], children: Vec<Node>) -> Node {
        Node::Element {
            tag,
            attrs: attrs
                .iter()
                .map(|(n, v)| ((*n).to_owned(), (*v).to_owned()))
                .collect(),
            children,
        }
    }

    #[test]
    fn a_built_node_with_a_hostile_attribute_name_writes_no_breakout() {
        // `Node` is public, so the name is not checked by `Node::element`. The serialiser must skip it.
        let node = element(
            "div",
            &[
                ("x onmouseover=alert(1) y", "v"),
                ("on\"click", "v"),
                ("on>click", "v"),
                ("1x", "v"),
                ("", "v"),
                ("role", "alert"),
            ],
            vec![Node::text("ok")],
        );
        let html = render_to_string(&[node]);
        assert_eq!(html, "<div role=\"alert\">ok</div>");
        assert!(!html.contains("onmouseover"));
        assert!(!html.contains("onclick"));
    }

    #[test]
    fn a_built_node_with_a_hostile_tag_writes_nothing_for_that_element() {
        let node = Node::fragment(vec![
            element(
                "img src=x onerror=alert(1) y",
                &[],
                vec![Node::text("inside")],
            ),
            Node::text("after"),
        ]);
        assert_eq!(render_to_string(&[node]), "after");
    }

    #[test]
    fn script_and_style_elements_are_never_written_with_their_children() {
        let script = Node::element("script", &[], vec![Node::text("alert(1)")]);
        let style = Node::element("style", &[("media", "all")], vec![Node::text("a{}")]);
        let upper = element("SCRIPT", &[], vec![Node::text("alert(2)")]);
        let nested = Node::element("div", &[("role", "group")], vec![script, style, upper]);
        assert_eq!(render_to_string(&[nested]), "<div role=\"group\"></div>");
    }

    #[test]
    fn a_style_sheet_is_written_as_it_is_and_cannot_close_its_element() {
        let css = ":root{--a:\"b\"} .x>p{} </style><script>alert(1)</script>";
        assert_eq!(
            render_to_string(&[Node::Style(css.to_owned())]),
            "<style>:root{--a:\"b\"} .x>p{} <\\/style><script>alert(1)<\\/script></style>"
        );
    }

    #[test]
    fn a_callers_classes_follow_the_components_own() {
        let html = |node: El| render_to_string(&[node.into()]);
        assert_eq!(html(el("p").extra_class("")), "<p></p>");
        assert_eq!(html(el("p").extra_class("b")), "<p class=\"b\"></p>");
        let own = html(el("p").class("a").extra_class("b"));
        if cfg!(feature = "tailwind") {
            assert_eq!(own, "<p class=\"a b\"></p>");
        } else {
            assert_eq!(own, "<p class=\"b\"></p>");
        }
    }

    #[test]
    fn a_callers_attribute_with_a_hostile_name_is_left_out() {
        let passed = [
            ("x onclick=alert(1) y".to_owned(), "v".to_owned()),
            ("aria-label".to_owned(), "a\"b".to_owned()),
        ];
        assert_eq!(
            render_to_string(&[el("p").attrs(&passed).into()]),
            "<p aria-label=\"a&#34;b\"></p>"
        );
    }

    #[test]
    fn a_node_nested_past_the_depth_limit_is_dropped_with_its_subtree() {
        // `chain(n)` is n divs around a text leaf, built without recursion.
        let chain = |n: usize| {
            let mut node = Node::text("leaf");
            for _ in 0..n {
                node = Node::element("div", &[], vec![node]);
            }
            node
        };

        let at_limit = render_to_string(&[chain(MAX_DEPTH - 1)]);
        assert!(
            at_limit.contains("leaf"),
            "a leaf one level inside the limit is written"
        );

        let past = render_to_string(&[chain(MAX_DEPTH + 44)]);
        assert_eq!(past.matches("<div>").count(), MAX_DEPTH);
        assert_eq!(past.matches("</div>").count(), MAX_DEPTH);
        assert!(!past.contains("leaf"));
    }
}
