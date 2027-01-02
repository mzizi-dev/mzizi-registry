//! Hold any renderer's HTML to a component's contract.
//!
//! Each component module exports its contract as `CONTRACT`: the slots, roles, variants and texts
//! its markup must carry, whatever language draws it. This module reads HTML and answers each
//! clause, so a port in another template language can prove it is the same component:
//!
//! ```
//! use mzizi_roots::components::empty_state::CONTRACT;
//! use mzizi_roots::contract::{Case, Rendered};
//!
//! // The page your own templates write, in each state the contract names.
//! let html = r#"<div data-slot="mzizi-empty-state">Nothing here</div>"#;
//! let case = Case {
//!     states: vec![("default", Rendered::from_html(html))],
//!     ..Case::new("mzizi-empty-state", CONTRACT)
//! };
//! for failure in case.failures() {
//!     println!("{failure}"); // it has no heading yet
//! }
//! ```
//!
//! [`Case::check`] is the same as an assertion, for a test. A clause that cannot be answered, such
//! as one about a state that is not given, is a failure and never a pass (RFC-0006 FM-12). The
//! clauses about classes (`class has "…"`) hold for a build with Mzizi's Tailwind classes only.
//!
//! The rest of the module (heights, hit regions and spacing) is what the registry's own suites
//! use to judge the density of a component drawn with those classes.

// ─── A small HTML reader for server-rendered markup ─────────────────────────────────────────

/// A node of rendered markup.
#[derive(Debug, Clone)]
pub enum Node {
    /// An element, its attributes unescaped.
    Element {
        /// The tag's name, as written.
        tag: String,
        /// Name and value; an attribute with no value holds an empty one.
        attrs: Vec<(String, String)>,
        /// What is inside it.
        children: Vec<Node>,
    },
    /// Text, unescaped.
    Text(String),
}

impl Node {
    /// An attribute's value.
    pub fn attr(&self, name: &str) -> Option<&str> {
        match self {
            Node::Element { attrs, .. } => attrs
                .iter()
                .find(|(k, _)| k == name)
                .map(|(_, v)| v.as_str()),
            Node::Text(_) => None,
        }
    }

    /// Every text under it, joined.
    pub fn text(&self) -> String {
        match self {
            Node::Text(t) => t.clone(),
            Node::Element { children, .. } => children.iter().map(Node::text).collect(),
        }
    }

    /// Every element in this subtree, depth first, this one included.
    pub fn elements(&self) -> Vec<&Node> {
        let mut out = Vec::new();
        if let Node::Element { children, .. } = self {
            out.push(self);
            for child in children {
                out.extend(child.elements());
            }
        }
        out
    }

    /// Whether this element carries `text`: in its content, or as its accessible name — an
    /// icon-only button reading "✕" carries "Dismiss" through `aria-label`.
    pub fn carries(&self, text: &str) -> bool {
        self.text().contains(text) || self.attr("aria-label").is_some_and(|l| l.contains(text))
    }

    /// The element's name; empty for text.
    pub fn tag(&self) -> &str {
        match self {
            Node::Element { tag, .. } => tag,
            Node::Text(_) => "",
        }
    }
}

/// Elements that hold nothing and have no end tag.
pub const VOID: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

/// Decode the character references a renderer writes: the five named ones and numeric ones
/// (`&#60;`, `&#x3C;`), which it uses for `<`, `>` and `&` in text and attributes. One pass,
/// left to right, so `&#38;lt;` decodes to `&lt;` and not to `<`.
pub fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let decoded = rest.find(';').and_then(|end| {
            let name = &rest[1..end];
            let c = match name {
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "amp" => Some('&'),
                "apos" => Some('\''),
                _ => name
                    .strip_prefix("#x")
                    .or_else(|| name.strip_prefix("#X"))
                    .map(|h| u32::from_str_radix(h, 16))
                    .or_else(|| name.strip_prefix('#').map(str::parse::<u32>))
                    .and_then(Result::ok)
                    .and_then(char::from_u32),
            }?;
            Some((c, end + 1))
        });
        match decoded {
            Some((c, len)) => {
                out.push(c);
                rest = &rest[len..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Parse a component's markup: tags, attributes quoted either way, unquoted or bare, text,
/// comments and a doctype. The markup has to be well formed: every element that is not in
/// [`VOID`] or written `<x/>` closes, in order.
///
/// # Panics
///
/// When it is not well formed.
pub fn parse(html: &str) -> Vec<Node> {
    let mut rest = html;
    let nodes = parse_nodes(&mut rest, None);
    assert!(rest.is_empty(), "nothing opened what closes at `{rest}`");
    nodes
}

/// The part of `rest` before `end`, leaving `rest` after it.
fn take_until<'a>(rest: &mut &'a str, end: &str) -> &'a str {
    let Some((before, after)) = rest.split_once(end) else {
        panic!("no `{end}` after `{rest}`");
    };
    *rest = after;
    before
}

/// The nodes up to the end tag of `parent`, which is read too, or up to the end of the markup.
fn parse_nodes(rest: &mut &str, parent: Option<&str>) -> Vec<Node> {
    let mut out = Vec::new();
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix("<!--") {
            *rest = after;
            take_until(rest, "-->");
        } else if rest.starts_with("<!") {
            take_until(rest, ">");
        } else if let Some(after) = rest.strip_prefix("</") {
            let mut after = after;
            let tag = take_until(&mut after, ">").trim_end();
            assert_eq!(Some(tag), parent, "mismatched end tag at `{rest}`");
            *rest = after;
            return out;
        } else if let Some(after) = rest.strip_prefix('<') {
            *rest = after;
            out.push(parse_element(rest));
        } else {
            let end = rest.find('<').unwrap_or(rest.len());
            out.push(Node::Text(unescape(&rest[..end])));
            *rest = &rest[end..];
        }
    }
    if let Some(parent) = parent {
        panic!("<{parent}> does not close");
    }
    out
}

/// The element whose tag name `rest` starts with.
fn parse_element(rest: &mut &str) -> Node {
    fn word<'a>(rest: &mut &'a str, stop: impl Fn(char) -> bool) -> &'a str {
        let (word, after) = rest.split_at(rest.find(stop).unwrap_or(rest.len()));
        *rest = after;
        word
    }
    let tag = word(rest, |c| c.is_whitespace() || c == '>' || c == '/').to_owned();
    let mut attrs = Vec::new();
    let closed = loop {
        *rest = rest.trim_start();
        if let Some(after) = rest.strip_prefix("/>") {
            *rest = after;
            break true;
        }
        if let Some(after) = rest.strip_prefix('>') {
            *rest = after;
            break VOID.contains(&tag.as_str());
        }
        let name = word(rest, |c| c.is_whitespace() || matches!(c, '=' | '>' | '/'));
        assert!(!name.is_empty(), "<{tag}> does not end at `{rest}`");
        let value = match rest.strip_prefix('=') {
            None => "",
            Some(after) => {
                *rest = after;
                match rest.chars().next() {
                    Some(quote @ ('"' | '\'')) => {
                        *rest = &rest[1..];
                        take_until(rest, quote.encode_utf8(&mut [0; 4]))
                    }
                    _ => word(rest, |c| c.is_whitespace() || c == '>'),
                }
            }
        };
        attrs.push((name.to_owned(), unescape(value)));
    };
    let children = if closed {
        Vec::new()
    } else if matches!(tag.as_str(), "style" | "script") {
        vec![Node::Text(
            take_until(rest, &format!("</{tag}>")).to_owned(),
        )]
    } else {
        parse_nodes(rest, Some(&tag))
    };
    Node::Element {
        tag,
        attrs,
        children,
    }
}

