//! Drawing a tree in a page, and listening to it.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{
    Document, Element, HtmlElement, HtmlInputElement, HtmlOptionElement, HtmlSelectElement,
    HtmlTextAreaElement,
};

use super::App;
use super::diff::{Patch, Tree, diff};
use crate::event::{ARG, Event, ON};

/// The events a component can name an action for.
const EVENTS: [&str; 4] = ["click", "input", "change", "submit"];

const SVG: &str = "http://www.w3.org/2000/svg";

type Listener = Closure<dyn FnMut(web_sys::Event)>;

struct Mounted<A> {
    root: Element,
    app: RefCell<A>,
    drawn: RefCell<Vec<Tree>>,
    listeners: RefCell<Vec<(&'static str, Listener)>>,
    /// The page is being changed. A browser can send an event for that change itself, such as the
    /// `change` of a field that is taken away while it is being typed in; it is not a person's.
    drawing: Cell<bool>,
}

/// A running app. Dropping it changes nothing: the app runs for as long as the page does, or until
/// [`Handle::unmount`].
pub struct Handle<A: App + 'static>(Rc<Mounted<A>>);

impl<A: App + 'static> Clone for Handle<A> {
    fn clone(&self) -> Self {
        Self(Rc::clone(&self.0))
    }
}

/// Draw `app` inside `root` and keep it drawn.
///
/// Markup that is already there is kept when it is what the app draws, so a page the server wrote is
/// taken over in place. Anything else inside `root` is replaced.
pub fn mount<A: App + 'static>(root: &Element, app: A) -> Handle<A> {
    let tree = Tree::of(&app.view());
    let mounted = Rc::new(Mounted {
        root: root.clone(),
        app: RefCell::new(app),
        drawn: RefCell::new(tree),
        listeners: RefCell::new(Vec::new()),
        drawing: Cell::new(false),
    });
    if !take_over(root, &mounted.drawn.borrow()) {
        mounted.redraw();
    }
    for name in EVENTS {
        let to = Rc::clone(&mounted);
        let listener = Listener::new(move |event| to.hear(name, &event));
        // A listener for one of these names on an element cannot be refused.
        let _ = root.add_event_listener_with_callback(name, listener.as_ref().unchecked_ref());
        mounted.listeners.borrow_mut().push((name, listener));
    }
    Handle(mounted)
}

impl<A: App + 'static> Handle<A> {
    /// Change the app from outside the page: a timer, a reply from the network, a key pressed
    /// anywhere.
    ///
    /// # Panics
    ///
    /// Panics if it is called while the app is updating or drawing.
    pub fn update(&self, change: impl FnOnce(&mut A)) {
        change(&mut self.0.app.borrow_mut());
        self.0.draw();
    }

    /// Stop listening. What was drawn stays in the page.
    pub fn unmount(self) {
        for (name, listener) in self.0.listeners.take() {
            let _ = self
                .0
                .root
                .remove_event_listener_with_callback(name, listener.as_ref().unchecked_ref());
        }
    }
}

