// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/mzizi-diagram.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! DIAGRAM — N2 primitive, Mzizi Roots.
//!
//! The one build of `contracts/ui/diagram.contract.json`: boxes and the lines between them, from a list of
//! both. Nobody says where a box stands: `mzizi_core::data::flow` works that out, so a diagram somebody
//! typed, or an assistant made, is laid out here and needs no script. Under it is the same thing in words,
//! for who can't see it and for who would rather read it.
//!
//! What makes no sense is left out and the rest is drawn: a link to a box that is not there, and a second
//! box with the same id. The drawing is SVG with its sizes as attributes, so a page's policy needs no
//! inline styles.
//!
//! Unstyled: `styles/pattern/mzizi-artifact.css` draws it, over `mzizi-parts.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::data::flow::{Plan, Point, Sizes, plan};
use mzizi_core::json::fill;
use mzizi_core::number::Decimal;

use crate::draw::Given;
use crate::kit::{part, with, words};
use crate::node::{Node, render_to_string};

/// What a box is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Shape {
    /// Something that is done, or a thing.
    #[default]
    Step,
    /// A question, with a way on for each answer.
    Choice,
    /// Where it begins or ends.
    End,
}

impl Shape {
    /// All of them.
    pub const ALL: &[Self] = &[Self::Step, Self::Choice, Self::End];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Step => "step",
            Self::Choice => "choice",
            Self::End => "end",
        }
    }
}

/// One box.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stop {
    /// What the links know it by.
    pub id: String,
    /// What it says.
    pub label: String,
    /// What it is.
    pub shape: Shape,
}

/// One line, from a box to another.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Link {
    /// The id of the box it leaves.
    pub from: String,
    /// The id of the box it comes to.
    pub to: String,
    /// What is written on it, such as "Yes".
    pub label: Option<String>,
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// What it shows, in a few words.
    pub title: String,
    /// The title is only for a screen reader, because the page already says it.
    pub hide_title: bool,
    /// The boxes.
    pub stops: Vec<Stop>,
    /// The lines between them.
    pub links: Vec<Link>,
    /// What opens the same thing in words.
    pub read: String,
    /// A way on, in words.
    pub next: String,
    /// A way on that has an answer written on it, in words.
    pub answer: String,
    /// What it says with no boxes.
    pub empty: String,
}

/// More boxes than this are not drawn: nobody can read them on a screen. The words have them all.
const MOST: usize = 80;

const SIZES: Sizes = Sizes {
    width: 147,
    beside: 21,
    between: 49,
    edge: 7,
};
/// The size of the letters that the boxes are measured for.
const LETTER: i32 = 14;
/// From one line of words to the next.
const LINE: i32 = 21;
/// The room over and under the words in a box.
const INSET: i32 = 14;
/// How many letters there is room for in a line of a box.
const ROOM: usize = 17;
/// And in the words on a line, which stand in the open.
const OPEN: usize = 21;
/// How wide a letter is, at most, in the words on a line.
const WIDE: i32 = 9;

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// `title` is missing, or a box has a shape that there is not.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let stops = given.props.get("nodes").list().iter().map(|of| {
        let of = given.reading(of);
        let label = of.text("label").unwrap_or_default();
        Ok(Stop {
            id: of.some("id").unwrap_or_else(|| label.clone()),
            shape: of.one_of("shape", Shape::ALL, Shape::slug)?,
            label,
        })
    });
    let links = given.props.get("links").list().iter().map(|of| {
        let of = given.reading(of);
        Link {
            from: of.text("from").unwrap_or_default(),
            to: of.text("to").unwrap_or_default(),
            label: of.some("label"),
        }
    });
    Ok(RenderProps {
        title: given.need("title")?,
        hide_title: given.flag("hideTitle"),
        stops: stops.collect::<Result<_, Error>>()?,
        links: links.collect(),
        read: given.word("read", "Read it as a list"),
        next: given.word("next", "Then: {to}"),
        answer: given.word("answer", "{label}: {to}"),
        empty: given.word("empty", "Nothing here yet"),
    })
}

/// How much room a letter takes: one, or two for the wide ones of Chinese, Japanese and Korean.
const fn room(letter: char) -> usize {
    if matches!(letter as u32, 0x1100..=0x115F | 0x2E80..=0xA4CF | 0xAC00..=0xD7A3 | 0xF900..=0xFAFF | 0xFF00..=0xFF60 | 0x1F300..=0x1FAFF)
    {
        2
    } else {
        1
    }
}

/// The words of a box, a line at a time. A word longer than a line is broken, and none is cut off.
fn lines(text: &str, most: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    let mut used = 0;
    for word in text.split_whitespace() {
        let long: usize = word.chars().map(room).sum();
        if used > 0 && used + 1 + long > most {
            lines.push(String::new());
            used = 0;
        } else if used > 0 {
            used += 1;
            if let Some(line) = lines.last_mut() {
                line.push(' ');
            }
        }
        for letter in word.chars() {
            if used + room(letter) > most {
                lines.push(String::new());
                used = 0;
            }
            used += room(letter);
            if let Some(line) = lines.last_mut() {
                line.push(letter);
            }
        }
    }
    lines
}