/// A rendered component: every top-level node it wrote, so a rule that must see
/// the whole output (the CSP rule) does not stop at the first element. It derefs to
/// [`Rendered::root`], the first element, which is what every clause reads.
#[derive(Debug, Clone)]
pub struct Rendered {
    /// The top-level nodes, in order.
    pub roots: Vec<Node>,
}

impl Rendered {
    /// Parse server-rendered markup. Panics when it holds no element.
    pub fn from_html(html: &str) -> Self {
        let rendered = Rendered { roots: parse(html) };
        assert!(
            rendered
                .roots
                .iter()
                .any(|n| matches!(n, Node::Element { .. })),
            "rendered no element: {html}"
        );
        rendered
    }

    /// The component's root: the first top-level element that says which component it is, or the
    /// first of all where none does. What goes into a page's `<head>` has several.
    pub fn root(&self) -> &Node {
        let element = |n: &&Node| matches!(n, Node::Element { .. });
        self.roots
            .iter()
            .find(|n| element(n) && n.attr("data-slot").is_some())
            .or_else(|| self.roots.iter().find(element))
            .expect("a rendered component has an element")
    }

    /// Every element in the whole output, depth first.
    pub fn elements(&self) -> Vec<&Node> {
        self.roots.iter().flat_map(Node::elements).collect()
    }
}

impl std::ops::Deref for Rendered {
    type Target = Node;
    fn deref(&self) -> &Node {
        self.root()
    }
}

/// The CSP rule (#444): every element in the whole rendered output, every top-level node and
/// everything under it, that carries an inline `style` attribute, as `<tag> style="…"`. A
/// build held to a contract must have none, so an app's Content-Security-Policy keeps
/// `style-src 'self'` with no `'unsafe-inline'`; custom properties and sizes go through
/// classes, data attributes or SVG geometry. The same rule as `inlineStyles` in `contracts/runner.ts`, which holds the Astro and
/// React builds. [`Case::check`] applies it to every state.
pub fn inline_styles(rendered: &Rendered) -> Vec<String> {
    rendered
        .elements()
        .into_iter()
        .filter_map(|e| {
            e.attr("style")
                .map(|s| format!("<{}> style=\"{s}\"", e.tag()))
        })
        .collect()
}

