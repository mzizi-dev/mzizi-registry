//! The Rust button emits structure, state and ARIA only (issue #708): no class attribute
//! at all, unless the adopter passes one. The markup a browser receives is what is asserted.

use mzizi_roots::components::button::{self, ButtonSize, ButtonVariant};
use mzizi_roots::node::Node;

fn render(variant: ButtonVariant, size: ButtonSize, disabled: bool, class: &str) -> String {
    button::render(&button::RenderProps {
        variant,
        size,
        disabled,
        class: class.to_owned(),
        children: vec![Node::text("Save")],
        ..button::RenderProps::default()
    })
}

#[test]
fn no_variant_or_size_emits_a_class_attribute() {
    for variant in [
        ButtonVariant::Default,
        ButtonVariant::Outline,
        ButtonVariant::Secondary,
        ButtonVariant::Ghost,
        ButtonVariant::Destructive,
        ButtonVariant::Link,
    ] {
        for size in [
            ButtonSize::Default,
            ButtonSize::Sm,
            ButtonSize::Lg,
            ButtonSize::Icon,
            ButtonSize::IconSm,
        ] {
            let html = render(variant, size, false, "");
            assert!(
                !html.contains("class="),
                "{}/{} rendered a class: {html}",
                variant.slug(),
                size.slug()
            );
            assert!(
                html.contains(&format!("data-variant=\"{}\"", variant.slug())),
                "{html}"
            );
            assert!(
                html.contains(&format!("data-size=\"{}\"", size.slug())),
                "{html}"
            );
            assert!(html.contains("data-slot=\"button\""), "{html}");
        }
    }
}

#[test]
fn state_is_mirrored_to_data_state() {
    assert!(
        render(ButtonVariant::Default, ButtonSize::Default, false, "")
            .contains("data-state=\"enabled\"")
    );
    let disabled = render(ButtonVariant::Default, ButtonSize::Default, true, "");
    assert!(disabled.contains("data-state=\"disabled\""), "{disabled}");
    assert!(disabled.contains("disabled"), "{disabled}");
}

#[test]
fn the_adopters_class_passes_through_and_nothing_else_is_added() {
    let html = render(ButtonVariant::Outline, ButtonSize::Sm, false, "w-full mt-2");
    assert!(html.contains("class=\"w-full mt-2\""), "{html}");
    assert_eq!(html.matches("class=").count(), 1, "{html}");
}
