# mzizi-roots

**Mzizi Roots**, the UI side: the Rust components of the [Mzizi](https://mzizi.dev) registry and the
small runtime they run on. There is no UI framework underneath. A component is a function from its
props to an element tree, and the tree is written as HTML.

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

Every component module has two functions: `render(&Props) -> String`, and `node(&Props) -> Node` for
putting one inside another without writing it out first.

## Install

```sh
cargo add mzizi-roots
```

The default features are the whole design system as Mzizi draws it. Turn them off to take only the
parts you use:

```toml
[dependencies]
mzizi-roots = { version = "0.29", default-features = false, features = ["brand"] }
```

| Feature    | What it adds                                                                            | Default |
| ---------- | --------------------------------------------------------------------------------------- | ------- |
| (none)     | `node`, `event` and `components`: the element tree and the primitives                   | always  |
| `ui`       | the primitives under their older name, `mzizi_roots::ui`                                | yes     |
| `brand`    | the brand components, `mzizi_roots::brand`                                              | yes     |
| `shell`    | the app shell, `mzizi_roots::shell`, which brings `regex`                               | yes     |
| `tailwind` | the components' own Tailwind classes                                                    | yes     |
| `client`   | the browser side, `mzizi_roots::client`                                                 | no      |
| `contract` | holds any renderer's HTML to a component's contract, `mzizi_roots::contract`. For tests | no      |

## The parts

- **`node`**: the element tree. A `Node` is an element (a tag, its attributes in order, and its
  children), a text run, or a fragment. `render_to_string` writes a list of nodes as markup, and
  escapes every text node and every attribute value with the five decimal references
  (`&#38;` `&#60;` `&#62;` `&#34;` `&#39;`). It is the node shape of the Mzizi language's renderer
  (`compiler/src/render.rs` in `mzizi-dev/mzizi`), so a component written in Rust and one compiled
  from `.mz` produce the same tree.
- **`components`**: the primitives, and the parts that stand alone. alert, app-data-table,
  app-detail-panel, app-form-field, app-form-layout, app-money, app-notice,
  app-state-message (`state_message`), avatar, badge, button, calendar, card, chart, checkbox,
  device-code, docs-shell, empty, filter-bar, input, label, map-zoom, markdown-renderer,
  mzizi-alert-banner (`alert_banner`), mzizi-calendar, mzizi-chat-message (`chat_message`),
  mzizi-create-listing (`create_listing`), mzizi-empty-state (`empty_state`), mzizi-map-sheet
  (`map_sheet`), mzizi-notification-item (`notification_item`), mzizi-registration-card
  (`registration_card`), mzizi-timeline-scrubber (`timeline_scrubber`), mzizi-update-prompt
  (`update_prompt`), order-summary, invoice, payment-method-card,
  payment-method-picker, payment-receipt, payment-status, plan-picker, subscription-status,
  usage-meter, progress, radio-group, rating, safe-area-frame, select, separator, site-icon (Mzizi's own icon
  set), skeleton, sonner, spinner, status-badge, switch, textarea, theme-toggle, toggle and
  toggle-group. Also app-bar-chart (`bar_chart`), qr-code, stats-card, table and, without their
  `mzizi-`, avatar-stack, content-composer, group-card, leaderboard-row, listing-card, meta-tile, place-card, programme-item, review-card,
  rsvp-button, ticket-card and timeline.
  Navigation: app-shell, app-side-nav (`side_nav`), app-switcher,
  app-tab-nav (`tab_nav`), app-pagination (`pagination`), mzizi-header (`header`), mzizi-search-view
  (`search_view`) and tabs. Account: app-account-panel (`account_panel`), mzizi-profile-card,
  mzizi-profile-tabs, mzizi-profile-page-layout, mzizi-profile-parts, mzizi-badge-display,
  mzizi-verified-badge, mzizi-settings-group, mzizi-settings-row and settings-layout, each under its
  name without `mzizi-`. What can go wrong: mzizi-connection-notice (`connection_notice`) and
  mzizi-error-page (`error_page`).
- **`kit`**: what a part is put together from: a picture, a face, an icon with a fact, a button that sends a form, and
  a name that is the one link of a whole card. Use it before you write one.
- **`styles`**: the stylesheets that draw the components, the same files a React or Astro app gets, built
  with Lightning CSS. `styles::for_set("payments")` is one sheet for a whole set, and
  `styles::for_parts(&["map-zoom"])` for what you use. Serve it as `text/css`, or leave it out and bring
  your own look.
- **`brand`**: cover header, escalation card, gauge card, hero stat, stats row, success screen,
  suitability card and user card.
- **`shell`**: bottom nav, command palette, connectivity bar, deep-link handler, footer, mini-app
  runtime, notification centre, persistent player, route guard, theme provider, toast provider and
  update prompt. The header, the side
  menu and the app switcher are in `components`.

## With or without Tailwind

Every component carries the hooks a stylesheet keys off: `data-slot`, `data-variant`, `data-size`,
`data-state`, `data-loading` and ARIA. The contract is those hooks, and **Tailwind is not needed for
it**.

These also write Tailwind classes over Mzizi's CSS custom properties, the same classes as their React
builds, while the `tailwind` feature is on: input, label, skeleton,
every brand component and every shell component. An app with no Tailwind gets a plain rule for each of
those classes from `styles`. Turn the feature off and they write no class at all, so you can style them
from `tokens.css` with your own rules.

The others in `components` never write a class. Their look is a plain stylesheet built on the tokens: `button`
in `styles/pattern/mzizi-theme.css`, the pay page in `mzizi-payment.css`, what lies on a map
in `mzizi-map.css`, `docs-shell` in `docs-shell.css`, and the parts for events, places, selling, data and posts in
`mzizi-events.css`, `mzizi-cards.css` and `mzizi-data.css`, each over `mzizi-parts.css`.

What opens over a page (`dialog`, `sheet`, `drawer`, `action_sheet`, `popover`, `dropdown_menu`) is the
browser's own dialog or popover and needs no script; `styles/pattern/mzizi-overlays.css` draws them and
`tooltip`. Any button opens a dialog: give it the attributes of `dialog::opens(id)`.
`styles/pattern/mzizi-layout.css` draws `card`, `separator`, `lazy_section`, `cover_wash_header`,
`site_mineral_strip` and `app_brand_mark`, `mzizi-discover.css` the Discover parts, and `card-deck.css`
the `card_deck`, whose rules are `mzizi-core-layout.wasm`.

The parts of work and learning, of health and of what developers use are in `mzizi-work.css`, `mzizi-health.css`
and `mzizi-developer.css`, each over `mzizi-records.css`, which has their shared frame. Every one of them is a
form or a link where something can be done, so it works before any script runs, and every one has a version
for data that is on its way, is missing or failed. `site_section_header`, `site_breadcrumb`,
`discover_breadcrumb` and `site_social_icon` are in `mzizi-site.css`; `site_head_meta` and `discover_meta`
write what belongs in a page's `<head>`.

A host that is not Rust asks for a part by name, with its props as JSON, and gets the same markup
(`draw::draw`). The registry's `mzizi-part` and `mzizi-part-react` do that for an Astro and a React page.

A `class` you pass in is always written, last and as given.

## What a press means

A component has no closures in it. A control names its action in the markup (`data-on-click="dismiss"`,
and `data-arg` for which one), and the component's module says what that means:

```rust
use mzizi_roots::Event;
use mzizi_roots::shell::mzizi_toast_provider::Action;

let event = Event { action: "dismiss", arg: "saved", value: "" };
assert_eq!(Action::read(&event), Some(Action::Dismiss("saved".to_owned())));
```

The host decides where the event comes from: the browser client below, a form post, or a few lines of
your own script reading the same attributes.

## In the browser

With the `client` feature, an app is its state, how that state is drawn and what an event does to it.
`mount` takes over the markup the server wrote, listens at the root, and after an event changes only
what is drawn differently.

```rust
use mzizi_roots::client::App;
use mzizi_roots::shell::mzizi_toast_provider::{Action, MziziToastProviderProps, ToastItem, node};
use mzizi_roots::{Event, Node};

struct Toasts(Vec<ToastItem>);

impl App for Toasts {
    fn view(&self) -> Node {
        node(&MziziToastProviderProps::new(self.0.clone()))
    }

    fn update(&mut self, event: &Event<'_>) {
        if let Some(Action::Dismiss(id)) = Action::read(event) {
            self.0.retain(|toast| toast.id != id);
        }
    }
}
```

In a `wasm32-unknown-unknown` build, `mzizi_roots::client::mount(&element, Toasts(toasts))` starts it.
It is `web-sys` and nothing else.

## Hold your own build to a contract

Each component's `CONTRACT` says what its markup must carry, whatever language draws it. With the
`contract` feature, give the checker the HTML your own templates write:

```rust
use mzizi_roots::components::empty_state::CONTRACT;
use mzizi_roots::contract::{Case, Rendered};

let html = r#"<div data-slot="mzizi-empty-state">Nothing here</div>"#;
let case = Case {
    states: vec![("default", Rendered::from_html(html))],
    ..Case::new("mzizi-empty-state", CONTRACT)
};
for failure in case.failures() {
    println!("{failure}"); // what this markup still lacks
}
```

## Buttons, fields and messages

The buttons, fields and messages are drawn by three sheets: `mzizi-actions.css` (`toggle`, `toggle-group`, the chips of
`filter-bar`), `mzizi-forms.css` (`checkbox`, `switch`, `radio-group`, `select`, `textarea`, `rating`, both calendars,
`app-form-field`, `app-form-layout` and `mzizi-create-listing`) and `mzizi-feedback.css` (`badge`, `progress`, `spinner`, both empty places, `mzizi-alert-banner`,
`mzizi-notification-item` and `sonner`). With `tailwind` off, `mzizi-forms.css` draws `input` and `label` too, and
`mzizi-feedback.css` draws `skeleton`. `mzizi-shell.css` draws `app-notice` and `mzizi-update-prompt`. Load them beside
`mzizi-theme.css`, which draws the buttons in them. Only `calendar`
and `sonner` have a script, and the calendar works without it.

A host that is not Rust asks for a part by name, with its props as JSON, and gets the same markup (`draw::draw`). The
registry's `mzizi-part` and `mzizi-part-react` do that for an Astro and a React page.

## The pay page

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

## The ticket card

The ticket card of an event (`registration_card`) is drawn by `styles/pattern/mzizi-events.css`. Its rules (what can be
chosen, how many, what it comes to) are in `mzizi-core`, which the page uses too. Pass `core_src`, the
address of `mzizi-core-events.wasm`, and run `setupCore` from the registry's `mzizi-core` for a card that answers without
going back to the server.

A seating plan (`seating_plan`) is drawn by `styles/pattern/mzizi-seating.css`, with the rules in `mzizi-core-seating.wasm`.
It is a form of checkboxes, so it works with no script. Run `setupCore` and `setupSeating` (`seating-parts`) for the total,
the arrow keys and the whole hall at once.

## For a host that is not Rust

A host that is not Rust asks for a part by name, with its props as JSON, and gets the same markup (`draw::draw`). The
registry's `mzizi-part` and `mzizi-part-react` do that for an Astro and a React page.

## Moving from 0.29

`mzizi-ui`, `mzizi-brand`, `mzizi-shell` and `mzizi-docs` were Dioxus components up to 0.29. Their
markup is the same, state for state. What a caller changes:

| Before                                             | Now                                                                           |
| -------------------------------------------------- | ----------------------------------------------------------------------------- |
| `rsx! { MziziFooter { tagline: "…" } }`            | `mzizi_footer::node(&MziziFooterProps { … })`, or `render` for the HTML       |
| `on_dismiss: move \|_\| …`                         | `Action::read(&event)` gives `Action::Dismiss`; `mount` or your host sends it |
| an `Element` prop                                  | a `Node`                                                                      |
| a prop left out because its handler was not passed | a flag that says the control is there, such as `dismissible: true`            |
| `mzizi_ui::Badge { … }`                            | `mzizi_ui::badge::render(&badge::RenderProps { … })`                          |

## Tests

- `tests/drawn.rs` holds every component that moved to the markup it had before, in 109 states.
- `tests/components.rs` holds the goldens of the unstyled components and the rule that they write no
  class of their own.
- `tests/contracts.rs`, `tests/contracts_styled.rs` and `tests/brand.rs` evaluate the registry's
  contracts through `mzizi_roots::contract`.
- `tests/actions.rs` reads back every action the components name, and `tests/browser.rs` runs them in
  Chrome.
- `tests/money.rs` holds the money module to the case list the TypeScript suite runs, and the Astro
  suite compares its payment parts with the goldens here. `tests/markdown_parity.rs` holds the
  Markdown parser to the shared fixture the TypeScript suite runs.

## The source lives in the registry

Each component is authored as `components/registry/n<N>-<label>/<name>.rs`, beside the `.tsx` and
`.astro` builds of the same contract. `src/generated/` holds a committed copy, written by
`pnpm rust:generate`, because a published crate can only carry files under its own folder. Edit the
registry file; the copy is overwritten.

## Links

- Source: <https://github.com/mzizi-dev/mzizi-registry>
- A component's Rust source: `https://api.mzizi.dev/v1/rs/<name>`
- The Roots design: [`docs/roots/RFC-roots.md`](https://github.com/mzizi-dev/mzizi-registry/blob/main/docs/roots/RFC-roots.md)

Apache-2.0. Copyright 2026 Bundu Foundation.