impl<A: App + 'static> Mounted<A> {
    fn hear(&self, name: &str, event: &web_sys::Event) {
        if self.drawing.get() {
            return;
        }
        let Some(from) = event.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
            return;
        };
        let names = format!("{ON}{name}");
        let Ok(Some(element)) = from.closest(&format!("[{names}]")) else {
            return;
        };
        if !self.root.contains(Some(&element)) {
            return;
        }
        if name == "submit" {
            event.prevent_default();
        }
        let action = element.get_attribute(&names).unwrap_or_default();
        let arg = element.get_attribute(ARG).unwrap_or_default();
        let value = held(&from);
        let Ok(mut app) = self.app.try_borrow_mut() else {
            return;
        };
        app.update(&Event {
            action: &action,
            arg: &arg,
            value: &value,
        });
        drop(app);
        self.draw();
        if matches!(name, "input" | "change") {
            hold(&from);
        }
    }

    /// Change what the app draws differently now.
    fn draw(&self) {
        let new = Tree::of(&self.app.borrow().view());
        let patches = diff(&self.drawn.borrow(), &new);
        *self.drawn.borrow_mut() = new;
        self.drawing.set(true);
        // An element that is given `autofocus` takes the focus once everything is in place, because
        // what it stands in may have been hidden until now.
        let mut asks = None;
        let done = patches.iter().all(|patch| {
            if let Patch::Set(path, name, _) = patch
                && name == "autofocus"
            {
                asks = node_at(&self.root, path);
            }
            apply(&self.root, patch).is_some()
        });
        if let Some(asks) = asks {
            focus(&asks);
        }
        self.drawing.set(false);
        if !done {
            // Something else changed the page, so the places no longer fit.
            self.redraw();
        }
    }

    /// Draw everything again.
    fn redraw(&self) {
        self.drawing.set(true);
        self.root.set_text_content(None);
        for node in self.drawn.borrow().iter() {
            if let Some(node) = create(&self.root, node) {
                let _ = self.root.append_child(&node);
                focus(&node);
            }
        }
        self.drawing.set(false);
    }
}

/// Whether what is in `parent` is `tree`. Attributes are made right on the way, because a server and
/// a browser can differ in one (a time, a theme) without being different pages.
fn take_over(parent: &web_sys::Node, tree: &[Tree]) -> bool {
    let nodes = parent.child_nodes();
    if nodes.length() as usize != tree.len() {
        return false;
    }
    (0..nodes.length())
        .zip(tree)
        .all(|(i, tree)| match (nodes.item(i), tree) {
            (Some(node), Tree::Text(text)) => {
                node.node_type() == web_sys::Node::TEXT_NODE
                    && node.text_content().as_deref() == Some(text)
            }
            (Some(node), Tree::Style(css)) => {
                node.dyn_ref::<Element>()
                    .is_some_and(|e| e.local_name() == "style")
                    && node.text_content().as_deref() == Some(css)
            }
            (
                Some(node),
                Tree::Element {
                    tag,
                    attrs,
                    children,
                },
            ) => {
                let Some(element) = node.dyn_ref::<Element>() else {
                    return false;
                };
                if !element.local_name().eq_ignore_ascii_case(tag) || !take_over(&node, children) {
                    return false;
                }
                for (name, value) in attrs {
                    if element.get_attribute(name).as_deref() != Some(value) {
                        set(element, name, value);
                    }
                }
                true
            }
            (None, _) => false,
        })
}

fn node_at(root: &Element, path: &[usize]) -> Option<web_sys::Node> {
    path.iter()
        .try_fold(root.clone().into(), |node: web_sys::Node, i| {
            node.child_nodes().item(u32::try_from(*i).ok()?)
        })
}

fn apply(root: &Element, patch: &Patch) -> Option<()> {
    match patch {
        Patch::Text(path, text) => node_at(root, path)?.set_text_content(Some(text)),
        Patch::Set(path, name, value) => {
            set(&node_at(root, path)?.dyn_into().ok()?, name, value);
        }
        Patch::Unset(path, name) => {
            let element: Element = node_at(root, path)?.dyn_into().ok()?;
            element.remove_attribute(name).ok()?;
            property(&element, name, None);
        }
        Patch::Replace(path, tree) => {
            let old = node_at(root, path)?;
            let parent = old.parent_node()?;
            let new = create(&parent, tree)?;
            parent.replace_child(&new, &old).ok()?;
            focus(&new);
        }
        Patch::Insert(path, tree) => {
            let (last, above) = path.split_last()?;
            let parent = node_at(root, above)?;
            let new = create(&parent, tree)?;
            let before = parent.child_nodes().item(u32::try_from(*last).ok()?);
            parent.insert_before(&new, before.as_ref()).ok()?;
            focus(&new);
        }
        Patch::Remove(path) => {
            let old = node_at(root, path)?;
            old.parent_node()?.remove_child(&old).ok()?;
        }
    }
    Some(())
}