/// The line through these, round at its bends.
fn curve(line: &[Point]) -> String {
    let mut path = String::new();
    let mut before: Option<Point> = None;
    for at in line {
        let step = match before {
            None => format!("M{} {}", at.x, at.y),
            Some(from) if from.x == at.x => format!("V{}", at.y),
            Some(from) => {
                let half = (from.y + at.y) / 2;
                format!("C{} {half} {} {half} {} {}", from.x, at.x, at.x, at.y)
            }
        };
        path.push_str(&step);
        before = Some(*at);
    }
    path
}

fn text(slot: &'static str, anchor: &str, x: i32, first: i32, lines: &[String]) -> Node {
    let x = x.to_string();
    let spans = (0..).step_by(LINE as usize).zip(lines).map(|(down, line)| {
        let y = (first + down).to_string();
        Node::element(
            "tspan",
            &[("x", x.as_str()), ("y", y.as_str())],
            vec![Node::text(line.as_str())],
        )
    });
    Node::element(
        "text",
        &[("data-slot", slot), ("text-anchor", anchor)],
        spans.collect(),
    )
}

/// One box and its words.
fn stop(stop: &Stop, lines: &[String], tall: i32, at: Point) -> Node {
    let (left, right) = (at.x, at.x + SIZES.width);
    let (top, foot) = (at.y, at.y + tall);
    let edge = if stop.shape == Shape::Choice {
        let middle = top + tall / 2;
        let d = format!(
            "M{left} {middle}L{} {top}H{}L{right} {middle}L{} {foot}H{}Z",
            left + INSET,
            right - INSET,
            right - INSET,
            left + INSET,
        );
        Node::element("path", &[("d", d.as_str())], vec![])
    } else {
        let round = if stop.shape == Shape::End {
            tall.min(49) / 2
        } else {
            9
        };
        let size = [left, top, SIZES.width, tall, round].map(|n| n.to_string());
        Node::element(
            "rect",
            &[
                ("x", size[0].as_str()),
                ("y", size[1].as_str()),
                ("width", size[2].as_str()),
                ("height", size[3].as_str()),
                ("rx", size[4].as_str()),
            ],
            vec![],
        )
    };
    Node::element(
        "g",
        &[
            ("data-slot", "diagram-box"),
            ("data-shape", stop.shape.slug()),
        ],
        vec![
            edge,
            text(
                "diagram-words",
                "middle",
                left + SIZES.width / 2,
                top + INSET + 15,
                lines,
            ),
        ],
    )
}

/// One line and its arrow. What is written on it is drawn after all the lines, so none goes through it.
fn link(line: &[Point]) -> Option<Node> {
    let (last, before) = match line {
        [.., before, last] => (*last, *before),
        _ => return None,
    };
    let (Point { x, y }, back) = (last, if before.y < last.y { -9 } else { 9 });
    let arrow = format!("M{x} {y}L{} {}H{}Z", x - 5, y + back, x + 5);
    let mut short = line.to_vec();
    if let Some(end) = short.last_mut() {
        end.y += back;
    }
    let path =
        |slot: &str, d: &str| Node::element("path", &[("data-slot", slot), ("d", d)], vec![]);
    Some(Node::fragment(vec![
        path("diagram-line", &curve(&short)),
        path("diagram-arrow", &arrow),
    ]))
}

/// The words on the lines, each where no other is: over the box that its line comes to, or under the one
/// it leaves where more than one comes in. On a way back up they stand beside its arrow.
fn answers(links: &[(usize, usize, &Link)], drawn: &[Vec<Point>]) -> Vec<(Node, i32)> {
    let ways = links
        .iter()
        .zip(drawn)
        .filter_map(|((from, to, of), line)| {
            let (first, last) = (*line.first()?, *line.last()?);
            Some((*from, *to, lines(of.label.as_ref()?, OPEN), first, last))
        });
    let ways: Vec<_> = ways.collect();
    let down = || ways.iter().filter(|(.., first, last)| first.y < last.y);
    ways.iter()
        .map(|(from, to, said, first, last)| {
            let more = i32::try_from(said.len()).unwrap_or(1) - 1;
            let long = said.iter().map(|l| l.chars().map(room).sum()).max();
            let wide = i32::try_from(long.unwrap_or(0_usize)).unwrap_or(0) * WIDE;
            if last.y < first.y {
                let x = last.x + WIDE;
                let words = text("diagram-answer", "start", x, last.y + 17, said);
                return (words, x + wide);
            }
            let (x, y) = if down().filter(|way| way.1 == *to).count() == 1 {
                (last.x, last.y - 14 - more * LINE)
            } else if down().filter(|way| way.0 == *from).count() == 1 {
                (first.x, first.y + 17)
            } else {
                let middle = (first.y + last.y - more * LINE) / 2 + 4;
                ((first.x + last.x) / 2, middle)
            };
            let words = text("diagram-answer", "middle", x, y, said);
            (words, x + wide / 2)
        })
        .collect()
}