/// The property names a `style` attribute declares, lower-cased, in order: `color: red;
/// --tint: x` gives `color` and `--tint`. A `;` inside parentheses or quotes does not end a
/// declaration.
pub fn style_properties(style: &str) -> Vec<String> {
    let mut decls = Vec::new();
    let (mut depth, mut quote, mut start) = (0i32, None, 0);
    for (i, c) in style.char_indices() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '(') => depth += 1,
            (None, ')') => depth -= 1,
            (None, ';') if depth == 0 => {
                decls.push(&style[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    decls.push(&style[start..]);
    decls
        .into_iter()
        .filter_map(|d| {
            d.split_once(':')
                .map(|(p, _)| p.trim().to_ascii_lowercase())
        })
        .filter(|p| !p.is_empty())
        .collect()
}

/// Whether an allowed-style entry admits a property: the property itself, or `--*` for any
/// custom property.
fn allows(allowed: &str, property: &str) -> bool {
    allowed == property || (allowed == "--*" && property.starts_with("--"))
}

/// The size roles' heights in px, `(utility suffix, coarse pointer, desktop density)`:
/// `h-control` is `--spacing-control`. A copy of `lib/tokens/roles.source.ts`;
/// `__tests__/density.test.ts` holds it equal to the TypeScript runner's table and the roles.
pub const ROLE_HEIGHTS: &[(&str, u32, u32)] = &[
    ("touch", 45, 36),
    ("touch-min", 45, 24),
    ("control", 42, 36),
    ("control-sm", 42, 33),
    ("control-lg", 49, 42),
    ("control-xl", 56, 49),
    ("control-icon", 42, 36),
    ("control-dense", 33, 28),
    ("field", 45, 36),
    ("field-sm", 45, 33),
];

/// THE BUNDU FLOOR (owner ruling 2026-11-02), a copy of `BUNDU_FLOOR` in `lib/tokens/roles.source.ts`:
/// the hit region every interactive control keeps on touch (a coarse pointer), in px; a desktop keeps `HIT_AREA_FINE_PX`.
/// `__tests__/density.test.ts` holds it equal to the source.
pub const HIT_AREA_PX: u32 = 45;
/// The hit region on a desktop (a fine pointer with hover), owner ruling 2026-11-19 (was 28 under 2026-11-12, #660).
pub const HIT_AREA_FINE_PX: u32 = 24;
/// The smallest a control is DRAWN at desktop density, in px (the Bundu floor again).
pub const VISIBLE_FINE_MIN_PX: u32 = 28;

fn class_of(node: &Node) -> &str {
    node.attr("class").unwrap_or("")
}

/// An element that draws its own `after:` pseudo-element: the hit-area rule steps aside.
fn has_own_after(node: &Node) -> bool {
    class_of(node).contains("after:")
}

/// An element that clips its overflow also clips a pseudo-element extending past its box.
fn clips(node: &Node) -> bool {
    class_of(node).split_whitespace().any(|c| {
        let c = c.rsplit(':').next().unwrap_or(c);
        matches!(
            c,
            "overflow-hidden"
                | "overflow-clip"
                | "overflow-x-hidden"
                | "overflow-y-hidden"
                | "overflow-x-clip"
                | "overflow-y-clip"
        )
    })
}

/// A composite row whose token-layer `min-height` is overridden by its own `min-h-*` utility.
fn own_min_height(node: &Node) -> bool {
    class_of(node)
        .split_whitespace()
        .any(|c| c.rsplit(':').next().unwrap_or(c).starts_with("min-h-"))
}

/// Whether the token layer's `hit-area` rule covers a node with a pseudo-element: a button, a `summary`, a
/// button-like role, or a `.hit-area` element, with no `after:` utility of its own and not a calendar day
/// (`[data-day]`). A copy of `carriesHitArea` in `contracts/runner.ts`.
pub fn carries_hit_area(node: &Node) -> bool {
    if has_own_after(node) || node.attr("data-day").is_some() {
        return false;
    }
    let tag = node.tag();
    if tag == "button" || tag == "summary" {
        return true;
    }
    if ["button", "tab", "switch"].contains(&node.attr("role").unwrap_or("")) {
        return true;
    }
    // A link drawn as a button (owner 2026-12-22: touch controls draw at 42px, under the floor).
    if node.attr("data-slot") == Some("button") {
        return true;
    }
    class_of(node).split_whitespace().any(|c| c == "hit-area")
}

/// A composite row: the token layer gives it `min-height` at the hit area instead of a pseudo-element.
pub fn is_composite_row(node: &Node) -> bool {
    ["menuitem", "menuitemcheckbox", "menuitemradio", "option"]
        .contains(&node.attr("role").unwrap_or(""))
}

/// Whether a node is an interactive control the Bundu hit-area floor applies to.
pub fn is_interactive(node: &Node) -> bool {
    if carries_hit_area(node) || is_composite_row(node) {
        return true;
    }
    let tag = node.tag();
    if tag == "button" || tag == "summary" {
        return true;
    }
    if ["button", "tab", "switch"].contains(&node.attr("role").unwrap_or("")) {
        return true;
    }
    match tag {
        "a" => node.attr("href").is_some(),
        "input" => node.attr("type") != Some("hidden"),
        "select" | "textarea" => true,
        _ => false,
    }
}

/// The hit region, in px, of an interactive node drawn `drawn` px tall: raised to `floor` (`HIT_AREA_PX` on touch,
/// `HIT_AREA_FINE_PX` on a desktop) only where the token layer's rule provably does it (see `hitRegion` in
/// `contracts/runner.ts`); otherwise its drawn box.
pub fn hit_region(node: &Node, drawn: u32, floor: u32) -> u32 {
    if is_composite_row(node) {
        return if own_min_height(node) {
            drawn
        } else {
            drawn.max(floor)
        };
    }
    if carries_hit_area(node) && !clips(node) {
        return drawn.max(floor);
    }
    drawn
}

/// What a density row's control violates of the Bundu floor, as sentences; empty for a row the evaluator cannot
/// read (`fine` is `None`), exactly as `hitViolations` in `contracts/runner.ts`.
pub fn hit_violations(node: &Node, fine: Option<u32>, coarse: Option<u32>) -> Vec<String> {
    let Some(fine) = fine else {
        return Vec::new();
    };
    if !is_interactive(node) {
        return Vec::new();
    }
    let at = coarse.unwrap_or(fine);
    let mut under = Vec::new();
    if hit_region(node, fine, HIT_AREA_FINE_PX) < HIT_AREA_FINE_PX {
        under.push(format!(
            "hit region is {}px on a fine pointer, below the {HIT_AREA_FINE_PX}px Bundu floor",
            hit_region(node, fine, HIT_AREA_FINE_PX)
        ));
    }
    if hit_region(node, at, HIT_AREA_PX) < HIT_AREA_PX {
        under.push(format!(
            "hit region is {}px on a coarse pointer, below the {HIT_AREA_PX}px Bundu floor",
            hit_region(node, at, HIT_AREA_PX)
        ));
    }
    if fine < VISIBLE_FINE_MIN_PX {
        under.push(format!(
            "drawn at {fine}px on a fine pointer, below the {VISIBLE_FINE_MIN_PX}px smallest a control is drawn"
        ));
    }
    under
}

/// Density rows excused from the Bundu floor, `<contract name>:<row part>`. EMPTY since the 2026-11-20 floor sweep.
/// A copy of `HIT_AREA_GAPS` in `contracts/runner.ts`; `__tests__/density.test.ts` holds them equal.
pub const HIT_AREA_GAPS: &[&str] = &[];

/// THE SPACING FLOOR (owner, 2026-11-04, #617), a copy of `BUNDU_FLOOR.spacing` in
/// `lib/tokens/roles.source.ts`; `__tests__/spacing-floor.test.ts` holds it equal to the source.
/// The inset floor for a component with no known layer, in px (today's 14; owner 2026-11-19: never weaker).
pub const INSET_FLOOR_PX: f32 = 14.0;
/// The gap floor for a component with no known layer, in px (today's 7): `--gap-floor`.
pub const GAP_FLOOR_PX: f32 = 7.0;
/// The least body line height.
pub const LEADING_FLOOR: f32 = 1.5;

/// The named spacing steps (`--space-*`, px) a class can name: `p-md`, `gap-sm`. A copy of `SPACE_NAMES`
/// in `contracts/runner.ts`.
const SPACE_NAMES: &[(&str, f32)] = &[
    ("xxs", 2.0),
    ("xs", 4.0),
    ("xs-plus", 6.0),
    ("sm", 8.0),
    ("sm-plus", 10.0),
    ("md", 12.0),
    ("base", 16.0),
    ("base-plus", 20.0),
    ("lg", 24.0),
    ("xl", 32.0),
    ("xl-plus", 40.0),
    ("2xl", 48.0),
    ("2xl-plus", 56.0),
    ("3xl", 64.0),
    ("4xl", 80.0),
    ("5xl", 96.0),
    ("6xl", 128.0),
];

/// `\d*\.?\d+`: the arbitrary leading forms `spacingViolations` reads (`1.2`, `.5`, `15`; not `1.`).
fn is_leading_number(n: &str) -> bool {
    match n.split_once('.') {
        Some((int, frac)) => {
            int.bytes().all(|b| b.is_ascii_digit())
                && !frac.is_empty()
                && frac.bytes().all(|b| b.is_ascii_digit())
        }
        None => !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()),
    }
}

fn is_decimal(v: &str) -> bool {
    let mut parts = v.splitn(2, '.');
    let int = parts.next().unwrap_or("");
    let frac = parts.next();
    !int.is_empty()
        && int.bytes().all(|b| b.is_ascii_digit())
        && frac.is_none_or(|f| !f.is_empty() && f.bytes().all(|b| b.is_ascii_digit()))
}

/// A spacing utility's value in px, or `None` where the evaluator cannot read it (a var, a calc, a role).
pub fn space_of(v: &str) -> Option<f32> {
    if v == "px" {
        return Some(1.0);
    }
    if is_decimal(v) {
        return v.parse::<f32>().ok().map(|n| n * 4.0);
    }
    if let Some(inner) = v.strip_prefix('[') {
        if let Some(n) = inner.strip_suffix("px]").filter(|n| is_decimal(n)) {
            return n.parse().ok();
        }
        if let Some(n) = inner.strip_suffix("rem]").filter(|n| is_decimal(n)) {
            return n.parse::<f32>().ok().map(|n| n * 16.0);
        }
        return None;
    }
    SPACE_NAMES.iter().find(|(n, _)| *n == v).map(|(_, px)| *px)
}

/// A class token without its variants (`sm:`, `group-data-[size=sm]/card:`) and a leading `!`.
fn utility_of(token: &str) -> &str {
    let mut depth = 0i32;
    let mut cut = None;
    for (i, c) in token.char_indices() {
        match c {
            '[' | '(' => depth += 1,
            ']' | ')' => depth -= 1,
            ':' if depth == 0 => cut = Some(i + 1),
            _ => {}
        }
    }
    let u = &token[cut.unwrap_or(0)..];
    let u = u.strip_prefix('!').unwrap_or(u);
    u.strip_suffix('!').unwrap_or(u)
}

const SPACING_KINDS: &[&str] = &[
    "gap-x", "gap-y", "gap", "space-x", "space-y", "px", "py", "pt", "pb", "pl", "pr", "ps", "pe",
    "p", "mx", "my", "mt", "mb", "ml", "mr", "ms", "me", "m",
];

/// `(negative, kind, value)` for a spacing utility such as `-mt-2`, `gap-x-3`, `px-3.5`.
fn spacing_utility(u: &str) -> Option<(bool, &'static str, &str)> {
    let (neg, rest) = match u.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, u),
    };
    SPACING_KINDS.iter().find_map(|k| {
        let v = rest.strip_prefix(k)?.strip_prefix('-')?;
        (!v.is_empty()).then_some((neg, *k, v))
    })
}

fn is_gap_kind(k: &str) -> bool {
    matches!(k, "gap" | "gap-x" | "gap-y" | "space-x" | "space-y")
}

/// Whether an element's classes draw an edge of their own: a fill, a border, a ring, a shadow or an outline.
fn draws_edge(classes: &[&str]) -> bool {
    classes.iter().any(|t| {
        let u = utility_of(t);
        if let Some(r) = u.strip_prefix("bg-") {
            return !(r == "transparent"
                || r == "none"
                || ["clip", "origin", "position", "repeat", "size", "blend"]
                    .iter()
                    .any(|p| r.starts_with(p)));
        }
        if u == "border" {
            return true;
        }
        if let Some(r) = u.strip_prefix("border-") {
            return !(["0", "t-0", "b-0", "l-0", "r-0", "x-0", "y-0"].contains(&r)
                || ["collapse", "separate", "spacing"]
                    .iter()
                    .any(|p| r.starts_with(p)));
        }
        u == "ring"
            || u.starts_with("ring-")
            || u.starts_with("shadow")
            || u == "outline"
            || u.starts_with("outline-")
    })
}

