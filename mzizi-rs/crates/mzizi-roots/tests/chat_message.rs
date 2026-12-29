//! Messaging UI safety and shared receipt vocabulary.

use mzizi_roots::components::chat_message::{MessageFrom, MessageReceipt, RenderProps, render};
use mzizi_roots::node::Node;

#[test]
fn unknown_receipts_remain_unreported_and_text_is_escaped() {
    let mut props = RenderProps::new(
        MessageFrom::Assistant,
        "Shamwari",
        vec![Node::text("<script>alert(1)</script>")],
    );
    props.receipt = MessageReceipt::from_slug("unknown");
    let html = render(&props);
    assert!(!html.contains("message-receipt"));
    assert!(!html.contains("<script>"));
    assert!(html.contains("&#60;script&#62;"));
    assert!(!html.contains(" class="));
}

#[test]
fn receipt_vocabulary_matches_web_contract() {
    let web = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../components/registry/n6-pages/mzizi-message-receipt.ts"),
    )
    .expect("canonical web receipt vocabulary");
    for slug in [
        "queued",
        "sending",
        "sent",
        "delivered",
        "read",
        "failed",
        "kept",
        "working",
        "answered",
    ] {
        let receipt = MessageReceipt::from_slug(slug).unwrap();
        let (state, label, icon) = receipt.presentation();
        assert_eq!(state, slug);
        assert!(web.contains(&format!(
            "{state}: {{ icon: \"{icon}\", label: \"{label}\" }}"
        )));
        assert!(mzizi_roots::components::site_icons::icon_path(icon).is_some());
        let mut props = RenderProps::new(MessageFrom::Me, "You", vec![]);
        props.receipt = Some(receipt);
        let html = render(&props);
        assert!(html.contains(&format!("data-state=\"{state}\"")));
        assert!(html.contains(label));
    }
}