fn drawing(props: &RenderProps, stops: &[&Stop], links: &[(usize, usize, &Link)]) -> Node {
    let said: Vec<Vec<String>> = stops.iter().map(|s| lines(&s.label, ROOM)).collect();
    let tall: Vec<i32> = said
        .iter()
        .map(|lines| i32::try_from(lines.len()).unwrap_or(1) * LINE + 2 * INSET)
        .collect();
    let ends: Vec<(usize, usize)> = links.iter().map(|(from, to, _)| (*from, *to)).collect();
    // Room for the words on the lines, where there are any.
    let most = links.iter().filter_map(|(.., of)| of.label.as_deref());
    let most = most
        .map(|label| lines(label, OPEN).len())
        .max()
        .unwrap_or(0);
    let mut sizes = SIZES;
    if let Ok(more @ 1..) = i32::try_from(most) {
        sizes.between = 56 + (more - 1) * LINE;
    }
    let Plan {
        mut width,
        height,
        boxes,
        lines: drawn,
    } = plan(&tall, &ends, sizes);

    let mut inside: Vec<Node> = drawn.iter().filter_map(|line| link(line)).collect();
    for (((of, said), tall), at) in stops.iter().zip(&said).zip(&tall).zip(&boxes) {
        inside.push(stop(of, said, *tall, *at));
    }
    for (words, right) in answers(links, &drawn) {
        inside.push(words);
        width = width.max(right + SIZES.edge);
    }
    // In ems, so the drawing grows with the reader's own size of letters.
    let ems = |n: i32| {
        let n = Decimal::new(i64::from(n) * 100 / i64::from(LETTER), 2).trimmed();
        format!("{}em", n.value())
    };
    let svg = Node::element(
        "svg",
        &[
            ("data-slot", "diagram-drawing"),
            ("viewBox", &format!("0 0 {width} {height}")),
            ("width", &ems(width)),
            ("height", &ems(height)),
            ("role", "img"),
            ("aria-label", props.title.as_str()),
            ("focusable", "false"),
        ],
        inside,
    );
    Node::element(
        "div",
        &[
            ("data-slot", "diagram-frame"),
            ("role", "region"),
            ("aria-label", props.title.as_str()),
            ("tabindex", "0"),
        ],
        vec![svg],
    )
}

/// The same thing in words.
fn list(props: &RenderProps, stops: &[&Stop], links: &[(usize, usize, &Link)], open: bool) -> Node {
    let items = stops.iter().enumerate().map(|(i, of)| {
        let ways = links.iter().filter(|(from, ..)| *from == i);
        let ways: Vec<Node> = ways
            .map(|(_, to, link)| {
                let to = stops[*to].label.as_str();
                let said = match &link.label {
                    Some(label) => fill(&props.answer, &[("label", label), ("to", to)]),
                    None => fill(&props.next, &[("to", to)]),
                };
                Node::element("li", &[], vec![Node::text(said)])
            })
            .collect();
        let mut inside = vec![Node::text(of.label.as_str())];
        if !ways.is_empty() {
            inside.push(Node::element("ul", &[], ways));
        }
        Node::element("li", &[], inside)
    });
    let list = Node::element("ol", &[], items.collect());
    let all = vec![
        Node::element("summary", &[], vec![Node::text(props.read.as_str())]),
        list,
    ];
    let details = part("details", "diagram-list", all);
    if open {
        with(details, "open", "")
    } else {
        details
    }
}

/// The diagram as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let mut stops: Vec<&Stop> = Vec::with_capacity(props.stops.len());
    for stop in &props.stops {
        if !stops.iter().any(|s| s.id == stop.id) {
            stops.push(stop);
        }
    }
    let find = |id: &str| stops.iter().position(|s| s.id == id);
    let links: Vec<(usize, usize, &Link)> = props
        .links
        .iter()
        .filter_map(|link| Some((find(&link.from)?, find(&link.to)?, link)))
        .collect();
    let mut inside = Vec::new();
    if !props.hide_title {
        inside.push(words("figcaption", "diagram-title", &props.title));
    }
    if stops.is_empty() {
        inside.push(words("p", "diagram-none", &props.empty));
    } else {
        let drawn = stops.len() <= MOST;
        if drawn {
            inside.push(drawing(props, &stops, &links));
        }
        inside.push(list(props, &stops, &links, !drawn));
    }
    Node::element(
        "figure",
        &[
            ("data-slot", "mzizi-diagram"),
            ("aria-label", props.title.as_str()),
        ],
        inside,
    )
}

/// Render a diagram to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/diagram.contract.json`, the one contract its builds share: edit the contract file, never
/// this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-diagram"
  summary "Read it as a list" min_height 45
  when default shows figcaption "How an order is filled"
  when default shows li "Yes: Pack it"
  when empty shows p "Nothing here yet"
end"#;