/// Whether an element's own classes fix its height, which then decides its block axis.
fn fixes_height(classes: &[&str]) -> bool {
    classes.iter().any(|t| {
        let u = utility_of(t);
        u.starts_with("h-") || u.starts_with("min-h-") || u.starts_with("size-")
    })
}

/// Whether an element is inline-level or a pill: a chip, a tag, a badge, an eyebrow.
fn inline_level(node: &Node, classes: &[&str]) -> bool {
    [
        "span", "code", "kbd", "mark", "small", "a", "abbr", "b", "i", "em", "strong", "label",
    ]
    .contains(&node.tag())
        || classes.iter().any(|t| {
            matches!(
                utility_of(t),
                "inline"
                    | "inline-flex"
                    | "inline-block"
                    | "inline-grid"
                    | "w-fit"
                    | "rounded-full"
            )
        })
}

fn own_text(node: &Node) -> bool {
    match node {
        Node::Element { children, .. } => children
            .iter()
            .any(|c| matches!(c, Node::Text(t) if !t.trim().is_empty())),
        Node::Text(_) => false,
    }
}

/// The dense padding floor of a layer, px: a copy of `SPACING_LAYER_FLOORS[layer].padding` in roles.source.ts.
pub fn layer_padding_floor(layer: &str) -> Option<f32> {
    match layer {
        "pills" => Some(5.0),
        "chips" => Some(9.0),
        "controls" => Some(12.0),
        "cards" => Some(14.0),
        "containers" => Some(21.0),
        "layout" => Some(17.0),
        _ => None,
    }
}

/// The layer of a contract that has one: a copy of `COMPONENT_LAYERS` in lib/tokens/roles.source.ts. `None` is checked
/// at the fallback floors (14 inset, 7 gap).
pub fn component_layer(contract: &str) -> Option<&'static str> {
    match contract {
        "app/badge" | "ui/status-badge" | "ui/mzizi-verified-badge" => Some("pills"),
        "discover/category-chip" | "discover/category-chips" => Some("chips"),
        "app/button"
        | "ui/button"
        | "app/input"
        | "ui/input"
        | "ui/native-select"
        | "ui/segmented-control"
        | "app/toolbar-menu"
        | "app/top-bar-action"
        | "app/quick-search" => Some("controls"),
        "app/card"
        | "ui/card"
        | "app/stat-tile"
        | "discover/discover-card"
        | "app/alert"
        | "ui/alert" => Some("cards"),
        "app/confirm-action"
        | "app/detail-panel"
        | "app/command-palette"
        | "app/account-menu"
        | "ui/toaster" => Some("containers"),
        "app/app-shell"
        | "app/page-header"
        | "site/container"
        | "site/section"
        | "discover/discover-shell" => Some("layout"),
        _ => None,
    }
}

/// Between adjacent controls, px: `SPACING_LAYER_FLOORS.controls.between`.
pub const CONTROLS_BETWEEN_PX: f32 = 9.0;
/// A pill's gap, px: `SPACING_LAYER_FLOORS.pills.gap`.
pub const PILLS_GAP_PX: f32 = 3.0;

/// Whether a node has a direct child that is an interactive control (a copy of `childrenAreControls` in runner.ts).
fn children_are_controls(node: &Node) -> bool {
    match node {
        Node::Element { children, .. } => children
            .iter()
            .any(|c| matches!(c, Node::Element { .. }) && is_interactive(c)),
        Node::Text(_) => false,
    }
}

fn has_siblings(node: &Node) -> bool {
    match node {
        Node::Element { children, .. } => {
            children
                .iter()
                .filter(|c| match c {
                    Node::Element { tag, .. } => {
                        !["style", "script", "link", "meta"].contains(&tag.as_str())
                    }
                    Node::Text(t) => !t.trim().is_empty(),
                })
                .count()
                >= 2
        }
        Node::Text(_) => false,
    }
}

/// What a node's own classes violate of the spacing floor, as `(class, sentence)` pairs: a `gap-*` or `space-*`
/// under `GAP_FLOOR_PX` on a node with two or more children; padding under `INSET_FLOOR_PX` on a node with text
/// of its own that draws an edge (inline axis; block axis too unless it is a control, fixes its own height or is
/// inline-level); a negative margin on a text container; a tight `leading-*` on body copy. A copy of
/// `spacingViolations` in `contracts/runner.ts`; `contracts/spacing-cases.json` is the shared table.
pub fn spacing_violations(node: &Node, layer: Option<&str>) -> Vec<(String, String)> {
    if let Some(l) = layer {
        if layer_padding_floor(l).is_none() {
            panic!("unknown spacing layer \"{l}\"");
        }
    }
    let mut out = Vec::new();
    let classes: Vec<&str> = class_of(node).split_whitespace().collect();
    let text = own_text(node);
    let edge = draws_edge(&classes);
    let control = is_interactive(node) || fixes_height(&classes) || inline_level(node, &classes);
    let siblings = has_siblings(node);
    // Each element against its OWN layer's dense floor (owner 2026-11-19), a copy of `spacingViolations` in runner.ts:
    // an interactive element is a control whatever its component; a component with no known layer keeps 14 and 7.
    let element_layer = layer.map(|l| if is_interactive(node) { "controls" } else { l });
    let inset_floor = element_layer
        .and_then(layer_padding_floor)
        .unwrap_or(INSET_FLOOR_PX);
    let gap_floor = if layer.is_some() && children_are_controls(node) {
        CONTROLS_BETWEEN_PX
    } else if layer == Some("pills") {
        PILLS_GAP_PX
    } else {
        GAP_FLOOR_PX
    };
    let body_copy = ["p", "li", "dd", "blockquote", "figcaption", "td", "th"].contains(&node.tag());
    for t in &classes {
        let u = utility_of(t);
        if let Some((neg, kind, v)) = spacing_utility(u) {
            let px = space_of(v);
            if let Some(p) = px.filter(|p| is_gap_kind(kind) && !neg && *p < gap_floor && siblings)
            {
                out.push((
                    t.to_string(),
                    format!("`{t}` is a {p}px gap, below the {gap_floor}px Bundu spacing floor"),
                ));
            } else if text && neg && kind.starts_with('m') && px.is_some_and(|p| p > 0.0) {
                out.push((
                    t.to_string(),
                    format!("`{t}` is a negative margin on a text container"),
                ));
            } else if let Some(p) = px.filter(|_| text && edge && !neg) {
                let inline = ["p", "px", "pl", "pr", "ps", "pe"].contains(&kind);
                let block = ["p", "py", "pt", "pb"].contains(&kind) && !control;
                if (inline || block) && p < inset_floor {
                    out.push((
                        t.to_string(),
                        format!(
                            "`{t}` is {p}px of {} padding on a text container, below the {inset_floor}px Bundu inset floor",
                            if inline { "inline" } else { "block" }
                        ),
                    ));
                }
            }
            continue;
        }
        if body_copy && text {
            let l = match u.strip_prefix("leading-") {
                Some("none") => Some(1.0),
                Some("tight") => Some(1.25),
                Some("snug") => Some(1.375),
                Some(r) => r
                    .strip_prefix('[')
                    .and_then(|r| r.strip_suffix(']'))
                    .filter(|n| is_leading_number(n))
                    .and_then(|n| n.parse::<f32>().ok()),
                None => None,
            };
            if let Some(n) = l.filter(|n| *n < LEADING_FLOOR) {
                out.push((
                    t.to_string(),
                    format!("`{t}` is a {n} line height on body copy, below the {LEADING_FLOOR} Bundu floor"),
                ));
            }
        }
    }
    out
}

