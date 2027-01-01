//! `mzizi_roots::client` in a real browser, with the real components.
//!
//! ```sh
//! cargo test --target wasm32-unknown-unknown -p mzizi-roots --features client --test browser
//! ```
//!
//! needs `wasm-bindgen-test-runner` and a browser driver: ci.yml sets both up.

#![cfg(all(target_arch = "wasm32", target_os = "unknown", feature = "client"))]

use mzizi_roots::client::{App, Handle, mount};
use mzizi_roots::node::{Node, el, render_to_string};
use mzizi_roots::shell::mzizi_command_palette::{
    self as palette, CommandItem, MziziCommandPaletteProps,
};
use mzizi_roots::shell::mzizi_toast_provider::{
    self as toasts, MziziToastProviderProps, ToastItem, ToastKind,
};
use mzizi_roots::shell::mzizi_update_prompt::{self as prompt, UpdatePromptProps};
use mzizi_roots::{Event, components::site_icon};
use wasm_bindgen::JsCast;
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
use web_sys::{Document, Element, EventInit, HtmlElement, HtmlInputElement};

wasm_bindgen_test_configure!(run_in_browser);

fn document() -> Document {
    web_sys::window().unwrap().document().unwrap()
}

/// An element in the page, holding `html` as the server would send it.
fn page(html: &str) -> Element {
    let root = document().create_element("div").unwrap();
    root.set_inner_html(html);
    document().body().unwrap().append_child(&root).unwrap();
    root
}

fn find(root: &Element, selector: &str) -> HtmlElement {
    root.query_selector(selector)
        .unwrap()
        .unwrap_or_else(|| panic!("no {selector} in {}", root.inner_html()))
        .unchecked_into()
}

fn count(root: &Element, selector: &str) -> u32 {
    root.query_selector_all(selector).unwrap().length()
}

/// Dispatch an event that bubbles, and say whether the page let it do what it does by itself.
fn send(target: &Element, name: &str) -> bool {
    let init = EventInit::new();
    init.set_bubbles(true);
    init.set_cancelable(true);
    target
        .dispatch_event(&web_sys::Event::new_with_event_init_dict(name, &init).unwrap())
        .unwrap()
}

fn write(input: &HtmlElement, text: &str) {
    input.unchecked_ref::<HtmlInputElement>().set_value(text);
    send(input, "input");
}

fn value(input: &HtmlElement) -> String {
    input.unchecked_ref::<HtmlInputElement>().value()
}

