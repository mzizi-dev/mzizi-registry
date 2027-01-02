# mzizi-core

What is under a Mzizi component and is not drawing: its rules. A limit, a total, what may be chosen
next, what a screen reader should hear. Written once, in Rust, for the Rust, Astro, Swift and Kotlin
builds of the component.

It depends on nothing, and it knows nothing of a browser or of HTML. Plain data goes in; what to show,
and what the app should hear, comes out.

## One feature for each family

| Feature      | What is in it                                                                                                                                                                                                                                                                     |
| ------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `account`    | `account::person`: a name, its initials, who can see a profile, and the interests chosen. `account::theme`: the theme button. `account::interests`, `account::device`, `account::address` and `account::handover`: the shared list, device names, areas and a sign-in handed over |
| `data`       | `data::bars`: a bar chart. `data::days`: what is on, day by day                                                                                                                                                                                                                   |
| `events`     | `events::registration`: the ticket card (`mzizi-registration-card`). `events::rsvp`: an answer to an invitation                                                                                                                                                                   |
| `seating`    | `seating`: the seats of a hall, which can be picked and what they come to (`mzizi-seating-plan`)                                                                                                                                                                                  |
| `feedback`   | `feedback::toasts` (`sonner`), `feedback::notification` (`mzizi-notification-item`)                                                                                                                                                                                               |
| `forms`      | `forms::calendar` (`calendar`, `mzizi-calendar`), `forms::rating` (`rating`)                                                                                                                                                                                                      |
| `layout`     | `layout::deck`: a deck of cards to swipe through (`card-deck`)                                                                                                                                                                                                                    |
| `navigation` | `navigation::places`: the current place, groups, search. `navigation::pagination`: page numbers. `navigation::tabs`: where a key goes                                                                                                                                             |

`money`, `price`, `number` and `json` are always in.

## From Rust

```rust
use mzizi_core::events::registration::{Action, Price, Props, State, Tier, update, view};
use mzizi_core::money::{Currency, Money};

let usd = Currency::parse("USD").unwrap();
let props = Props::new(
    vec![Tier::new("general", "General", Price::Amount(Money::new(1500, usd)))],
    "en-US",
);
let state = State::start(&props, None, None);
let now = update(&props, &state, &Action::Add).state;
assert_eq!(view(&props, &now).total.unwrap().text, "$30.00");
```

## From anything else

`step(part, input)` takes and gives JSON. `mzizi-core-host` puts it behind a WebAssembly module for a
page and behind a C interface for Swift and Kotlin.

```json
{ "props": { "tiers": [], "currency": "USD" }, "state": null, "action": { "do": "add" } }
```

The answer is `{ "view": …, "state": …, "event": …, "say": … }`. The host keeps `state` and passes it
back. Wrong props answer `{ "error": "…" }`, in words for a developer.

## Adding a part

1. Write its contract in `contracts/`.
2. Add a module under its family with `Props`, `State`, `Action`, `view` and `update`, and its JSON.
   No `format!`, no `std` and no dependency: each costs a phone more than the rules do.
3. Put its cases in `__tests__/fixtures/core/<part>.cases.json`. Every host is held to them.
4. Run `pnpm core:build`. It fails where a family is heavier than it may be.

A part that only draws has nothing here.