/// Spacing exceptions, `<contract name>:<offending class>`. A copy of `SPACING_GAPS` in `contracts/runner.ts`
/// (keys only; the reasons live there); `__tests__/spacing-floor.test.ts` holds the two equal.
pub const SPACING_GAPS: &[&str] = &[
    "app/bar-chart:gap-px",
    "app/toolbar:sm:gap-0",
    "ui/card:has-[>img:first-child]:pt-0",
    "ui/markdown-renderer:px-1.5",
];

/// The largest height, in px, an element's classes declare on a fine pointer at desktop density:
/// `h-N`, `min-h-N`, `size-N` on the 4px Tailwind scale, their `[Npx]` arbitrary forms, or a
/// size role (`h-control`).
pub fn declared_height(classes: &str) -> Option<u32> {
    declared_height_at(classes, false)
}

/// As [`declared_height`], on a coarse pointer when `coarse`: a size role takes its touch value.
pub fn declared_height_at(classes: &str, coarse: bool) -> Option<u32> {
    classes
        .split_whitespace()
        .filter_map(|c| {
            let v = c
                .strip_prefix("min-h-")
                .or_else(|| c.strip_prefix("h-"))
                .or_else(|| c.strip_prefix("size-"))?;
            if let Some(px) = v.strip_prefix('[').and_then(|v| v.strip_suffix("px]")) {
                px.parse().ok()
            } else if let Ok(n) = v.parse::<u32>() {
                Some(n * 4)
            } else {
                ROLE_HEIGHTS
                    .iter()
                    .find(|(name, _, _)| *name == v)
                    .map(|(_, touch, desktop)| if coarse { *touch } else { *desktop })
            }
        })
        .max()
}

// ─── The sheets of the class-free builds ──

/// The least height a class-free build's look gives its controls: each rule of a pattern sheet
/// (`styles/pattern/*.css`) that holds at every screen size and sets `min-height` in rem, as its
/// selector and its pixels. Nested rules, and those inside a query, are left out.
pub fn sheet_min_heights(css: &str) -> Vec<(String, u32)> {
    let mut plain = String::new();
    let mut rest = css;
    while let Some((before, after)) = rest.split_once("/*") {
        plain.push_str(before);
        rest = after.split_once("*/").map_or("", |(_, tail)| tail);
    }
    plain.push_str(rest);
    let (mut out, mut depth, mut selector, mut body) =
        (Vec::new(), 0, String::new(), String::new());
    for c in plain.chars() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    let height = body
                        .split(';')
                        .filter_map(|d| d.trim().strip_prefix("min-height:"))
                        .filter_map(|v| v.trim().strip_suffix("rem")?.parse::<f32>().ok())
                        .next_back();
                    let name = selector.trim();
                    if let (Some(rem), false) = (height, name.starts_with('@')) {
                        out.push((name.to_owned(), (rem * 16.0).round() as u32));
                    }
                    selector.clear();
                    body.clear();
                }
            }
            _ if depth == 0 => selector.push(c),
            _ if depth == 1 => body.push(c),
            _ => {}
        }
    }
    out
}

/// Write each height a sheet gives an element as the class that [`declared_height`] reads, so that
/// a class-free build is held to the same `min_height` clause as one that carries classes. A
/// selector outside what [`select`] reads gives nothing, so a control that only such a rule makes
/// tall enough still fails.
pub fn dress(rendered: &mut Rendered, heights: &[(String, u32)]) {
    fn mark(node: &mut Node, marks: &mut impl Iterator<Item = Option<u32>>) {
        if let Node::Element {
            attrs, children, ..
        } = node
        {
            if let Some(px) = marks.next().flatten() {
                attrs.push(("class".to_owned(), format!("min-h-[{px}px]")));
            }
            for child in children {
                mark(child, marks);
            }
        }
    }
    for root in &mut rendered.roots {
        let marks: Vec<Option<u32>> = {
            let all = root.elements();
            let mut marks = vec![None; all.len()];
            for (selector, px) in heights {
                for hit in select(root, selector).unwrap_or_default() {
                    for (at, e) in all.iter().enumerate() {
                        if std::ptr::eq(*e, hit) {
                            marks[at] = Some(*px);
                        }
                    }
                }
            }
            marks
        };
        mark(root, &mut marks.into_iter());
    }
}

// ─── The clause evaluator ───────────────────────────────────────────────────────────────────

/// A variant table's rows: (variant, value).
pub type Rows<'a> = Vec<(&'a str, String)>;

/// One component under contract.
#[derive(Debug, Clone, Default)]
pub struct Case<'a> {
    /// The component's name in the registry.
    pub name: &'a str,
    /// The contract's text: a component module's `CONTRACT`.
    pub contract: &'a str,
    /// Named render states. `default` is required.
    pub states: Vec<(&'a str, Rendered)>,
    /// Prop defaults a `<name>` subject can resolve to.
    pub defaults: Vec<(&'a str, String)>,
    /// Variant tables: (enum, column, [(variant, value)]).
    pub columns: Vec<(&'a str, &'a str, Rows<'a>)>,
    /// The inline `style` properties this component still renders, a recorded gap rather than
    /// a hidden one (#481); `--*` admits any custom property. Empty for every component that
    /// meets the CSP rule. [`Case::check`] fails any other property, and an entry no state
    /// renders any more, so the list only shrinks.
    pub allowed_styles: &'a [&'a str],
}

/// A clause's words: a quoted string is one, quotes included.
pub fn tokens(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = line.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else if c == '"' {
            // A quoted string is one token, quotes kept. A quote left open runs to the end of
            // the line and stays open, so `quoted` does not take it for a quoted operand.
            chars.next();
            let mut s = String::from("\"");
            for c in chars.by_ref() {
                s.push(c);
                if c == '"' {
                    break;
                }
            }
            out.push(s);
        } else {
            let mut s = String::new();
            while let Some(&c) = chars.peek() {
                if c.is_whitespace() {
                    break;
                }
                s.push(c);
                chars.next();
            }
            out.push(s);
        }
    }
    out
}

/// A word without its quotes.
pub fn unquote(t: &str) -> &str {
    t.strip_prefix('"')
        .and_then(|t| t.strip_suffix('"'))
        .unwrap_or(t)
}

/// The clauses inside `contract … end`.
pub fn clauses(contract: &str) -> Vec<&str> {
    let lines: Vec<&str> = contract.lines().map(str::trim).collect();
    assert_eq!(
        lines.first(),
        Some(&"contract"),
        "a contract opens with `contract`"
    );
    assert_eq!(lines.last(), Some(&"end"), "a contract closes with `end`");
    lines[1..lines.len() - 1]
        .iter()
        .copied()
        .filter(|l| !l.is_empty())
        .collect()
}

/// The text inside a quoted token, or `None` when the token is not quoted.
pub fn quoted(t: &str) -> Option<&str> {
    t.strip_prefix('"')?.strip_suffix('"')
}

/// The one quoted operand a predicate takes; any other shape is an `Err`.
fn one_quoted<'a>(name: &str, operands: &'a [String]) -> Result<&'a str, String> {
    match operands {
        [only] => quoted(only),
        _ => None,
    }
    .ok_or_else(|| format!("`{name}` takes exactly one quoted operand"))
}

