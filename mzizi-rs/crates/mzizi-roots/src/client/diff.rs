//! What to change in a drawn tree to make it another one.
//!
//! Pure, so it is tested here and not in a browser: a patch names a node by its place in the tree,
//! and patches are applied in order, each to the tree the ones before it left.

#![cfg_attr(
    not(all(target_arch = "wasm32", target_os = "unknown")),
    allow(dead_code)
)]

use crate::node::{self, Node};

/// A tree as a browser holds it: no fragments, no two texts side by side, no empty text, and nothing
/// that [`node::render_to_string`] would not write.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Tree {
    Element {
        tag: &'static str,
        attrs: Vec<(String, String)>,
        children: Vec<Tree>,
    },
    Text(String),
    /// A `<style>` element and its CSS.
    Style(String),
}

impl Tree {
    /// The nodes as a browser would hold them after reading what the serialiser writes.
    pub(super) fn of(node: &Node) -> Vec<Self> {
        let mut out = Vec::new();
        push(&mut out, node, 0);
        out
    }
}

fn push(out: &mut Vec<Tree>, node: &Node, depth: usize) {
    if depth >= node::MAX_DEPTH {
        return;
    }
    match node {
        Node::Text(text) if text.is_empty() => {}
        Node::Text(text) => {
            if let Some(Tree::Text(before)) = out.last_mut() {
                before.push_str(text);
            } else {
                out.push(Tree::Text(text.clone()));
            }
        }
        Node::Fragment(nodes) => {
            for node in nodes {
                push(out, node, depth + 1);
            }
        }
        Node::Style(css) => out.push(Tree::Style(node::safe_css(css))),
        Node::Data(json) => out.push(Tree::Element {
            tag: "script",
            attrs: vec![("type".to_owned(), node::DATA_TYPE.to_owned())],
            children: vec![Tree::Text(json.to_string())],
        }),
        // A place for the content of a host that is not Rust. An app that runs here has none.
        Node::Slot(_) => {}
        Node::Element {
            tag,
            attrs,
            children,
        } => {
            if !node::is_written(tag) {
                return;
            }
            let mut inside = Vec::new();
            if !node::is_void(tag) {
                for child in children {
                    push(&mut inside, child, depth + 1);
                }
            }
            // A browser keeps the first of two attributes with one name.
            let mut kept: Vec<(String, String)> = Vec::with_capacity(attrs.len());
            for (name, value) in attrs {
                if node::is_plain_name(name) && !kept.iter().any(|(n, _)| n == name) {
                    kept.push((name.clone(), value.clone()));
                }
            }
            out.push(Tree::Element {
                tag,
                attrs: kept,
                children: inside,
            });
        }
    }
}

/// Where a node is: the index at each level, from the top.
pub(super) type Path = Vec<usize>;

/// One change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Patch {
    /// The text, or the CSS of a `<style>`, is this now.
    Text(Path, String),
    /// The attribute is this now.
    Set(Path, String, String),
    /// The attribute is gone.
    Unset(Path, String),
    /// Another node stands here now.
    Replace(Path, Tree),
    /// A new node stands here, before the one that was here.
    Insert(Path, Tree),
    /// The node here is gone.
    Remove(Path),
}

/// The changes that make `old` into `new`.
pub(super) fn diff(old: &[Tree], new: &[Tree]) -> Vec<Patch> {
    let mut out = Vec::new();
    children(&mut out, &mut Vec::new(), old, new);
    out
}