/// An app of three functions, for what no component does by itself.
struct Page<S> {
    state: S,
    view: fn(&S) -> Node,
    update: fn(&mut S, &Event<'_>),
}

impl<S> App for Page<S> {
    fn view(&self) -> Node {
        (self.view)(&self.state)
    }
    fn update(&mut self, event: &Event<'_>) {
        (self.update)(&mut self.state, event);
    }
}

fn start<S: 'static>(
    root: &Element,
    state: S,
    view: fn(&S) -> Node,
    update: fn(&mut S, &Event<'_>),
) -> Handle<Page<S>> {
    mount(
        root,
        Page {
            state,
            view,
            update,
        },
    )
}

fn toast(id: &str) -> ToastItem {
    ToastItem {
        id: id.to_owned(),
        kind: ToastKind::Info,
        title: format!("Toast {id}"),
        message: None,
        dismissible: true,
    }
}

fn draw_toasts(open: &[ToastItem]) -> Node {
    toasts::node(&MziziToastProviderProps {
        children: vec![el("p").text("Page").into()],
        ..MziziToastProviderProps::new(open.to_vec())
    })
}

fn dismiss(open: &mut Vec<ToastItem>, event: &Event<'_>) {
    if let Some(toasts::Action::Dismiss(id)) = toasts::Action::read(event) {
        open.retain(|t| t.id != id);
    }
}

#[wasm_bindgen_test]
fn the_servers_markup_is_taken_over_in_place() {
    let open = vec![toast("a"), toast("b"), toast("c")];
    let root = page(&render_to_string(&[draw_toasts(&open)]));
    let (first, third) = (root.first_child().unwrap(), find(&root, "[data-arg=c]"));

    start(&root, open, |open| draw_toasts(open), dismiss);
    assert!(root.first_child().unwrap().is_same_node(Some(&first)));

    find(&root, "[data-arg=a]").click();
    assert_eq!(count(&root, "[role=alert]"), 2);
    assert!(count(&root, "[data-arg=a]") == 0 && count(&root, "[data-arg=b]") == 1);
    // The rows that stayed are the same elements, so nothing in them starts again.
    assert!(find(&root, "[data-arg=c]").is_same_node(Some(&third)));

    find(&root, "[data-arg=c]").click();
    find(&root, "[data-arg=b]").click();
    assert_eq!(count(&root, "[role=alert]"), 0);
    assert!(root.first_child().unwrap().is_same_node(Some(&first)));
}

#[wasm_bindgen_test]
fn markup_that_is_not_the_apps_is_replaced() {
    for before in ["", "<p>Loading</p>", "<p>Page</p><div>something else</div>"] {
        let root = page(before);
        start(&root, vec![toast("a")], |open| draw_toasts(open), dismiss);
        assert_eq!(
            root.inner_html(),
            {
                let drawn = page(&render_to_string(&[draw_toasts(&[toast("a")])]));
                drawn.inner_html()
            },
            "over {before:?}"
        );
        find(&root, "[data-arg=a]").click();
        assert_eq!(count(&root, "[role=alert]"), 0);
    }
}

struct Search {
    open: bool,
    query: String,
    chosen: Vec<String>,
}

fn draw_palette(state: &Search) -> Node {
    let item = |id: &str| CommandItem {
        id: id.to_owned(),
        label: id.to_owned(),
        description: None,
        category: None,
        shortcut: None,
        node: None,
    };
    palette::node(&MziziCommandPaletteProps {
        open: state.open,
        query: state.query.clone(),
        items: ["home", "events", "house"]
            .into_iter()
            .filter(|id| id.contains(&state.query))
            .map(item)
            .collect(),
        ..MziziCommandPaletteProps::default()
    })
}

#[wasm_bindgen_test]
fn the_palette_searches_and_chooses() {
    let root = page("");
    let state = Search {
        open: false,
        query: String::new(),
        chosen: Vec::new(),
    };
    let app = start(
        &root,
        state,
        draw_palette,
        |state, event| match palette::Action::read(event) {
            Some(palette::Action::Search(query)) => state.query = query,
            Some(palette::Action::Select(id)) => {
                state.chosen.push(id);
                state.open = false;
            }
            Some(palette::Action::Close) => state.open = false,
            None => panic!("{event:?}"),
        },
    );
    assert_eq!(root.inner_html(), "");

    app.update(|page| page.state.open = true);
    assert_eq!(count(&root, "[role=option]"), 3);
    let field = find(&root, "input");
    field.focus().unwrap();
    write(&field, "ho");
    assert_eq!(count(&root, "[role=option]"), 2);
    assert_eq!(value(&field), "ho");
    // Drawing the results again leaves the field alone, so a person can go on typing.
    assert!(
        document()
            .active_element()
            .unwrap()
            .is_same_node(Some(&field))
    );

    find(&root, "[data-arg=house]").click();
    assert_eq!(root.inner_html(), "");
    app.update(|page| assert_eq!(page.state.chosen, ["house"]));
}

#[wasm_bindgen_test]
fn a_critical_update_takes_the_focus() {
    let root = page("");
    let app = start(
        &root,
        false,
        |visible| {
            prompt::node(&UpdatePromptProps {
                visible: *visible,
                is_critical: true,
                ..UpdatePromptProps::default()
            })
        },
        |_, _| {},
    );
    app.update(|page| page.state = true);
    let update = find(&root, "[data-on-click=update]");
    assert!(
        document()
            .active_element()
            .unwrap()
            .is_same_node(Some(&update))
    );
}

#[wasm_bindgen_test]
fn a_field_holds_what_the_app_draws() {
    let root = page("");
    start(
        &root,
        String::from("1"),
        |digits| {
            el("form")
                .on("submit", "send")
                .child(
                    el("input")
                        .attr("name", "held")
                        .attr("value", digits)
                        .on("input", "type"),
                )
                .child(el("input").attr("name", "free").on("input", "ignored"))
                .child(
                    el("input")
                        .attr("name", "box")
                        .attr("type", "checkbox")
                        .flag("checked", digits.len() > 2)
                        .on("change", "tick"),
                )
                .child(el("output").text(digits))
                .into()
        },
        |digits, event| match event.action {
            "type" if event.value.bytes().all(|b| b.is_ascii_digit()) => {
                *digits = event.value.to_owned();
            }
            "tick" => {
                assert!(matches!(event.value, "true" | "false"));
                digits.push('9');
            }
            "send" => *digits = "sent".to_owned(),
            _ => {}
        },
    );
    let field = find(&root, "[name=held]");
    write(&field, "12");
    assert_eq!(find(&root, "output").text_content().unwrap(), "12");
    write(&field, "12x");
    assert_eq!(value(&field), "12", "a letter is not taken");

    let free = find(&root, "[name=free]");
    write(&free, "anything");
    assert_eq!(value(&free), "anything", "the app draws no value for it");

    let tick = find(&root, "[name=box]");
    let checked = |tick: &HtmlElement| tick.unchecked_ref::<HtmlInputElement>().checked();
    tick.click();
    assert!(checked(&tick), "three digits tick it");
    tick.click();
    assert!(checked(&tick), "the app draws it ticked, so it stays so");
    assert_eq!(value(&field), "1299");

    assert!(!send(&find(&root, "form"), "submit"), "the page stays");
    assert_eq!(value(&field), "sent");
}

#[wasm_bindgen_test]
fn the_nearest_action_answers_and_a_link_still_goes() {
    let root = page("");
    let app = start(
        &root,
        Vec::<String>::new(),
        |_| {
            el("div")
                .on("click", "outer")
                .child(
                    el("button")
                        .on("click", "inner")
                        .arg("7")
                        .child(el("span").attr("id", "deep").text("x")),
                )
                .child(el("a").attr("href", "#there").on("click", "link"))
                .into()
        },
        |seen, event| seen.push(format!("{}:{}", event.action, event.arg)),
    );
    find(&root, "#deep").click();
    assert!(send(&find(&root, "a"), "click"), "the link still goes");
    find(&root, "div").click();
    app.update(|page| assert_eq!(page.state, ["inner:7", "link:", "outer:"]));

    app.unmount();
    find(&root, "#deep").click();
}

#[wasm_bindgen_test]
fn an_icon_that_appears_is_drawn_as_one() {
    let root = page("");
    let app = start(
        &root,
        false,
        |on| {
            el("p")
                .child(on.then(|| {
                    site_icon::node(&site_icon::RenderProps {
                        name: "search".to_owned(),
                        ..site_icon::RenderProps::default()
                    })
                }))
                .into()
        },
        |_, _| {},
    );
    app.update(|page| page.state = true);
    let svg = "http://www.w3.org/2000/svg";
    for part in ["svg", "path"] {
        let part = root.query_selector(part).unwrap().unwrap();
        assert_eq!(part.namespace_uri().as_deref(), Some(svg));
    }
    assert_eq!(
        find(&root, "svg").get_attribute("viewBox").as_deref(),
        Some("0 0 24 24")
    );
}