/// Evaluate a value predicate. `Err` is a clause this evaluator cannot apply.
///
/// `contains "<s>"` is a substring; `has "<token>"` is one whole whitespace-separated token
/// (`has "line-through"` is not satisfied by `hover:line-through`). `not <predicate>` negates
/// any one predicate (`not contains "line-through"`, `not has "uppercase"`).
///
/// Every operand is quoted, and a predicate takes exactly the operands it names: an unquoted
/// operand, an extra one, or (for `in`) none at all is an `Err`, and `not` of an `Err` stays an
/// `Err`, never a pass. The grammar and every verdict match `evaluatePredicate` in
/// `contracts/runner.ts`; `__tests__/contracts/fixtures/predicates.json` holds both to the same
/// cases. `at_least <n>` (an unquoted number) is evaluated here only, for prop defaults and
/// variant columns, which only the Rust suites have.
pub fn holds(value: &str, pred: &[String]) -> Result<bool, String> {
    let Some((head, operands)) = pred.split_first() else {
        return Err("an empty predicate".into());
    };
    match head.as_str() {
        "not" => match operands.first().map(String::as_str) {
            None => Err("`not` needs a predicate".into()),
            Some("not") => Err("`not not`: one `not` only".into()),
            Some(_) => holds(value, operands).map(|b| !b),
        },
        "is" => Ok(value == one_quoted(head, operands)?),
        "contains" => Ok(value.contains(one_quoted(head, operands)?)),
        "has" => {
            let want = one_quoted(head, operands)?;
            if want.is_empty() || want.contains(char::is_whitespace) {
                return Err("`has` takes one class token, with no whitespace".into());
            }
            Ok(value.split_whitespace().any(|c| c == want))
        }
        "not_empty" if operands.is_empty() => Ok(!value.trim().is_empty()),
        "not_empty" => Err("`not_empty` takes no operand".into()),
        "at_least" => {
            let [n] = operands else {
                return Err("`at_least` takes one number".into());
            };
            let n: f64 = n.parse().map_err(|_| "at_least needs a number")?;
            let v: f64 = value
                .parse()
                .map_err(|_| format!("`{value}` is not a number"))?;
            Ok(v >= n)
        }
        "in" => {
            let set: Option<Vec<&str>> = operands.iter().map(|p| quoted(p)).collect();
            match set {
                Some(set) if !set.is_empty() => Ok(set.contains(&value)),
                _ => Err("`in` takes one or more quoted operands, and only those".into()),
            }
        }
        "uses" => {
            let token = one_quoted(head, operands)?;
            if !token.starts_with("--") {
                return Err("`uses` takes \"--token\"".into());
            }
            Ok(value.contains(&format!("var({token}")))
        }
        _ => Err(format!(
            "`{head}` is not a predicate this evaluator evaluates"
        )),
    }
}

/// The attribute a contract's name for it stands for.
pub fn root_attr(name: &str) -> Option<&'static str> {
    match name {
        "slot" => Some("data-slot"),
        "portal" => Some("data-portal"),
        "role" => Some("role"),
        "label" => Some("aria-label"),
        "class" => Some("class"),
        _ => None,
    }
}

impl<'a> Case<'a> {
    /// A component's contract, with no state drawn yet.
    pub fn new(name: &'a str, contract: &'a str) -> Self {
        Case {
            name,
            contract,
            ..Case::default()
        }
    }

    /// The root element of a state.
    pub fn state(&self, name: &str) -> Result<&Node, String> {
        self.states
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, rendered)| rendered.root())
            .ok_or_else(|| format!("no `{name}` state is rendered for {}", self.name))
    }

    /// A variant table.
    pub fn column(&self, enm: &str, col: &str) -> Result<&Rows<'a>, String> {
        self.columns
            .iter()
            .find(|(e, c, _)| *e == enm && *c == col)
            .map(|(_, _, v)| v)
            .ok_or_else(|| format!("no `{enm} {col}` table"))
    }

    /// Whether one clause holds. A clause that cannot be answered is an `Err`.
    pub fn evaluate(&self, clause: &str) -> Result<bool, String> {
        let t = tokens(clause);
        let first = t.first().ok_or("empty clause")?.as_str();

        // `when <state> shows <element> "<text>"`
        // and `when <state> <root attribute> <predicate…>`
        if first == "when" {
            let root = self.state(t.get(1).ok_or("`when` needs a state")?)?;
            if t.len() == 5 && t[2] == "shows" {
                let text = unquote(&t[4]);
                return Ok(root
                    .elements()
                    .iter()
                    .any(|e| e.tag() == t[3] && e.carries(text)));
            }
            if let Some(attr) = t.get(2).and_then(|s| root_attr(s)) {
                let value = root
                    .attr(attr)
                    .ok_or_else(|| format!("the `{}` root has no `{attr}`", t[1]))?;
                return holds(value, &t[3..]);
            }
            return Err(
                "only `when <state> shows <element> \"<text>\"` and `when <state> <root attribute> <predicate>` are evaluated"
                    .into(),
            );
        }

        // `uses <data-slot>`: an element carrying that slot is rendered in the default state.
        if first == "uses" && t.len() == 2 {
            let root = self.state("default")?;
            return Ok(root
                .elements()
                .iter()
                .any(|e| e.attr("data-slot") == Some(t[1].as_str())));
        }

        // `every <enum> <column> <predicate…>`
        if first == "every" {
            let rows = self.column(&t[1], &t[2])?;
            if rows.is_empty() {
                return Err(format!("`{} {}` has no rows", t[1], t[2]));
            }
            for (_, value) in rows {
                if !holds(value, &t[3..])? {
                    return Ok(false);
                }
            }
            return Ok(true);
        }

        // `<element> "<text>" min_height <n>`
        if t.len() == 4 && t[1].starts_with('"') && t[2] == "min_height" {
            let n: u32 = t[3].parse().map_err(|_| "min_height needs a number")?;
            let text = unquote(&t[1]);
            let mut found = false;
            for (_, root) in &self.states {
                for e in root.elements() {
                    let own = e.tag() == first && e.carries(text);
                    if own {
                        found = true;
                        // The touch floor is judged on a coarse pointer (see contracts/runner.ts).
                        let classes = e.attr("class").unwrap_or("");
                        let coarse: String = classes
                            .split_whitespace()
                            .filter_map(|c| c.strip_prefix("pointer-coarse:"))
                            .collect::<Vec<_>>()
                            .join(" ");
                        let h = declared_height_at(&coarse, true)
                            .or_else(|| declared_height_at(classes, true))
                            // Judged as the tap region: a button-like control drawn at 42px keeps
                            // 45px through the hit-area pseudo-element (owner 2026-12-22).
                            .map(|h| hit_region(e, h, HIT_AREA_PX));
                        if h.is_none_or(|h| h < n) {
                            return Ok(false);
                        }
                    }
                }
            }
            return if found {
                Ok(true)
            } else {
                Err(format!("no <{first}> reading \"{text}\" is rendered"))
            };
        }

        // `<enum>.<variant> <column> <predicate…>` or `<variant>.<column> <predicate…>`
        if let Some((a, b)) = first.split_once('.') {
            let explicit = self.columns.iter().any(|(e, _, _)| *e == a) && t.len() >= 3;
            let (value, pred) = if explicit {
                let rows = self.column(a, &t[1])?;
                let v = rows
                    .iter()
                    .find(|(v, _)| *v == b)
                    .ok_or_else(|| format!("`{a}` has no variant `{b}`"))?;
                (v.1.clone(), &t[2..])
            } else {
                let mut hits = self
                    .columns
                    .iter()
                    .filter(|(_, c, _)| *c == b)
                    .filter_map(|(_, _, rows)| rows.iter().find(|(v, _)| *v == a));
                let hit = hits
                    .next()
                    .ok_or_else(|| format!("no enum has a variant `{a}` with a `{b}` column"))?;
                if hits.next().is_some() {
                    return Err(format!("`{a}.{b}` is ambiguous across enums"));
                }
                (hit.1.clone(), &t[1..])
            };
            return holds(&value, pred);
        }

        // `<name> <predicate…>` — a root attribute, else a prop default.
        if let Some(attr) = root_attr(first) {
            let root = self.state("default")?;
            let value = root
                .attr(attr)
                .ok_or_else(|| format!("the root has no `{attr}`"))?;
            return holds(value, &t[1..]);
        }
        if let Some((_, value)) = self.defaults.iter().find(|(n, _)| *n == first) {
            return holds(value, &t[1..]);
        }
        Err(format!(
            "`{first}` names no root attribute and no prop default"
        ))
    }

    /// Everything that breaks the contract, as sentences; empty when it is kept.
    pub fn failures(&self) -> Vec<String> {
        let mut out = Vec::new();
        let slot = match self.state("default") {
            Ok(root) => root.attr("data-slot"),
            Err(why) => return vec![why],
        };
        let group = slot.map(|slot| format!("{slot}-group"));
        let mut used: Vec<&str> = Vec::new();
        for (state, rendered) in &self.states {
            // Several of the part stand in its own named group, and a state that draws nothing is an
            // empty `<template>`: the same two that the TypeScript suites take. A contract that gives a
            // state a slot of its own says which, and that clause is held below.
            let drawn = rendered.attr("data-slot");
            let several = drawn.is_some() && drawn == group.as_deref();
            let own = format!("when {state} slot is ");
            let has_own = self.contract.lines().any(|l| l.trim().starts_with(&own));
            if !has_own && !several && rendered.tag() != "template" && drawn != slot {
                out.push(format!("the `{state}` state renders a different data-slot"));
            }
            for e in rendered.elements() {
                let Some(style) = e.attr("style") else {
                    continue;
                };
                let properties = style_properties(style);
                let mut banned = properties.is_empty();
                for property in &properties {
                    match self.allowed_styles.iter().find(|a| allows(a, property)) {
                        Some(allowed) => used.push(allowed),
                        None => banned = true,
                    }
                }
                if banned {
                    out.push(format!(
                        "an inline style attribute, which a strict Content-Security-Policy \
                         blocks (#444), with a property outside its allowed {:?}: [{state}] <{}> style=\"{style}\"",
                        self.allowed_styles,
                        e.tag()
                    ));
                }
            }
        }
        for allowed in self.allowed_styles {
            if !used.contains(allowed) {
                out.push(format!(
                    "no state renders an inline `{allowed}` any more: remove it from its \
                     allowed_styles (#481)"
                ));
            }
        }
        let list = clauses(self.contract);
        if list.is_empty() {
            out.push("an empty contract".to_owned());
        }
        for clause in list {
            match self.evaluate(clause) {
                Ok(true) => {}
                Ok(false) => out.push(format!("contract clause fails: `{clause}`")),
                Err(why) => out.push(format!(
                    "contract clause cannot be evaluated, which is a failure, not a pass \
                     (RFC-0006 FM-12): `{clause}`: {why}"
                )),
            }
        }
        out
    }

    /// Panic with everything that breaks the contract.
    ///
    /// # Panics
    ///
    /// When [`Case::failures`] has any.
    pub fn check(&self) {
        let failures = self.failures();
        assert!(
            failures.is_empty(),
            "{}:\n  {}",
            self.name,
            failures.join("\n  ")
        );
    }
}

