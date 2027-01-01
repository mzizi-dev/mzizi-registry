# mzizi-roots

**Mzizi Roots**, the Dioxus-free runtime core of the [Mzizi](https://mzizi.dev) component
registry, and one dependency for the Dioxus components that have not moved onto it yet.

The core has no dependency and no renderer. It has two parts:

- **`node`**: the element tree. A `Node` is an element (a tag, its attributes in order, and its
  children), a text run, or a fragment. `render_to_string` writes a list of nodes as markup, and
  escapes every text node and every attribute value with the five decimal references
  (`&#38;` `&#60;` `&#62;` `&#34;` `&#39;`). It is the node shape of the Mzizi language's renderer
  (`compiler/src/render.rs` in `mzizi-dev/mzizi`), so a component written in Rust and one compiled
  from `.mz` produce the same tree.
- **`components`**: the components that render through the core, each unstyled. They carry the hooks
  a stylesheet keys off (`data-slot`, `data-variant`, `data-size`, `data-state`, `data-loading`, ARIA)
  and no class names. A `class` passed in is a pass-through for the adopter's own styling, written
  last, as given. They are alert, app-money, app-notice, badge, calendar, card, chart, checkbox, docs-shell, empty,
  filter-bar, map-zoom, markdown-renderer, mzizi-alert-banner, mzizi-calendar, mzizi-chat-message,
  mzizi-create-listing, mzizi-empty-state, mzizi-map-sheet, mzizi-notification-item,
  mzizi-registration-card, mzizi-timeline-scrubber, order-summary, payment-method-picker,
  payment-receipt, payment-status, progress, radio-group, rating, safe-area-frame, select,
  separator, sonner, spinner, switch, textarea, theme-toggle, toggle, toggle-group and site-icon,
  which draws Mzizi's own icon set (`site_icons`).
  `docs-shell` is the frame of the Bundu technical sites
  (skip link, vertical mineral strip, header, sidebar, `<main>`, footer); its look is
  `styles/pattern/docs-shell.css`.

```rust
use mzizi_roots::components::badge::{self, BadgeVariant, RenderProps};

let html = badge::render(&RenderProps {
    variant: BadgeVariant::Destructive,
    text: "Revoked".to_owned(),
    ..RenderProps::default()
});
assert_eq!(
    html,
    r#"<span data-slot="badge" data-portal="https://mzizi.dev/components/badge" data-variant="destructive">Revoked</span>"#
);
```

The three parts that lie on a map (`map-zoom`, `mzizi-timeline-scrubber`, `mzizi-map-sheet`) are
drawn by `styles/pattern/mzizi-map.css`. A page runs `setupTimelines` and `setupMapSheets` from the
registry's `map-parts` once, and the app moves its own map on the events they send.

The ticket card of an event (`registration_card`) is drawn by `styles/pattern/mzizi-events.css`. Its rules (what can be
chosen, how many, what it comes to) are in `mzizi-core`, which the page uses too. Pass `core_src`, the
address of `mzizi-core-events.wasm`, and run `setupCore` from the registry's `mzizi-core` for a card that answers without
going back to the server.

The buttons, fields and messages are drawn by three sheets: `mzizi-actions.css` (`toggle`, `toggle-group`, the chips of
`filter-bar`), `mzizi-forms.css` (`checkbox`, `switch`, `radio-group`, `select`, `textarea`, `rating`, both calendars and
`mzizi-create-listing`) and `mzizi-feedback.css` (`badge`, `progress`, `spinner`, both empty places, `mzizi-alert-banner`,
`mzizi-notification-item` and `sonner`). Load them beside `mzizi-theme.css`, which draws the buttons in them. Only `calendar`
and `sonner` have a script, and the calendar works without it.

A host that is not Rust asks for a part by name, with its props as JSON, and gets the same markup (`draw::draw`). The
registry's `mzizi-part` and `mzizi-part-react` do that for an Astro and a React page.

The four parts of a pay page are the same components as the Astro and React builds, and
`styles/pattern/mzizi-payment.css` draws them all. Money is integer minor units and an ISO 4217 code
(`components::money`), with no default currency or locale, and every word can be passed in:

```rust
use mzizi_roots::components::money::Currency;
use mzizi_roots::components::order_summary::{self, LineKind, OrderLine, RenderProps};

let usd = Currency::parse("USD").expect("three capital letters");
let html = order_summary::render(&RenderProps {
    title: Some("Your order".to_owned()),
    ..RenderProps::new(
        vec![
            OrderLine { label: "Ticket".to_owned(), amount_minor: 2000, ..OrderLine::default() },
            OrderLine {
                label: "Booking fee".to_owned(),
                amount_minor: 50,
                kind: LineKind::Fee,
                ..OrderLine::default()
            },
        ],
        2050,
        usd,
        "en-ZW",
    )
});
assert!(html.contains(r#"<data data-slot="money" data-currency="USD" value="20.50">US$20.50</data>"#));
```

Each component also exposes `node(&RenderProps) -> Node`, so a parent can compose its tree
without serialising it first.

## Install

```sh
cargo add mzizi-roots --no-default-features
```

The default features re-export the Dioxus components in the node crates (`ui`, `brand`, `shell`),
which still need Dioxus. Turn them off to take only the core:

```toml
[dependencies]
mzizi-roots = { version = "0.28", default-features = false }
```

## Tests

`tests/components.rs` holds the goldens for every component state and the rule that a component
writes no class of its own. `tests/contracts.rs` evaluates the registry contracts for these builds
with the shared evaluator in `mzizi-rs/contract-eval/`; the class clauses of a contract cannot hold
for an unstyled build, so they are dropped there and the no-class rule covers them.
`tests/money.rs` holds the money module to the case list the TypeScript suite runs, and the Astro
suite compares its payment, map and event parts with the goldens here.
`tests/markdown_parity.rs` holds the Markdown parser to the shared fixture the TypeScript suite runs.

## Links

- Source: <https://github.com/mzizi-dev/mzizi-registry>
- A component's Rust source: `https://api.mzizi.dev/v1/rs/<name>`
- The Roots design: [`docs/roots/RFC-roots.md`](https://github.com/mzizi-dev/mzizi-registry/blob/staging/docs/roots/RFC-roots.md)

Apache-2.0. Copyright 2026 Bundu Foundation.
