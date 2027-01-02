//! What an artifact may hold and what it may never do. What it looks like in each state is in its
//! contract and its goldens.

use mzizi_roots::draw::draw;
use serde_json::{Value, json};

fn answer(part: &str, props: &Value) -> Value {
    let asked = json!({ "props": props, "slots": [] });
    serde_json::from_str(&draw(part, &asked.to_string())).unwrap()
}

fn drawn(mut props: Value) -> String {
    props["id"] = "a".into();
    if props["title"].is_null() {
        props["title"] = "It".into();
    }
    let answer = answer("mzizi-artifact", &props);
    answer["html"]
        .as_str()
        .unwrap_or_else(|| panic!("{answer}"))
        .to_owned()
}

#[test]
fn a_page_somebody_made_is_sealed() {
    let html = drawn(json!({
        "kind": "page",
        "page": { "html": "\"></iframe><script>steal()</script><meta http-equiv=\"refresh\" content=\"0;url=//x\">" }
    }));
    // All of it is inside the frame's own text, with the marks that could end it written out.
    assert!(!html.contains("<script"), "{html}");
    assert_eq!(html.matches("</iframe>").count(), 1);
    assert!(html.contains("sandbox=\"\""));
    assert!(html.contains("default-src 'none'") || html.contains("default-src &#39;none&#39;"));
    assert!(!html.contains("allow-same-origin"));
}

#[test]
fn a_page_by_its_address_runs_only_when_the_app_says_so() {
    let page = |runs: bool| {
        drawn(json!({ "kind": "page", "page": { "src": "https://made.example/1", "runs": runs } }))
    };
    assert!(page(false).contains("sandbox=\"\""));
    assert!(page(true).contains("sandbox=\"allow-scripts allow-forms\""));
    assert!(!page(true).contains("allow-same-origin"));
}

#[test]
fn what_cant_be_drawn_is_the_failed_version_under_its_own_name() {
    for props in [
        json!({ "kind": "image", "image": { "src": "javascript:alert(1)" } }),
        json!({ "kind": "page", "page": { "src": "data:text/html,x" } }),
        json!({ "kind": "table", "table": "no" }),
        json!({ "kind": "chart" }),
        json!({ "kind": "slides", "slides": [] }),
        json!({ "kind": "diagram", "diagram": { "nodes": 3 } }),
    ] {
        let html = drawn(props.clone());
        assert!(
            html.contains("It can&#39;t be shown") || html.contains("It can't be shown"),
            "{props}: {html}"
        );
        assert!(!html.contains("javascript:"), "{html}");
        assert!(html.contains("artifact-title"), "{html}");
    }
}

#[test]
fn an_action_leads_somewhere_or_is_not_there() {
    let with = |of: Value| json!({ "id": "a", "title": "It", "kind": "image", "image": { "src": "/x.png", "alt": "x" }, "actions": [of] });
    let wrong = answer("mzizi-artifact", &with(json!({ "does": "share" })));
    assert!(
        wrong["error"]
            .as_str()
            .unwrap()
            .contains("share leads nowhere")
    );
    // There is nothing of a picture to copy, and no address that runs a script.
    for of in [
        json!({ "does": "copy" }),
        json!({ "does": "download", "href": "javascript:alert(1)" }),
    ] {
        let html = drawn(with(of));
        assert!(!html.contains("data-does"), "{html}");
    }
}

#[test]
fn a_big_diagram_is_a_list_that_is_open() {
    let nodes: Vec<Value> = (0..81)
        .map(|n| json!({ "id": n.to_string(), "label": format!("Box {n}") }))
        .collect();
    let props = json!({ "title": "Big", "nodes": nodes });
    let html = answer("mzizi-diagram", &props)["html"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(!html.contains("<svg"), "{html}");
    assert!(
        html.contains("<details data-slot=\"diagram-list\" open"),
        "{html}"
    );
    assert!(html.contains("Box 80"));
}

#[test]
fn the_words_on_the_lines_of_a_diagram_are_all_there() {
    let props = json!({
        "title": "T",
        "nodes": [{ "id": "a", "label": "A" }, { "id": "b", "label": "B" }, { "id": "c", "label": "C" }],
        "links": [
            { "from": "a", "to": "b", "label": "one" },
            { "from": "b", "to": "a", "label": "back" },
            { "from": "a", "to": "c", "label": "two" },
            { "from": "b", "to": "c", "label": "three" },
        ],
    });
    let html = answer("mzizi-diagram", &props)["html"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        html.matches("data-slot=\"diagram-answer\"").count(),
        4,
        "{html}"
    );
}