/// A variant table's rows, from every variant of an enum.
pub fn rows<T: Copy>(
    all: &[T],
    slug: fn(T) -> &'static str,
    value: fn(T) -> String,
) -> Vec<(&'static str, String)> {
    all.iter().map(|&v| (slug(v), value(v))).collect()
}

// ─── A CSS selector subset, for a contract's `checks` and `density` ────────────────────────

/// One compound selector: an optional tag (or `*`), `.class`es, attributes (`[a]`, `[a="v"]`,
/// `[a^="v"]`, `[a*="v"]`, `[a$="v"]`) and the pseudo-classes a contract uses: `:is(…)`,
/// `:not(…)`, `:empty`, `:first-child`, `:last-child` and `:nth-child(n)`. A selector outside this subset
/// is an `Err`, which the caller turns into a failure (FM-12).
#[derive(Debug, Default)]
struct Compound {
    tag: Option<String>,
    classes: Vec<String>,
    attrs: Vec<(String, Option<(char, String)>)>,
    is: Vec<Vec<Complex>>,
    not: Vec<Vec<Complex>>,
    /// 1-based, from the front.
    nth: Option<usize>,
    last: bool,
    empty: bool,
}

/// Compounds from left to right, each with what joins it to the one before: a space, `>`, `+`
/// or `~`. The first has a space.
type Complex = Vec<(char, Compound)>;

fn outside(s: &str) -> String {
    format!("selector `{s}` is outside the evaluated subset")
}

/// Where the bracket that `s` starts with closes, past any inside it and any quoted text.
fn closing(s: &str) -> Result<usize, String> {
    let (mut depth, mut quote) = (0_usize, None);
    for (i, c) in s.char_indices() {
        match (quote, c) {
            (Some(q), _) if q == c => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '(' | '[') => depth += 1,
            (None, ')' | ']') => {
                depth -= 1;
                if depth == 0 {
                    return Ok(i);
                }
            }
            _ => {}
        }
    }
    Err(format!("an unclosed bracket in `{s}`"))
}

/// A name at the start of `s`, with `\:`-style escapes read, and how long it is there.
fn ident(s: &str) -> (String, usize) {
    let mut out = String::new();
    let mut chars = s.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '\\' => out.extend(chars.next().map(|(_, c)| c)),
            c if c.is_ascii_alphanumeric() || matches!(c, '-' | '_') => out.push(c),
            _ => return (out, i),
        }
    }
    (out, s.len())
}

fn compound(s: &str) -> Result<Compound, String> {
    let mut out = Compound::default();
    let mut rest = s;
    if let Some(after) = rest.strip_prefix('*') {
        rest = after;
    } else if rest.starts_with(|c: char| c.is_ascii_alphabetic()) {
        let (tag, n) = ident(rest);
        out.tag = Some(tag);
        rest = &rest[n..];
    }
    while let Some(c) = rest.chars().next() {
        match c {
            '.' | '#' => {
                let (name, n) = ident(&rest[1..]);
                if c == '.' {
                    out.classes.push(name);
                } else {
                    out.attrs.push(("id".to_owned(), Some(('=', name))));
                }
                rest = &rest[1 + n..];
            }
            '[' => {
                let end = closing(rest)?;
                let inner = &rest[1..end];
                out.attrs.push(match inner.split_once('=') {
                    None => (inner.trim().to_owned(), None),
                    Some((k, v)) => {
                        let op = k.chars().last().filter(|c| "^*$".contains(*c));
                        let k = k.trim_end_matches(['^', '*', '$']).trim();
                        let v = unquote(v.trim()).to_owned();
                        (k.to_owned(), Some((op.unwrap_or('='), v)))
                    }
                });
                rest = &rest[end + 1..];
            }
            ':' => {
                let (name, n) = ident(&rest[1..]);
                rest = &rest[1 + n..];
                let inner = if rest.starts_with('(') {
                    let end = closing(rest)?;
                    let inner = &rest[1..end];
                    rest = &rest[end + 1..];
                    inner
                } else {
                    ""
                };
                match name.as_str() {
                    "is" => out.is.push(selectors(inner)?),
                    "not" => out.not.push(selectors(inner)?),
                    "first-child" => out.nth = Some(1),
                    "last-child" => out.last = true,
                    "empty" => out.empty = true,
                    "nth-child" => out.nth = Some(inner.trim().parse().map_err(|_| outside(s))?),
                    _ => return Err(outside(s)),
                }
            }
            _ => return Err(outside(s)),
        }
    }
    Ok(out)
}