/// A tree as page nodes, for a place inside `parent`.
fn create(parent: &web_sys::Node, tree: &Tree) -> Option<web_sys::Node> {
    let document: Document = parent.owner_document()?;
    Some(match tree {
        Tree::Text(text) => document.create_text_node(text).into(),
        Tree::Style(css) => {
            let style = document.create_element("style").ok()?;
            style.set_text_content(Some(css));
            style.into()
        }
        Tree::Element {
            tag,
            attrs,
            children,
        } => {
            let inside_svg = parent
                .dyn_ref::<Element>()
                .is_some_and(|e| e.namespace_uri().as_deref() == Some(SVG));
            let element = if inside_svg || *tag == "svg" {
                document.create_element_ns(Some(SVG), tag).ok()?
            } else {
                document.create_element(tag).ok()?
            };
            for child in children {
                element.append_child(&create(&element, child)?).ok()?;
            }
            for (name, value) in attrs {
                set(&element, name, value);
            }
            element.into()
        }
    })
}

fn set(element: &Element, name: &str, value: &str) {
    // The tree holds plain names only, which a browser takes.
    let _ = element.set_attribute(name, value);
    property(element, name, Some(value));
}

/// `value`, `checked` and `selected` say what a field starts with. What it holds now is a property of the same
/// name, which a browser stops changing with the attribute once a person has used the field.
fn property(element: &Element, name: &str, value: Option<&str>) {
    match name {
        "value" => {
            let value = value.unwrap_or_default();
            if let Some(input) = element.dyn_ref::<HtmlInputElement>() {
                if !matches!(input.type_().as_str(), "checkbox" | "radio") && input.value() != value
                {
                    input.set_value(value);
                }
            } else if let Some(area) = element.dyn_ref::<HtmlTextAreaElement>() {
                if area.value() != value {
                    area.set_value(value);
                }
            } else if let Some(select) = element.dyn_ref::<HtmlSelectElement>() {
                select.set_value(value);
            }
        }
        "checked" => {
            if let Some(input) = element.dyn_ref::<HtmlInputElement>() {
                input.set_checked(value.is_some());
            }
        }
        "selected" => {
            if let Some(option) = element.dyn_ref::<HtmlOptionElement>() {
                option.set_selected(value.is_some());
            }
        }
        _ => {}
    }
}

/// What a field holds, as [`Event::value`] gives it.
fn held(element: &Element) -> String {
    if let Some(input) = element.dyn_ref::<HtmlInputElement>() {
        if input.type_() == "checkbox" {
            input.checked().to_string()
        } else {
            input.value()
        }
    } else if let Some(area) = element.dyn_ref::<HtmlTextAreaElement>() {
        area.value()
    } else if let Some(select) = element.dyn_ref::<HtmlSelectElement>() {
        select.value()
    } else {
        String::new()
    }
}

/// Put a field back to what the app drew, if the app did not take what was typed.
fn hold(element: &Element) {
    if let Some(input) = element.dyn_ref::<HtmlInputElement>() {
        if matches!(input.type_().as_str(), "checkbox" | "radio") {
            input.set_checked(input.has_attribute("checked"));
            return;
        }
    }
    if let Some(value) = element.get_attribute("value") {
        property(element, "value", Some(&value));
    }
}

/// Focus the element that asks for it, in what was just added.
fn focus(added: &web_sys::Node) {
    let Some(element) = added.dyn_ref::<Element>() else {
        return;
    };
    let asks = if element.has_attribute("autofocus") {
        Some(element.clone())
    } else {
        element.query_selector("[autofocus]").ok().flatten()
    };
    if let Some(asks) = asks.and_then(|e| e.dyn_into::<HtmlElement>().ok()) {
        let _ = asks.focus();
    }
}