fn children(out: &mut Vec<Patch>, at: &mut Path, old: &[Tree], new: &[Tree]) {
    // What is the same at both ends stays, so a row that goes from the middle of a list does not
    // redraw the rows after it.
    let head = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let tail = old[head..]
        .iter()
        .rev()
        .zip(new[head..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let old = &old[head..old.len() - tail];
    let new = &new[head..new.len() - tail];
    for (i, (a, b)) in old.iter().zip(new).enumerate() {
        at.push(head + i);
        one(out, at, a, b);
        at.pop();
    }
    let both = old.len().min(new.len());
    let here = |at: &Path, i: usize| {
        let mut path = at.clone();
        path.push(head + i);
        path
    };
    for i in (both..old.len()).rev() {
        out.push(Patch::Remove(here(at, i)));
    }
    for (i, node) in new.iter().enumerate().skip(both) {
        out.push(Patch::Insert(here(at, i), node.clone()));
    }
}

fn one(out: &mut Vec<Patch>, at: &mut Path, old: &Tree, new: &Tree) {
    match (old, new) {
        (Tree::Text(a), Tree::Text(b)) | (Tree::Style(a), Tree::Style(b)) => {
            if a != b {
                out.push(Patch::Text(at.clone(), b.clone()));
            }
        }
        (
            Tree::Element {
                tag: a,
                attrs: old_attrs,
                children: old_children,
            },
            Tree::Element {
                tag: b,
                attrs: new_attrs,
                children: new_children,
            },
        ) if a == b => {
            for (name, _) in old_attrs {
                if !new_attrs.iter().any(|(n, _)| n == name) {
                    out.push(Patch::Unset(at.clone(), name.clone()));
                }
            }
            for attr in new_attrs {
                if !old_attrs.contains(attr) {
                    out.push(Patch::Set(at.clone(), attr.0.clone(), attr.1.clone()));
                }
            }
            children(out, at, old_children, new_children);
        }
        _ => out.push(Patch::Replace(at.clone(), new.clone())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::node::{El, el};

    /// Apply patches to a tree the way the browser side applies them to the page.
    fn apply(tree: &mut Vec<Tree>, patches: Vec<Patch>) {
        fn level<'a>(tree: &'a mut Vec<Tree>, path: &[usize]) -> &'a mut Vec<Tree> {
            match path {
                [] | [_] => tree,
                [first, rest @ ..] => match &mut tree[*first] {
                    Tree::Element { children, .. } => level(children, rest),
                    other => panic!("{other:?} has no children"),
                },
            }
        }
        for patch in patches {
            let path = match &patch {
                Patch::Text(p, _)
                | Patch::Set(p, ..)
                | Patch::Unset(p, _)
                | Patch::Replace(p, _)
                | Patch::Insert(p, _)
                | Patch::Remove(p) => p.clone(),
            };
            let i = *path.last().unwrap();
            let siblings = level(tree, &path);
            match patch {
                Patch::Text(_, text) => match &mut siblings[i] {
                    Tree::Text(t) | Tree::Style(t) => *t = text,
                    Tree::Element { .. } => panic!("an element has no text of its own"),
                },
                Patch::Set(_, name, value) => {
                    let Tree::Element { attrs, .. } = &mut siblings[i] else {
                        panic!("only an element has attributes")
                    };
                    match attrs.iter_mut().find(|(n, _)| *n == name) {
                        Some(attr) => attr.1 = value,
                        None => attrs.push((name, value)),
                    }
                }
                Patch::Unset(_, name) => {
                    let Tree::Element { attrs, .. } = &mut siblings[i] else {
                        panic!("only an element has attributes")
                    };
                    attrs.retain(|(n, _)| *n != name);
                }
                Patch::Replace(_, node) => siblings[i] = node,
                Patch::Insert(_, node) => siblings.insert(i, node),
                Patch::Remove(_) => {
                    siblings.remove(i);
                }
            }
        }
    }

    /// Attributes in name order, since a browser gives their order no meaning.
    fn sorted(tree: &[Tree]) -> Vec<Tree> {
        tree.iter()
            .map(|node| match node {
                Tree::Element {
                    tag,
                    attrs,
                    children,
                } => {
                    let mut attrs = attrs.clone();
                    attrs.sort();
                    Tree::Element {
                        tag,
                        attrs,
                        children: sorted(children),
                    }
                }
                other => other.clone(),
            })
            .collect()
    }

    fn list(rows: &[&str]) -> Vec<Tree> {
        Tree::of(
            &el("ul")
                .child(Node::each(rows, |row| el("li").text(row)))
                .into(),
        )
    }

    #[test]
    fn the_same_tree_needs_nothing() {
        assert_eq!(diff(&list(&["a", "b"]), &list(&["a", "b"])), vec![]);
    }

    #[test]
    fn a_row_that_goes_leaves_the_others_alone() {
        assert_eq!(
            diff(&list(&["a", "b", "c"]), &list(&["b", "c"])),
            vec![Patch::Remove(vec![0, 0])]
        );
        assert_eq!(
            diff(&list(&["a", "c"]), &list(&["a", "b", "c"])),
            vec![Patch::Insert(
                vec![0, 1],
                Tree::of(&el("li").text("b").into()).remove(0)
            )]
        );
    }

    #[test]
    fn only_what_differs_changes() {
        let row = |open: bool, count: u32| -> Vec<Tree> {
            let row: El = el("button")
                .attr("aria-expanded", open)
                .flag("disabled", !open)
                .child(el("span").text(count));
            Tree::of(&row.into())
        };
        assert_eq!(
            diff(&row(false, 1), &row(true, 2)),
            vec![
                Patch::Unset(vec![0], "disabled".into()),
                Patch::Set(vec![0], "aria-expanded".into(), "true".into()),
                Patch::Text(vec![0, 0, 0], "2".into()),
            ]
        );
    }

    #[test]
    fn a_tree_is_what_a_browser_reads_back() {
        let node = Node::fragment(vec![
            Node::text("a"),
            Node::fragment(vec![Node::text(""), Node::text("b")]),
            Node::element("script", &[], vec![Node::text("no")]),
            Node::text("c"),
            el("input").child("a void element has no children").into(),
            el("p").attr("id", "first").attr("id", "second").into(),
            Node::Style("a{}</style>".into()),
        ]);
        assert_eq!(
            Tree::of(&node),
            vec![
                Tree::Text("abc".into()),
                Tree::Element {
                    tag: "input",
                    attrs: vec![],
                    children: vec![]
                },
                Tree::Element {
                    tag: "p",
                    attrs: vec![("id".into(), "first".into())],
                    children: vec![]
                },
                Tree::Style("a{}<\\/style>".into()),
            ]
        );
    }

    #[test]
    fn the_patches_make_any_tree_into_any_other() {
        /// A small generator, so a failure is the same failure on every run.
        struct Seed(u64);
        impl Seed {
            fn below(&mut self, n: u64) -> u64 {
                self.0 = self
                    .0
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1);
                (self.0 >> 33) % n
            }
            fn node(&mut self, depth: u32) -> Node {
                match self.below(if depth == 0 { 2 } else { 6 }) {
                    0 => Node::text(["", "a", "b", "c d"][self.below(4) as usize]),
                    1 => Node::Style(["a{}", "b{}"][self.below(2) as usize].into()),
                    2 => Node::Fragment((0..self.below(3)).map(|_| self.node(depth - 1)).collect()),
                    _ => {
                        let mut node = el(["div", "p", "input"][self.below(3) as usize]);
                        for name in ["id", "class", "hidden"] {
                            if self.below(2) == 0 {
                                node = node.attr(name, self.below(3));
                            }
                        }
                        for _ in 0..self.below(5) {
                            node = node.child(self.node(depth - 1));
                        }
                        node.into()
                    }
                }
            }
        }
        let mut seed = Seed(20_261_229);
        for turn in 0..4_000 {
            let (old, new) = (Tree::of(&seed.node(4)), Tree::of(&seed.node(4)));
            let mut tree = old.clone();
            apply(&mut tree, diff(&old, &new));
            assert_eq!(sorted(&tree), sorted(&new), "turn {turn}");
        }
    }
}