/// Read a selector list. Whitespace and commas inside `[…]` and `(…)` belong to that part.
fn selectors(list: &str) -> Result<Vec<Complex>, String> {
    let mut out: Vec<Complex> = vec![Vec::new()];
    let mut joined = ' ';
    let mut rest = list.trim();
    while let Some(c) = rest.chars().next() {
        match c {
            ',' | '>' | '+' | '~' => {
                let begun = out.last().is_some_and(|one| !one.is_empty());
                if !begun || joined != ' ' {
                    return Err(outside(list));
                }
                if c == ',' {
                    out.push(Vec::new());
                } else {
                    joined = c;
                }
                rest = rest[1..].trim_start();
            }
            _ => {
                let mut end = 0;
                while let Some(c) = rest[end..].chars().next() {
                    match c {
                        '[' | '(' => end += closing(&rest[end..])? + 1,
                        '\\' => end += 2,
                        c if c.is_whitespace() || ",>+~".contains(c) => break,
                        c => end += c.len_utf8(),
                    }
                }
                let one = (joined, compound(&rest[..end])?);
                out.last_mut().expect("a list has a first").push(one);
                joined = ' ';
                rest = rest[end..].trim_start();
            }
        }
    }
    if joined != ' ' || out.iter().any(Vec::is_empty) {
        return Err(outside(list));
    }
    Ok(out)
}

/// An element, and where it is: its parent, and its place among the elements beside it.
struct Placed<'a> {
    node: &'a Node,
    parent: Option<usize>,
    /// The element before it, if there is one.
    before: Option<usize>,
    /// 1-based.
    place: usize,
    last: bool,
}

/// Every element under `root`, itself first, depth first.
fn placed(root: &Node) -> Vec<Placed<'_>> {
    fn add<'a>(out: &mut Vec<Placed<'a>>, parent: usize) {
        let Node::Element { children, .. } = out[parent].node else {
            return;
        };
        let inside = children
            .iter()
            .filter(|n| matches!(n, Node::Element { .. }));
        let count = inside.clone().count();
        let mut before = None;
        for (i, node) in inside.enumerate() {
            let at = out.len();
            out.push(Placed {
                node,
                parent: Some(parent),
                before,
                place: i + 1,
                last: i + 1 == count,
            });
            before = Some(at);
            add(out, at);
        }
    }
    let mut out = vec![Placed {
        node: root,
        parent: None,
        before: None,
        place: 1,
        last: true,
    }];
    add(&mut out, 0);
    out
}

impl Compound {
    fn matches(&self, all: &[Placed<'_>], at: usize) -> bool {
        let e = all[at].node;
        self.tag.as_deref().is_none_or(|t| e.tag() == t)
            && self.nth.is_none_or(|n| all[at].place == n)
            && (!self.last || all[at].last)
            && (!self.empty || matches!(e, Node::Element { children, .. } if children.is_empty()))
            && self.classes.iter().all(|k| {
                e.attr("class")
                    .is_some_and(|v| v.split_whitespace().any(|w| w == k))
            })
            && self.attrs.iter().all(|(k, test)| {
                let Some((op, v)) = test else {
                    return e.attr(k).is_some();
                };
                e.attr(k).is_some_and(|is| match op {
                    '^' => !v.is_empty() && is.starts_with(v),
                    '*' => !v.is_empty() && is.contains(v),
                    '$' => !v.is_empty() && is.ends_with(v),
                    _ => is == v,
                })
            })
            && self.is.iter().all(|l| l.iter().any(|c| fits(c, all, at)))
            && !self.not.iter().flatten().any(|c| fits(c, all, at))
    }
}

/// Whether the element at `at` is what `complex` selects, read from its right end.
fn fits(complex: &[(char, Compound)], all: &[Placed<'_>], at: usize) -> bool {
    let Some(((joined, own), left)) = complex.split_last() else {
        return true;
    };
    if !own.matches(all, at) {
        return false;
    }
    if left.is_empty() {
        return true;
    }
    let step = |i: usize| match joined {
        ' ' | '>' => all[i].parent,
        _ => all[i].before,
    };
    let once = matches!(joined, '>' | '+');
    let mut next = step(at);
    while let Some(i) = next {
        if fits(left, all, i) {
            return true;
        }
        next = if once { None } else { step(i) };
    }
    false
}

/// Every element under (and including) `root` that `selector` selects, in document order.
pub fn select<'a>(root: &'a Node, selector: &str) -> Result<Vec<&'a Node>, String> {
    let list = selectors(selector)?;
    let all = placed(root);
    Ok((0..all.len())
        .filter(|&at| list.iter().any(|one| fits(one, &all, at)))
        .map(|at| all[at].node)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_reads_what_any_renderer_writes() {
        let html = "<!doctype html>\n<!-- a <b> note --><p\n  id='a \"b\"' data-x=1 hidden class=\"c&#60;d\">\
                    one<br>two &amp; <img src=x/>\
                    <style>a > b { }</style><i/></p\n>";
        let nodes = parse(html);
        let p = nodes.iter().find(|n| n.tag() == "p").unwrap();
        assert_eq!(p.attr("id"), Some("a \"b\""));
        assert_eq!(p.attr("data-x"), Some("1"));
        assert_eq!(p.attr("hidden"), Some(""));
        assert_eq!(p.attr("class"), Some("c<d"));
        assert_eq!(p.text(), "onetwo & a > b { }");
        let tags: Vec<&str> = p.elements().iter().map(|e| e.tag()).collect();
        assert_eq!(tags, ["p", "br", "img", "style", "i"]);
    }

    #[test]
    fn markup_that_does_not_close_is_refused() {
        for html in ["<p>", "<p></b>", "</p>", "<p", "<p a=\"b>", "<!-- a", "<=>"] {
            assert!(std::panic::catch_unwind(|| parse(html)).is_err(), "{html}");
        }
    }

    #[test]
    fn a_port_is_told_what_it_breaks() {
        const CONTRACT: &str =
            "contract\n  slot is \"tile\"\n  when busy shows p \"Wait\"\n  tint is \"gold\"\nend";
        let case = |busy: &str| Case {
            states: vec![
                (
                    "default",
                    Rendered::from_html("<p data-slot=tile>Ready</p>"),
                ),
                ("busy", Rendered::from_html(busy)),
            ],
            defaults: vec![("tint", "gold".to_owned())],
            ..Case::new("tile", CONTRACT)
        };
        assert_eq!(
            case("<p data-slot=tile>Wait</p>").failures(),
            Vec::<String>::new()
        );
        let failures = case("<p data-slot=box style='color: red'>No</p>").failures();
        assert_eq!(failures.len(), 3, "{failures:#?}");
        // With no state drawn there is nothing to hold.
        assert_eq!(Case::new("tile", CONTRACT).failures().len(), 1);
    }
}
