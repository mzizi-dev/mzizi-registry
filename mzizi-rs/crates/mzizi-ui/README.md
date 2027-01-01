# mzizi-ui

The primitives from the [Mzizi](https://mzizi.dev) component registry (node N2, primitives), under the name they
were first published as. The components are in [`mzizi-roots`](https://crates.io/crates/mzizi-roots),
which is Mzizi's own Rust runtime with no UI framework underneath. This crate re-exports
`mzizi_roots::components` and nothing else.

New work should depend on `mzizi-roots`:

```toml
[dependencies]
mzizi-roots = { version = "0.29", default-features = false, features = ["ui", "tailwind"] }
```

```rust
use mzizi_ui::button::{ButtonVariant, RenderProps, render};
use mzizi_ui::{Node, node};

let html = render(&RenderProps {
    variant: ButtonVariant::Outline,
    children: vec![Node::text("Cancel")],
    ..RenderProps::default()
});
```

## Moving from 0.29

Up to 0.29 these were Dioxus components. In the release after it each module has the same props and draws the same
markup, and is called as a function: `render(&props)` gives the HTML, `node(&props)` the element
tree. There is no `rsx!` and no event handler prop. A control names its action in the markup and the
module's `Action::read` says what was meant. See "What a press means" in the `mzizi-roots` README.

## Links

- A component's Rust source: `https://api.mzizi.dev/v1/rs/<name>`
- Source: <https://github.com/mzizi-dev/mzizi-registry>

Apache-2.0. Mzizi is an independent open-architecture project, operated and developed
by Nyuchi.
