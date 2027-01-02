# Changelog

All notable changes to the Mzizi registry (`mzizi-dev/mzizi-registry`: the components, the design tokens, the doctrine, the Mzizi Roots crates and the `/api/v1` handlers that api.mzizi.dev serves) are documented here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the code version follows [Semantic Versioning](https://semver.org/). Under `## [Unreleased]`, each change is a `### <Kind> — <what changed> (<merge date>, #<PR>)` subsection, newest first, where Kind is Added, Changed, Deprecated, Removed, Fixed or Security. Breaking changes are marked **Breaking**. A release moves the Unreleased entries under `## [x.y.z] - YYYY-MM-DD`. The machine-readable release record that `/api/v1/changelog` serves is `content/changelog/releases.json`; this file is the human narrative.

**The rule (owner, 2026-09-30):** every pull request that changes behaviour, shipped content, an API response, a published package or crate, a default, a dependency or a documented fact adds its entry here, under `## [Unreleased]`, in the same pull request. The `changelog / entry required` check fails a pull request that doesn't. Pull requests that touch only `.github/`, lockfiles or lint config pass without one, and pure CI, lint or typo pull requests can carry the `no-changelog` label instead.

From 2026-10-04 releases follow the org versioning policy ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)): staging merges are patches, a release to `main` is the next minor above the highest tag, and a major is only released by hand. Versions released before then are not renumbered.

## [Unreleased]

### Added — a seating plan where a person picks their seats (2027-01-02, #963)

Refs #963. For an organizer who sells numbered seats: the hall as it stands, with its stage, its aisles, its entrance and its exits, and the seats a person can pick.

- **`mzizi-seating-plan`** is given a hall (areas, rows, blocks and doors) and which seats are taken, held or for a wheelchair. It says what was picked and what it comes to, in the currency of the country it is priced in. It draws 5,000 seats at most.
- **No seat is told from another by its color alone.** A free seat is an outline, one that was picked has a tick, one that is held has a broken outline and stripes, and one that is taken is filled.
- **On a phone the whole hall is shown first**, and a press goes closer, to seats of the size a finger needs. Nothing on the page moves when the script comes.
- **Every seat is a checkbox in a form**, so a person can pick and send with no script. With it, the arrow keys go from seat to seat, and each change is read out: "Row B, seat 7 picked. 1 seat, US$15.00".
- **Loading, empty and failed versions**, and one that only shows the hall, which the artifact viewer can hold. A hall that makes no sense is the failed version, and the page around it stands.
- **The app keeps the seats.** Holding one while somebody pays, taking the money and being sure nobody else has it are the app's. It checks every seat again when they are sent.
- One Rust build with a thin Astro file, held to the contract `ui/seating-plan` 1.0.0. The rules are `seating` in `mzizi-core`, sent to a browser as `mzizi-core-seating.wasm` (under 16 KB). An app loads `mzizi-seating.css` once.

### Added — an artifact viewer, and a diagram drawn from a list (2027-01-02, #963)

Refs #963. Something that was made in a chat can be opened beside it, looked at, kept and passed on.

- **`mzizi-artifact`** shows a document, code, a table, a picture, a file, a page, a chart, slides or a diagram, under one head with its name, its versions and what can be done with it. On a phone it has the whole screen, with the actions in a bar at its foot. On a desktop it is a panel beside the page. The app keeps the thing, says what may be done and owns every address.
- **What is in it is never trusted.** Text is text, and an address that runs a script is left out. A page somebody made is in a sandboxed frame with no origin: given as HTML it runs no script and can't ask anything of any site, and given by its address it runs its scripts only when the app says so.
- **It fails on its own.** What can't be drawn is the failed version, under its own name and with its versions and its way out. There is a version for loading, for still being made and for nothing in it.
- **`mzizi-diagram`** draws boxes and the lines between them from two lists, with no script and no library. Nobody says where a box stands. The same thing is under it in words, for a screen reader and for a phone. The layout is in `mzizi-core` (`data::flow`).
- **Slides can be presented**, one at a time over the whole screen, with the arrow keys. `artifact-parts` has that and the button that copies.
- **A short chart names every bar**, each under its own, on a phone too: `app-bar-chart`, contract 1.4.0, in all three of its builds. A longer one still shows the first, the middle and the last there.
- **A table drawn as cards on a phone** has no line for a cell with nothing in it.
- The viewer and the diagram are one Rust build each with a thin Astro file, held to the contracts `ui/artifact` and `ui/diagram` 1.0.0. The script of `mzizi-side-panel` moved to `setupSidePanels` in `shell-parts`, so that both use it. Nothing in it changed.

### Added — work, health, developer and page head parts, built once in Rust (2027-01-02)

Refs #978, #973. 49 parts that had only a React or an Astro build are written once in Rust, and Astro draws the new ones from that same build. The React versions stay as they are.

- **Site:** `site-head-meta`, `discover-meta`, `site-breadcrumb`, `discover-breadcrumb`, `site-section-header` and `site-social-icon`. A page drawn in Rust can now write its own title, description, sharing picture and structured data.
- **Work and learning:** `kanban-board`, `task-board`, `mzizi-task-item`, `mzizi-task-column`, `todo-item`, `time-tracker`, `note-card`, `note-editor`, `assignee-picker`, `mzizi-job-card`, `mzizi-application-tracker`, `mzizi-lesson-card`, `mzizi-phrase-card`, `job-board-page` and `learning-page`. A card on a board is moved by a press, so it works by keyboard and with no script. A wage is shown in its own currency, or in that of the `country` it is paid in; with neither, none is guessed.
- **Health:** `appointment-card`, `vitals-display`, `health-record-summary`, `medication-reminder`, `mzizi-health-dashboard`, `symptom-checker`, `telemedicine-widget` and `health-dashboard-page`. Nothing is claimed that the app did not give: a reading is called fine only where the app says so, and a record nobody asked about says "Not known" and never "None".
- **Developer:** `code-block`, `code-tabs`, `code-editor`, `api-key-display`, `api-usage-meter`, `audit-log-entry`, `deployment-status-card`, `endpoint-card`, `env-editor`, `feature-flag-toggle`, `json-viewer`, `log-viewer`, `node-status-card`, `schema-viewer`, `service-health-card`, `webhook-card`, `api-explorer-page`, `console-dashboard-page`, `infrastructure-page` and `logs-page`. A saved secret is never written back into the page, and a log is filtered with no script.
- **Each has its own failed, missing and loading version**, with words an app can change, and a list says so when it is empty.
- **Five stylesheets**, each an item to install: `mzizi-site-styles`, `mzizi-records-styles`, `mzizi-work-styles`, `mzizi-health-styles` and `mzizi-developer-styles`. A card is soft, with an edge only where the device asks for one. Nothing is under 45px to press on a phone, and nothing is squeezed at 320px.
- **`mzizi-core`** has the rules behind them in three features, `work`, `health` and `developer`: what a clock, a visit and a job application can do next, and how near a limit is.
- **`mzizi-roots`:** a node for structured data (`Node::Data`), and a contract is held to every element a part draws at its root, not only the first.
- **Fixed: a part brings every sheet it needs.** `styles::for_parts` gave a part its own sheet and not those of the parts it is made of, so an event card in a Rust app came without the look of its picture, its facts and its pills. The list is now read from what each part draws with.

### Added — a price is shown in its country's own currency, and Zimbabwe is US dollars (2027-01-02, #950)

Refs #569. An app no longer has to name a currency where it can name a country: `country="ZW"` shows US dollars, `"ZA"` rand, `"SG"` Singapore dollars and `"RW"` francs with no cents. The country also finishes a language that names none, so "en" in Zimbabwe reads US$12.50 and in South Africa R 12,50.

- **Every part that shows or takes money** has `country` beside `currency`, in React, Astro and Rust. Pass where it is priced: the country of the shop or the event, never of the reader.
- **One setting for an app that sells in one country:** `setAppCountry("ZW")` from `money`, once, where the app starts. It refuses a second country, because a server answers many readers at once.
- **An amount that has its own currency keeps it.** Nothing is converted or given another sign. With no currency and no country, a part still stops and says what is missing.
- **One list** of 255 countries and territories, in `money.ts` and `money.rs` (`currencyOf`, `Currency::of_country`), from Unicode's CLDR 49. Zimbabwe is set to US dollars there, and Lesotho to its loti.
- The Rust build writes Singapore's numbers as a browser does (`en-SG`).

The rule is `content/doctrine/genetic-code-conventions/provider-neutral-money.mdx`.

### Added — the parts for a plan and what is owed (2026-12-29, #950)

Refs #569. Five parts in Rust, Astro and React with one contract and one markup each, drawn by `mzizi-payment.css`. They are written once, in Rust, and Astro draws them from it. They take any currency and any provider: amounts are integers in the minor unit, and every word can be the app's own.

- `plan-picker`: which plan a person wants, as a group of radio buttons inside the app's own form. It works with no script, and none is chosen unless the app says so.
- `subscription-status`: on trial, active, a payment due, on hold, cancelled or ended, with the date that matters next. A plan nobody could check, or a state it does not know, reads as not confirmed and never as ended.
- `usage-meter`: how much of a limit is used, on the browser's own `<meter>`. It says in words when the limit is close, reached or passed. With no limit there is no bar.
- `invoice`: what is owed, to whom, for what and by when, with what is still to pay. It prints in black on white without its buttons.
- `payment-method-card` has a contract and Rust and Astro builds. Pass `label` and `detail` ("Ends in 4242"); there is no place for a whole number. An app that passes `brand`, `lastFour` and `expiry` gets the card it had before, now deprecated.

An app that has a copy of `mzizi-payment.css` installs it again before it uses these.

### Changed — **Breaking**: no part guesses a currency, a payment provider or a token (2026-12-29, #950)

Refs #569. Thirty-four older React parts fell back to US dollars, a platform token or a list of mobile money services when an app passed none, so a forgotten setting showed the wrong money. Now the app always says. An app that copied a part keeps its copy as it is until it installs the part again.

- **Pass `currency` or `country`** to `cart-item`, `currency-input`, `escrow-status`, `fare-calculator`, `invoice-row`, `mzizi-balance-display`, `mzizi-offer-card`, `mzizi-payment-summary`, `mzizi-product-card`, `mzizi-transaction-row`, `order-summary` (with the older `items`), `price-display`, `revenue-dashboard-widget`, `send-money-flow`, `split-bill` and `transaction-receipt`, and to `formatCurrency` from `mzizi-locale`, unless the app has said its own country.
- **Pass either when there is an amount** to `mzizi-job-card` (`salary`), `mzizi-listing-card`, `mzizi-registration-card`, `mzizi-rsvp-button` and `mzizi-ticket-card` (a price that is a number and not 0), `mzizi-route-planner` and `route-card` (`fare`), `payment-page` (`amount`), `subscription-gate` (`price`) and `vehicle-card` (`pricePerDay`). In the same way `token-row` needs `valueCurrency`, and `wallet-page` needs `valueCurrency` for a token's value unless the balance has a currency.
- A missing currency stops the render with an error that names the part and the prop, from `requireCurrency`, new in `money`. A free or already written price needs none.
- `currency-input`: `currencies` is required with `onCurrencyChange`. There is no built-in list.
- `mobile-money-selector`: `providers` is required and shown in the app's order; with none in the list it says so. The phone number's example comes from `phonePlaceholder`. A new page can use `payment-method-picker`, which needs no script.
- `wallet-card`: `tokenType` is replaced by `symbol`, `name` and `mineral`. `token-balance-card`: `symbol` is any text, and each balance takes its own `mineral` and `fiatCurrency`. Both need `fiatCurrency` with a fiat value, and draw in cobalt when no mineral is given.
- `gas-estimator`: `estimatedNhc` is `estimatedFee`, `isMitHolder` is `isStaticPrice`, and `feeUnit` is required.
- `mzizi-wallet-gate`: `requiredToken` is `{ label, description, color }` in the app's words, and `networks` names where to switch to.

### Fixed — an amount can be typed with cents (2026-12-29, #950)

Refs #956. `currency-input`, `send-money-flow` and `split-bill` dropped the dot as it was typed, so 12.50 became 1250. The field now keeps what was typed while it still stands for the amount, through `readAmount` and `amountText`, new in `money`. In `send-money-flow` an amount can also be cleared.

### Fixed — two prices always read as US dollars (2026-12-29, #950)

Refs #569. `mzizi-ticket-card` and the token values in `wallet-page` wrote `$` whatever the currency was. They now format in the currency they are given. `mzizi-ticket-card` also takes `locale`.

### Added — a Rust app gets the same styles as a React or Astro one (2027-01-01)

Refs #976, #708. `mzizi_roots::styles` carries the stylesheets that draw the crate's components, from the one source and the one Lightning CSS build: `styles::for_set("payments")` is the sheet for the whole set, `styles::for_parts(&["payment-status"])` for some parts, and `styles::sheet("tokens")` for the values alone. Until now a Rust app had to copy the files out of this repository. `styles::BARE` names the parts that no sheet draws yet. `pnpm rust:generate` writes them, and CI checks that they match. A component that writes Tailwind classes gets a plain rule for each of them, so it has its look in a Rust app with no Tailwind too.

### Added — whole sets by name, and every part brings its stylesheet (2027-01-01)

Refs #976. `mz add` can take a set: `shell`, `profile`, `chat`, `tasks`, `payments` or `events`. The sets are one file, `lib/sets.json`, and each is a registry item that lists its parts. They use the parts the registry already had.

- **A part now arrives with its look.** A part that carries no class names the stylesheet that draws it, and nothing installed it: `mz add mzizi-profile-card` gave a card with no style. Each of the 17 stylesheets in `styles/pattern/` is now an item (`mzizi-profile-styles` and so on), and the parts that name one depend on it, in React and in Astro. They install into `styles/mzizi/` and `src/styles/mzizi/`.
- **`mzizi-tailwind-styles`** is the same values with the utilities Tailwind needs, for a project that still uses it. `mz add` picks it, and only then.
- **An import in a comment is not a dependency.** `/v1/astro/ui-variants` asked for `@bundu/ui` because a comment showed how to import from it.
- **`docs-shell` is in the list.** It was on `main` in Rust with no entry, so `mz add docs-shell` could not find it (Refs #802).
- **`mzizi-updates`** is the registry's record of its own past, for `mz update`: a fingerprint of every version of every part since 4.0.1, each token's past values, the styles that are not allowed and the parts with a new name. `pnpm updates:generate` writes it from the release tags when a release is prepared, and CI checks that it knows the version in `package.json`.
- **No Tailwind needed in an app.** `mzizi-classes` is the style of every utility class a part uses, each a plain rule built with Lightning CSS. `mz add` writes the ones the installed parts use to `styles/mzizi/classes.css` when the app has no Tailwind. 26 of the 51 parts in the sets still carry classes, and arrived unstyled there. `lightningcss` is a development dependency now; it was already installed through Vite.
- **The shell's strip and accents draw without Tailwind.** `mzizi-shell.css` read the minerals by their Tailwind names, which `tokens.css` does not have. It reads `--mineral-*` now, and the old names where an app has only those. A test holds every sheet to names that exist.
- **`pnpm generate` needs one run after a token change.** It writes `styles/pattern/` first, and keeps `mzizi-updates` in step.
- **Tests hold the rule, not the look.** Fourteen checks named the exact class or colour a part had, so a change of look failed them. Each now checks what the look has to do: a lift or a thin edge, 14px or more, words in the colour made for their fill. No contrast, size or hit-area minimum changed.
- **The crates publish in an order that works.** `mzizi-roots` depends on `mzizi-resilience` now, and the list in `publish-crates.yml` had them the other way round, so that job stopped on `main`. A test holds the list to the Cargo.toml files on every pull request.
- **`pnpm registry:serve`** serves a checkout the way api.mzizi.dev does, so the CLI can be tested against a branch.

An app that installs one of these parts again gets one or more stylesheets with it.

### Added — a list of the Rust parts still to write in Mzizi (2027-01-01)

Refs #973. `pnpm mzizi:next` lists every Rust part that ends its opening comment with `//! Mzizi next, once the language has: …`, and what each waits for. `lib/mzizi-next.json` has the names a note may use, the row of the language's tracker for each, and the release of the language that brought it. A test holds every note to the one form. Nothing an app installs changes but that comment.

### Removed — the older copy of the beta site (2027-01-01)

Refs #985. `mzizi-rs/crates/mzizi-beta` is gone. beta.mzizi.dev is built from `beta/` in mzizi-site and never used this copy after it moved there. The crate was never published, so nothing an app installs changes.

### Changed — **Breaking for Rust callers:** every Rust component runs on Mzizi's own runtime, and no crate depends on Dioxus (2027-01-01, #957)

Refs #710. Refs #702.

The components of `mzizi-ui`, `mzizi-brand`, `mzizi-shell` and `mzizi-docs` were Dioxus components. They are now functions in `mzizi-roots`, which has no UI framework underneath, and they draw what they drew before: 109 states of the 31 components that moved are held to the markup Dioxus wrote for them, with the colours and edges `main` has given them since (#969, #979). Nothing changes for an app on React or Astro, or for one that already takes `mzizi-roots` without its default features.

What a Rust caller changes, for the crates after 0.29.0:

- **Drawing:** `mzizi_footer::render(&props)` gives the HTML and `mzizi_footer::node(&props)` an element to put inside another. There is no `rsx!`. A prop that took an `Element` takes a `mzizi_roots::Node`.
- **Events:** a handler prop is gone. A control names its action in the markup (`data-on-click`, `data-arg`) and the module's `Action::read` says what was meant. Where a control showed only when its handler was passed, a flag shows it, such as `dismissible: true`.
- **Crates:** `mzizi-ui`, `mzizi-brand` and `mzizi-shell` re-export `mzizi_roots::components`, `::brand` and `::shell`, so their module paths hold. New work can depend on `mzizi-roots` alone.

The README of `mzizi-roots` has the table of what to write instead. CI fails when any crate depends on Dioxus.

### Added — a Rust component answers in the browser (2027-01-01, #957)

Refs #710. With the `client` feature of `mzizi-roots`, an app is its state, how that state is drawn and what an event does to it. `mzizi_roots::client::mount` takes over the markup the server wrote, listens at its root, and after an event changes only what is drawn differently, so a field keeps its focus and what was typed. It uses `web-sys` and no framework, and `tests/browser.rs` runs it with the real components in Chrome.

### Added — Rust components without Tailwind, and a contract any build can be held to (2027-01-01, #957)

Refs #702.

- **No classes:** without the new `tailwind` feature of `mzizi-roots` (on by default) a component writes its attributes and no class, for a project that styles it from `tokens.css`. The README says which components write classes.
- **Contracts:** the checker the crates' own suites use is `mzizi_roots::contract`, behind the `contract` feature. Give it a component's `CONTRACT` and the HTML of any renderer, and `Case::failures` lists what that HTML breaks.

### Added — a part is built once, in Rust, and every app asks for it (2027-01-01, #978)

Refs #978, #973. The ticket card, `mzizi-registration-card`, is the first part with one build: Rust, Astro and React apps draw it with the same code, and a browser, Swift and Kotlin use the same rules.

- **`mzizi-core`**, a new crate: what can be chosen, how many, what it comes to, what the app and a screen reader should hear. Plain data in, plain data out, with no dependency, no browser and no HTML, in one feature for each family. `money` moved into it from `mzizi-roots`, which still has it as `components::money`.
- **`mzizi_roots::draw`** draws a part by its name, from props in JSON. `card` and `mzizi-registration-card` have it so far. `Node::Slot` is the place for content of the app's own; **breaking** for code that matches every `Node`.
- **`mzizi-part`** puts a part in an Astro page, and **`mzizi-part-react`** in a React one, slots included. They run where the page is drawn, and nothing of them goes to the browser. In React that is a server component: one marked "use client" can't draw a part yet.
- **`mzizi-registration-card`** is a plain form that works with no script. With `mzizi-core.ts` (or `mzizi-core-react`) the number steps, the total shows and each change is read out. The rules are 13 KB over the wire, fetched once the page is quiet, or at the first touch where the person saves data. Contract `ui/registration-card`, stylesheet `styles/pattern/mzizi-events.css`.
- A page with a Content-Security-Policy adds `'wasm-unsafe-eval'` to `script-src`. Without it the card stays the plain form.
- **`native/`**: one call each for Kotlin and Swift, held to the recorded answers that Rust and the browser give. The core compiles for an Android phone and an iPhone. Nothing has run on a phone yet, and there is no Compose or SwiftUI drawing: those come with the native set, after version 5.
- The card's React build is as it was, and keeps its own rules.
- `/v1/astro/{name}` serves an asset that a component imports as an address (`./assets/<file>?url`).
- `pnpm core:build` builds what a server draws with and what a page loads; `pnpm core:build:check` fails where either is stale or a family is too heavy.
- **Fixed, native controls in dark:** `floor.css` sets `color-scheme`, so the browser draws a radio button, a number field and a scroll bar for the theme the page is in. An empty radio button was a white disc in dark and looked chosen, in the payment methods too.
- A crate added after a version is tagged waits for the next version, so merging a new crate does not release it.

### Added — a Rust part with no look, and a stylesheet under the spacing floor, are found before a release (2027-01-01)

Refs #985. Two checks that ran only on beta.mzizi.dev, against a released registry, run here.

- **A look for every class-free Rust part.** `__tests__/pattern/rust-look.test.ts` fails when a Mzizi Roots component writes no class and no sheet in `styles/pattern/` names it. Seven have none yet, listed there by name: `badge`, `card`, `chart`, `markdown-renderer`, `progress`, `safe-area-frame` and `separator`. The list may only shrink.
- **`mz floor` over `styles/pattern/`**, in CI. Four lines of `mzizi-map.css` say why they need a negative margin. Nothing is drawn differently.

### Changed — eight nodes hold every part, and each part is where its job says (2027-01-01)

Refs #974. The owner (2027-01-01): "Families, fewer nodes", and of the families: "the family list is good". 285 of the 741 parts move to another node. **Nothing an app has installed changes:** every install name, install path, Rust crate and Python package is the same.

- **N2 holds general parts only.** A part made for one job or one brand, such as `order-summary` or `cart-item`, is in N3.
- **N6 holds whole pages only.** Parts that were kept there, such as `app-data-table` and `mzizi-search-field`, are in N2 or N3.
- **Resilience and assurance parts are in N5 and N8**, icons and shared helpers in N1, and the shell's own parts in N7.
- **N9, N10, N11 and N13 hold no parts.** `pnpm registry:catalog --node 13` still lists the ones it held, from `lib/retired-nodes.json`.
- `mzizi-resilience` and `mzizi-layout` left N1, where a part may hold its own colours, so they take theirs from the shared roles now.
- Tests in Rust and TypeScript find a part's file by its name.

### Added — the rules for a failed part are in Rust, and Rust has the boundary too (2027-01-01, #994)

Refs #472, #973, #978. What a failed part says, where trying again leads and when it may be drawn again was written in TypeScript only, and a Rust page had no way to hold a part that fails.

- **One set of rules.** `section_error` in the crate `mzizi-resilience` holds them, with the contract `lib/section-error` 1.0.0. The TypeScript `section-error` module follows the same test cases, `__tests__/fixtures/resilience/section-error.json`, so every build says the same and never loops.
- **`section-error-boundary` on Mzizi Roots** (contract 1.1.0): give `hold` the part's `Result` and the function that reports the error, and the rest of the page stays up. `hold_panic` holds a part that may panic, on a native server.
- **`breaker-set`, `deadline` and `last-good`** are in the component list, so `mz add` finds them. They were in the crate only. Nothing changes for an app that uses the crate.

### Added — every part shows a calm version of itself when something goes wrong (2027-01-02, #472)

Refs #472. 179 React parts got theirs, in all 22 families, and `pnpm versions:list` has no part left. A new part brings its own, or the check fails.

- **Failed and not found:** a part that waits for data takes `state` and `onRetry`, by the same names everywhere. What the app already knows stays: a figure keeps its label, a chat row its name, a page its title and its search.
- **Empty:** a list says what belongs there, with `emptyTitle` and `emptyMessage` for the app's own words.
- **One row doesn't take the list:** a conversation, a message, a comment or an item of `MziziListView` that can't be drawn leaves the others.
- **A page's parts are held one by one:** filters, charts and side lists of the 15 pages here each fail by themselves.
- **The safety gates stay shut:** a gate whose check failed says so and never draws what it guards.
- **Nothing is claimed that isn't known:** a failed task has no box to tick, a failed webhook no "inactive", a failed gauge no 0. `mzizi-platform-health` said "All Systems Operational" when it had no services to ask; it now says "Status Unavailable", as the Rust build does.
- **Money and bookings:** a payment, an order or a booking that isn't known to have gone through is never said to be sent or confirmed, and the page says to check before doing it again. With no way to pay, no tickets or no total there is no button to press. A `mzizi-verified-badge` that can't be worked out draws nothing.
- **With nothing to choose,** a menu, a mega menu, steps, a time slider and quick actions draw nothing, and the page around profile tabs and settings still draws.
- **In Rust too:** `payment-method-picker` says that there is no way to pay (`emptyMessage`), and `timeline-scrubber` and `profile-tabs` draw no empty bar.
- **Contracts:** `payment-method-picker`, `timeline-scrubber` and `profile-tabs` 1.1.0, `tab-nav` 1.2.0.
- **Fixed:** `virtual-list` broke React's rule on hooks when it went from loading to its rows, and then never measured its box. `mzizi-payment-mandate-card` could authorize a way to pay that was no longer there.
- **`section-error-boundary`:** `frame` is the box that a failed part keeps, with its class, its role and its name. `resetKey` can be all of a part's data: it counts as changed when what is in it is different. `onRetry` on `PageErrorBoundary` now reaches the app from one part among several too.
- **A small row stays small:** a place, a contact, a person, a doctor, a way to pay or a trip that fails keeps its name on one row beside Try again. `size="row"` on `section-error-boundary` does the same for a row with no name, such as a conversation, and says what failed.
- **No currency asked for when nothing is priced:** a fare or a payment that failed draws without one. A sum still needs its currency or its country.
- **Before you pay, order or book again:** the page says to check first in every step where it may have gone through.
- **`loading`, `state` and `onRetry`** on 12 lists that had none, such as `time-slot-picker`, `session-list` and `token-balance-card`: while it is loading, nothing says that the list is empty. Pass it where your list starts as `[]`.
- **Changed:** No part shows an `Error`'s own words any more, which can hold an address or a key: `MziziListView`, `MziziSection`, `error-boundary`, `SectionFallback` and the two older section boundaries did. A string your app gives is still shown. `MziziSection` draws the same calm card as every page, and now uses its `errorFallback`, which it took and never drew. Press Try again inside a card or a link, and the card or the link doesn't open.

### Added — a list of the parts that still lack an error or an empty version (2027-01-01, #994)

Refs #472. A part that waits for data, draws a list or holds something of the app's needs its own version for when that goes wrong. `pnpm versions:list <family>` says which parts lack one, by family, and a new part that lacks one fails the tests, so the list only gets shorter. `docs/error-versions.md` shows how to write each version.

- **`activity-feed`** and **`chart`** are the two finished examples: both take `label`, `state` and `onRetry`, and hold what is drawn in them. The feed also has an empty version. Every chart that hands `loading` to `ChartContainer` has its failed version now.

### Added — one part can fail and the page stays up (2027-01-01, #980)

Refs #472. A part that failed took its whole page with it: no shell, layout or page held its parts, and Astro had no boundary at all. Now every one of them does, with `section-error-boundary`.

- **The failed part says so in its own place**, on the soft card, in plain words: "Latest events couldn't load. The rest of the page still works." It has a button to try again. A thing that isn't there (an error with `status: 404`) has a not found version, and a part in a bar a small one. The error's own words are never shown.
- **Whoever runs the app hears about it.** Every failure is logged, and `onSectionError`, new in the `section-error` module, hands each one to the app's monitoring, the ones inside the shells included. `onSectionRetry` asks for the page's data again when a reader tries a part again: Next.js's `router.refresh()` goes there.
- **Astro has the boundary too** (`section-error-boundary.astro`, contract `app/section-error-boundary` 1.0.0, in Astro and React). On a page built ahead of time a failure stops the build, so the last good page stays up.
- **Held in 18 places:** `app-shell`, `discover-shell`, `mzizi-root-layout`, `mzizi-dashboard-layout`, `mzizi-header`, `mzizi-sidebar`, `mzizi-auth-layout`, `mzizi-detail-layout`, `mzizi-detail-page`, `mzizi-feed-page` (row by row), `mzizi-page`, `mzizi-create-page`, `mzizi-reading-page`, `mzizi-settings-page`, `mzizi-profile-page-layout`, `mzizi-tv-nav`, `mzizi-tv-settings` and `mzizi-mini-app-runtime`. Where a header or a menu fails there is still a way on: the top bar takes the place of the app's header, and the dashboard lists its places as plain links.
- **Trying again** keeps the keyboard where it was and says so when it fails again. Going to another page or another tab clears the failure. Next.js's `redirect()` and `notFound()` pass through.
- `Button` (`app/button` contract 1.1.0) takes `label`, its name for a screen reader where the words on it don't say enough.

`__tests__/components/one-part-fails.test.tsx` and `__tests__/astro/one-part-fails.test.ts` make one part fail in each place of each of them, and check that the rest is still there.

**Breaking:** `section-error-boundary` installs to `components/ui/`, like every other part (it was `components/`), and takes `EmptyState`'s look with no `className` of its own. An app that has it should install it again and delete the old file.

### Added — every item has a family, which says what it is for (2027-01-01, #975)

Refs #974. `lib/component-families.json` puts each of the 741 items in one of 22 families, such as commerce, chat or overlays, in three groups: building blocks, product parts and platform. `pnpm registry:catalog --family commerce` lists every part about money, whichever node it is in. A new item needs a line there: a test fails when one has no family, two families or no node. Names that open pull requests are about to add, such as `invoice`, `docs-shell` and `deadline`, have their family already, under `upcoming`. Nodes, install names, install paths and the API are unchanged.

### Changed — every component says to install with `mz add`, and the skills are 0.40.0 (2027-01-01)

Closes #970. Refs mzizi-dev/agent-tools#523.

- **Each component's `docs` text** ends with `npx @nyuchi/mzizi-cli add <name>`, which writes the Astro or React build that fits the project, or names the crate in a Rust one. It was the shadcn line, which writes the React build only. The base layer and the theme keep the shadcn line, because `mz` has no installer for them.
- **The bundled agent skills** are `@nyuchi/mzizi-skills` 0.40.0. They were 0.33.0, so `/v1/skills` was seven releases behind npm.
- No component's code changes.

### Changed — every part draws its edge, its hover and its shadow the same way (2027-01-01, #968)

Refs #968. Two screens built from the registry did not feel like one: a card had one of three edges, a row under a pointer vanished in dark, and shadows were typed by hand. No part is added or removed, and the only new props are `edge` and `tone` on `Card`. The header's coloured capsule, the hexagon cover, the underlined tabs and the mineral strip stay as they are.

- **One edge.** Where a line is drawn it is `ring-border`. 139 places drew `ring-foreground/10` or `/5`. A menu or panel that floats keeps the stronger one.
- **One hover.** A row or a quiet button takes a 6% tint of the text colour, and a part with its own fill takes `--secondary`. It was `--muted`, which in dark is under the page: 1.05:1 on the page, and a dark hole in a card. The tint is 1.1:1 or more on every layer, in both themes, in the parts and in `styles/pattern/`.
- **Buttons stand up in dark.** 64 quiet buttons and chosen tabs were filled with `--muted`, a black hole in a dark card. They take `--secondary`.
- **Cards do not lift or zoom.** Under a pointer a card gets its hairline. 28 grew a shadow and 12 zoomed.
- **Shadows.** `--elevation-sm` to `-2xl` are soft ink (6% to 18%, were 15% to 40% black), and dark has its own deeper set, so what floats still shows there. Seven recipes in `styles/pattern/` read the tokens now. Three were made from `--foreground`, which drew a pale glow in dark (the button on the profile cover was one).
- **A card is soft by default** (owner, 2027-01-01: "the softer card is the default the usual card"). Every card, in React, Astro and Rust and in the shared stylesheets, drops its line for one slight lift, the new `--elevation-soft` (`shadow-soft`). `Card` names its edges: `edge="lift"` (the default), `"line"` (a hairline all the way round) or `"line-lift"` (both), and `tone="cobalt"`, or any of the 21 families, colours the whole hairline where a card has to be told apart (`ui/card` contract 1.1.0).
- **Layers are automatic** (owner, 2027-01-01: "a lot of our build was struggling to identify and set the different layers in place when needed to and as a default"). The stylesheet paints the page, and each part knows its own layer. A card in a card, in a menu or in a dark dialog steps up by itself, at any depth, with a 7% tint of the text colour. 14 parts that float sat on the card's layer and moved to their own: menus, palettes, prompts and toasts to `popover`, dialogs and sheets to `background`, or `overlay` in dark. The rule and its table are in `design-system/README.md`.
- **A quiet button is told from any card** (owner, 2027-01-01: "the card and button are the same color", "Accessibility wins everytime"). `Button` with `variant="secondary"` has a 3:1 edge, and its fill is 1.25:1 or more from the page, a card, a menu, a dialog and a card in any of them. `--secondary` is `#dbdad7` in light and `#373532` in dark (were `#e5e4e1` and `#2e2c29`). On a nested layer, a field's, a checkbox's and a button's edge are measured from that layer.
- **Every part answers the device's own settings.** More contrast or less transparency turns the lift into a 3:1 hairline, more contrast also strengthens every line and sets quiet text in the body colour, forced colours draw an outline where a ring or a lift would vanish, and less motion stops everything but a spinner. They are media queries in the token layer, so an app gets them with the stylesheet. No browser reports bold text, and Safari does not report reduced transparency.
- **No side edges** (owner, 2027-01-01: "a banned style in Mzizi"). 20 parts had one: event, featured, job, commute, phrase, reminder and error cards, two skeletons, toasts, the event block, the pick list, quotes in three parts, threaded replies, the changelog, the route planner and the current item in the side menu. The colour is a dot, an icon or a tint now, and a quote sits on `--muted`. The side menu's current item is filled, with its icon in the brand colour (`app/side-nav` contract 1.2.0). `EventBlock` mixed its tint with `${color}15`, which is no colour for a `var()`, so it had none.
- **Mzizi's own icons** replace emoji and typed marks in 54 parts. A mark that carried meaning alone has words for a screen reader.
- **The Bundu floor.** Body and caption text in 35 more places has a line height of 1.5, and 25 cards that were padded 12px have 14px.
- **Settings rows.** The line between two rows starts where the words do, and a name sits close to the line under it.
- **Breaking (Rust, `mzizi-roots`, below 1.0 so in a minor):** `card::RenderProps` gains `edge` and `tone`, so a literal that lists every field must end in `..RenderProps::default()`.
- **Rust:** the same classes, and `type_dot_class` for a toast. `type_style_class` is deprecated: every toast has the same edge.

`__tests__/calm-surfaces.test.ts` holds each rule. An app that keeps its own copy of the tokens sees the new shadows when it refreshes it, and needs `--elevation-md` and `-lg` for the shared stylesheets.

### Changed — every part takes its colours from the shared roles (2027-01-01, #973)

Refs #973 (owner, 2027-01-01: "Surface colors etc primary colors apply to every component", "Accessibility wins everytime"). A part that kept a colour of its own did not change with the app's colour, the theme or the device's contrast setting. About 400 React, Astro and Rust files move; no part is added or removed.

- **One setting recolours an app.** The main action, the chosen item, the unread mark and today's date are `--primary`. 50 parts filled them with a mineral or a colour spelled out by hand, so Approve, Take, Send and Start stayed green or blue in every product.
- **A state has one pill:** `status-success-container` with its own text, and so on for warning, information, danger and premium. The pairs are measured at Lc 73 or more. `StatusBadge` reads `status-stable`, `-beta`, `-alpha` and `-deprecated`.
- **No private fallback.** 1,000 uses of `var(--name, #hex)` are the name alone. 25 names did not exist (`--severity-*`, `--connection-*`, `--health-*`, `--crypto-*`, `--moderation-*`, `--notification-*`), so those parts always painted the fallback, in light and dark alike. The reader's toolbar and a detail page without a cover had colours a browser can't read, and have them now.
- **Text that could not be read.** White text on mint in the connection bar, dark text on dark blue in the alert banner's button, black text on dark red in the offline banner, and the brand's colour on its own tint (3.7:1 in light for some brands). Each now reads 4.5:1 or more.
- **Charts** read `--chart-1` to `--chart-5`.
- **One backdrop.** Dialogs, sheets, drawers, alerts and the command palette sit over `--scrim`, softer than the 80% black four of them used.
- **Three more side edges removed:** the pinned message, the section header (a dot now) and the sample profile's cover. A note card's colour is its whole edge, not a stripe on top.
- **Still a palette colour, on purpose:** charts and transport lines, badge rarities, star ratings (gold), a card's `tone`, photo and video controls, QR codes, the swatches a person picks from and other companies' marks. `__tests__/shared-colours.test.ts` lists each with its reason and refuses a new one.
- **Breaking:** these parts have no colour without the Mzizi stylesheet, so take the stylesheet first, then the part again. A product that set only `--brand-accent` sets `--primary` too: the header, menus, main buttons and feeds read `--primary` now.
- **Breaking (Rust):** `ConnectionState::colour` is `tone` and returns classes, and `AlertSeverity::surface` is gone; `text` is new.

### Changed — no black holes in dark, and the lists in a profile read as one card (2027-01-01, #973)

Refs #973 (owner, 2027-01-01: "the calm in light and dark").

- **`--muted` steps up in dark.** It was near black (`#050504`), darker than the page, so initials, a photo still loading, a skill chip and a progress track looked like holes cut in a card. It is a quiet fill now: `#2D2B27`, and 9% of the text colour over the card, menu or dialog it lies on, in both themes. Light looks as it did, and a tile in a card in a card can be seen there too.
- **A row of choices in one box** (tabs, the segmented control) keeps its trough in dark: `--input`, with the chosen one on `--card` in light and `--secondary` in dark.
- **Profile and settings:** the lists of devices, organizations and apps draw the line between rows as a settings group does, a chip that isn't chosen has no fill of its own, and the theme choice no longer has a second margin in a group, and on a small phone a name keeps its line beside the pencil.
- **The number beside a place in the side menu** is in the middle of its row.

### Changed — app families share one colour, and shared parts wear one everywhere (2027-01-01, [#973](https://github.com/mzizi-dev/mzizi-registry/issues/973))

Owner decisions, 2027-01-01. Big brands keep their colour, most apps wear the brand above them, and Mukoko's own apps come in five app families that each share one colour, a close shade per app.

- **`ecosystem` rows** gain `parent`, `colourFrom` (`own` or `parent`), `appFamily` and `shade`, and `appFamilies` names each family's colour and its one job. Jobs, Calendar and Artifacts join the list.
- **Changed colours:** Circles `terracotta` (was tanzanite with a terracotta accent), Campfire `ember`, Wallet `savanna`, Transport `gold` towards `savanna`, Planner `protea`, Lingo `storm`, Novels `indigo`, Bytes `cobalt` towards `dusk`, Weather `river`, Health `fern`. Kweli, Places and Pulse wear Mukoko's tanzanite, and Kweli's mark and icons follow. Mukoko Events, News, Bushtrade and every Nyuchi and Bundu brand stay as they were.
- **Every row has a `data-brand` block.** Four apps wear a mix of two families, served as `--shade-transport`, `--shade-bytes`, `--shade-calendar` and `--shade-artifacts` and held to the same contrast bars as the palette.
- **New role `shared`** (with `shared-foreground`), a readable hematite, and `data-shared-part`: tasks, projects and chat look the same inside every app.
- **The experimental seven are in full use**, not only for newsroom work.

### Changed — category chips take an icon and the app's colour, and the Discover hero takes a side (2027-01-01, #978)

Refs #978, #973. BushTrade and Mukoko Events had built what these two lacked. It is back in Mzizi, and both parts have a Rust build now.

- **`discover-category-chip` and `discover-category-chips`** (contracts 2.0.0): `icon`, a glyph before the name; `countLabel`, which reads "12 events" aloud where the eye sees 12; and the chosen chip is filled with the app's own colour, `--primary`. A row with no chip renders nothing, so there is never an empty landmark.
- **`discover-hero`** (contract 2.0.0): `aside`, one thing to look at beside the words on a laptop and under them on a phone; `title-end`, a menu inside the heading; `after-title`, what that menu opens.
- **Rust:** `mzizi_roots::components::{discover_category_chip, discover_category_chips, discover_hero}`, held to the Astro build in every state.
- **`styles/pattern/mzizi-discover.css`** draws all three builds.

**Breaking:** these parts carry no class any more. An app that installs one again loads `mzizi-discover.css` once, in its global stylesheet. A `linkComponent` must pass on every attribute it is given, because the look is keyed on `data-slot`.

### Added — the rest of Discover has a Rust build (2027-01-01, #978)

Refs #978, #973. Owner, 2027-01-01: one build for each part, in Rust, until the Mzizi language can build it.

- **`discover-card`, `discover-search`, `discover-section`, `discover-result-grid`, `discover-meta-list`, `discover-detail-hero` and `discover-detail-actions`** are in `mzizi_roots::components`, held to the contract that the React and Astro builds keep. They need no script. The two older builds are as they were.
- **`styles/pattern/mzizi-discover.css`** draws them in a layer, so an app's own class always wins over it.
- **The Rust contract test reads more of a contract:** selector lists, `~`, `+`, `:is()`, `:not()`, `:first-child`, `:last-child`, `:nth-child()`, `[a^=]`, `[a*=]` and `[a$=]`. A state that draws nothing must say so in a check.

### Changed — what is in a dialog, a card or a deck can fail, and the rest stays (2027-01-01, #978)

Refs #978, #973. Owner, 2027-01-01: "components can fail but the app, or layer underneath ... can't fail because of one small thing". In the React builds:

- **`dialog`, `sheet`, `drawer` and `popover`** hold what is in them, and can still be closed. `label` says what it is called: "Your invite couldn't load".
- **`card`, `lazy-section` and `mzizi-cover-wash-header`** take `label`, `state` (`"failed"` or `"missing"`) and `onRetry`.
- **`card-deck`** holds each card by itself. **`mzizi-action-sheet`** says so where there is nothing to do.

### Added — dialogs, menus, the card deck and the rest of Layout, Overlays and Site have a Rust build (2027-01-01, #978)

Refs #978, #973. Owner, 2027-01-01: one build for each part, in Rust, until the Mzizi language can build it. Each of these is drawn by the same code in a Rust, an Astro and a React app.

- **Over the page:** `dialog`, `sheet`, `drawer`, `mzizi-action-sheet`, `popover` and `dropdown-menu` are the browser's own dialog and popover, and need no script. Escape closes them, the focus comes back, and a browser that can't open a real modal opens the same box as a popover. `tooltip` is shown by the stylesheet, and Escape puts it away where the page runs `setupCore`.
- **On the page:** `card-deck` takes a swipe, two buttons and the arrow keys. Until its rules are there it is a row that scrolls, and nothing moves when they come. The rules are in `mzizi-core` (feature `layout`, 7 KB over the wire). `lazy-section` leaves the work to the browser. `mzizi-cover-wash-header` puts its words on their own dark ground, so they can be read on any picture, and on none. `site-mineral-strip` and `app-brand-mark` stand beside their Astro and React builds.
- **Two stylesheets:** `styles/pattern/mzizi-overlays.css`, and `styles/pattern/mzizi-layout.css`, which gives the Rust `card` and `separator` their look too. A card is soft and has no line. One goes all the way round where it is asked for by name, or where the device asks for more contrast. In a dialog, a sheet or a menu, a card, a quiet fill and a button step up from the box by themselves.
- **Every Discover part, and all of these, can be asked for by name** with `mzizi_roots::draw`. An Astro page uses a file of a few lines with no markup of its own.
- **`mzizi-core.ts`** reads two more attributes, for any part: `data-key`, a key that presses a button, and `data-on-swipe`. Somebody on the keyboard stays with the part when what they were on goes out of reach.
- **For a console:** `app-page-header` and `app-quick-search` have a Rust build too.
- **The width goes to the content, on every screen:** at 320px the words in a card have 244px or more, and at 390px 314px or more. A card's words start 14px in, a dialog and a sheet reach nearer to the edge, the cards behind a deck stand in the page's own edge, and a picture beside words is smaller. They take more room from 640px. A long button label wraps, so nothing scrolls sideways at 390px with text at 200%.

### Added — the buttons, fields and messages of version 5, each built once in Rust (2027-01-01, #983)

Refs #983, #978, #974, #973. The Actions, Forms and Feedback families: 27 parts have one Rust build that a Rust, an Astro and a React app draw with the same code, and `badge` can now be asked for the same way. Each has a contract, a light and a dark look, and a loading, an empty or a failed version where it can need one. The React builds are as they were, but for the words and the colour of `app-state-message`.

- **Actions:** `button`, `toggle`, `toggle-group` and `theme-toggle`.
- **Forms:** `input`, `label`, `checkbox`, `switch`, `radio-group`, `select`, `textarea`, `rating`, `filter-bar`, `calendar`, `mzizi-calendar` and `mzizi-create-listing`. Each is the browser's own control in a form, so it works with no script. An error is in words, tied to its control, and never in colour alone.
- **Feedback:** `skeleton`, `spinner`, `progress`, `empty`, `mzizi-empty-state`, `mzizi-alert-banner`, `mzizi-notification-item`, `sonner`, `app-notice`, `app-state-message` and `mzizi-update-prompt`.
- **The words get the width, on every screen.** At 320 pixels a banner's words have 258 and a notification's 183; a button goes under the words, at full width, when it leaves them less than 200. A month uses the card's edges. With text at twice its size nothing scrolls sideways at 390: pictures go over the words, and the days grow as far as seven columns have room. Running text stops at 42rem.
- **When something didn't load:** `app-state-message` has a Rust build and a new `missing` state, for a thing that isn't there. Its first words are "This couldn't load" and "This isn't here", and it is a calm card, no longer red.
- **Two parts do more with a script.** `calendar` turns its month in place and keeps the day that was chosen; without the script the server turns it. `sonner` shows a message when the app says `tell("toasts", { do: "show", kind: "success", value: "Saved" })`. One goes by itself, waits while a person is on it, and stays where something went wrong or it holds a button.
- **Their rules are in `mzizi-core`:** `forms` (one set of date rules for both calendars, and how full each star is, in tenths) and `feedback` (which messages are shown and when each goes, and the picture, tone and initials of a notification). `mzizi_core::date` is a day and a month with no clock and no time zone: the app says what today is. Every word is passed in, so each part reads in any language.
- **Three stylesheets** in `styles/pattern/`: `mzizi-actions.css`, `mzizi-forms.css` and `mzizi-feedback.css`. They read the shared roles only, no part has a line on one side, and a part that brings classes of its own, as the React ones do, is left alone. `badge` and `progress` have a look now and leave the list of parts without one.
- **Changed:** `app-notice` is a soft card with no line round it, and its button is the app's main colour.
- `mzizi-core.ts` can be told things by the app (`tell`), and runs a clock for a part that asks for one. A button that the rules answered no longer sends the form as well.
- `mzizi_roots::node` has `el`, which writes an element as it reads, and `draw::Given` reads lists, counts and groups of words.
- `pnpm core:build` marks each family with the digest of its own source, so a change to one family no longer makes the others out of date.
- **Breaking, Rust:** `progress` takes a reading and a name (`value`, `max`, `label`, `text`) in place of a percentage, and is the browser's own progress bar. `mzizi-alert-banner` and `mzizi-empty-state` moved from `brand` to `components`, and `mzizi-update-prompt` from `shell` (which still has its name); each is unstyled and takes the props in its contract, every word among them, so the props it had are gone.

### Added — the Navigation and Account families, each part built once in Rust (2027-01-01, #988)

Refs #988, #978, #973.

- **Twenty parts have a Rust build**, drawn by `mzizi_roots::draw` for a Rust, an Astro or a server-drawn React page: app-shell, app-side-nav, app-switcher, app-tab-nav, app-pagination, mzizi-header, mzizi-search-view, tabs, app-account-panel, mzizi-profile-card, mzizi-profile-tabs, mzizi-profile-page-layout, mzizi-profile-parts, mzizi-badge-display, mzizi-verified-badge, mzizi-settings-group, mzizi-settings-row, settings-layout, mzizi-connection-notice and mzizi-error-page. Each draws its empty and its failed state too. The Astro file of a part that had none is a thin one that asks for the Rust part. The React builds stay.
- **The phone menu and the foot of an app have a build with no class**, for a page that is not Rust too: `mzizi-bottom-nav` and `mzizi-footer` are drawn by `mzizi_roots::draw` from the contracts `app/bottom-nav` 1.4.0 and `app/footer` 1.0.0, which is new. `mzizi-footer` has an Astro file, a thin one that asks for the Rust part. Every text of the foot is a prop, and the languages, the theme button, a notice and the credits each have a slot. The sheets `mzizi-shell.css` and `mzizi-navigation.css` have their look. The two that carry classes stay as they were.
- **Their rules are in `mzizi-core`**, with no browser and no HTML in them: `navigation` (the current place, the search of a menu, page numbers, tabs, addresses, the apps), `account` (names and initials, who can see a profile, the theme, trust marks, every word a page shows) and `resilience` (the connection, and what to say about a fault). `app-nav.ts` and `mzizi-identity.ts` answer the same questions the same way (`__tests__/fixtures/core/`), so the two cannot drift apart.
- **`mzizi-navigation.css`**, a new pattern sheet for the app switcher, page numbers, tabs and search. The profile, shell and sidebar sheets have the rest.
- **Contracts** for app-switcher, badge-display, profile-parts, search-view, settings-layout and tabs. A `min_height` clause reads a class-free build's height from its sheet.
- **`shell-parts`**, the one script behind the header, the side menu and the connection notice of an Astro page.
- **Changed for Rust callers:** `Node::Slot` holds a `String`, so a part can name a slot after its own data, such as a tab.

### Fixed — the words keep their room on a phone (2027-01-01, #988)

Refs #988.

- **Side menu:** a long name takes two lines. It was cut after one, and before that it pushed the counts and the arrows off the side.
- **Devices and settings rows:** a button or a value goes under the words when they would have less than 200px.
- **A row of tabs** stays one row where its names don't fit: `app-tab-nav`, the tabs of Profile and Settings, `tabs`, and the sections of `settings-layout` on a phone. `setupTabRows` in `shell-parts` lets it scroll in its own box, never the page. Only the side that holds more fades, over a name partly in view, and the chosen tab and the one with the keyboard's focus stand clear of the fade. The row wraps, with no fade, without that script, where the device asks for more contrast, its own colours or less motion, where the text is at 175% or more, beside a name so long that no other can be partly in view, and where a browser can't tell which side has more.
- **The offline notice** no longer lies on the foot of the page: while it shows, the page ends above it.
- **`mzizi-header`:** an icon with `wide` is left out under 48rem. Give it to an action that a phone has as the round button beside its menu, and the app's name keeps one line.
- **Badges** are rows in one card, not a card for each inside another.
- **Names in a list** are semibold everywhere: devices, organizations, settings, apps and results, as badges were.
- **One failed version:** badges, devices and organizations that did not load say so the way a failed search does.
- **The chosen tab** stands above its track in dark too.
- **The list of apps** has the colours the brands have: News cobalt, Weather river, Kweli tanzanite, Lingo storm and BushTrade gold.
- **Page numbers** stay on one line: in a narrow place the numbers that Previous and Next already open are left out.
- **`app-shell`:** a menu left open while a tablet turns no longer pushes the page into the menu's column. In the icon rail, what an app marks with `data-rail` at the foot stays, such as a theme button. The foot of the page has its look with no Tailwind.
- **`app-account-panel`:** the app's own links are rows, each 45px high.
- **`mzizi-profile-card`:** Sign in is the card's main button again in the Rust build.

### Changed — chat messages are body size, and the message box is one row until you type (2027-01-01, #973)

- **Messages:** `mzizi-message-bubble`, `chat-bubble` and `message-thread` draw their words at body size (17px on touch, 15px on a desktop; it was 14px). A long link wraps inside its message, and a message may take 85% of the width.
- **The time under a message** is in the full muted colour. It was at half strength, under 4.5:1.
- **A received `chat-bubble`** is a card with a soft lift, as `mzizi-message-bubble` is, so it shows on a light page.
- **`mzizi-message-box`** is one row while nothing is typed. With a microphone in `end`, the send button shows once there is something to send, so the words keep their room on a 320px phone. Attachments and notes keep the two rows.
- **`cn()` keeps Mzizi's own text sizes.** `text-body`, `text-body-sm`, `text-caption` and the heading sizes were removed when a text colour came after them in one call, so the words took the size around them. It touched `react-tabs`, `react-tooltip`, `app-data-table`, `app-tier-status` and `discover-card`, and any app that passes one of these sizes with a colour.

### Added — seventeen parts for events, places, selling, data, posts and people are built once, in Rust (2027-01-01, #978)

Refs #978, #973. Astro and React server pages draw these with the same Rust a Rust app uses, and none of them needs a script: `mzizi-rsvp-button`, `mzizi-ticket-card`, `mzizi-programme-item`, `mzizi-place-card`, `mzizi-listing-card`, `mzizi-group-card`, `mzizi-review-card`, `mzizi-content-composer`, `mzizi-leaderboard-row`, `mzizi-timeline`, `stats-card`, `table`, `qr-code`, `app-bar-chart`, `avatar`, `mzizi-avatar-stack` and `mzizi-meta-tile`.

- **Sixteen contracts** in `contracts/ui/`, and `app/bar-chart` 1.3.0 names its Rust build. Each of the sixteen has an `.astro` file that only asks the Rust for its markup. The React builds, and the Astro build of the bar chart, are as they were.
- **Words keep their width.** What stands at the end of a row goes under the words before it would squeeze them, a card answers to its own width and not the window's, and on a small phone a picture stands beside the first two lines only. A name wraps, and is cut after two lines only where the card links to its page. A table of more than three columns becomes one card for each row where the columns have no room.
- **A price is always an amount in minor units and a currency**, written for the reader's language. There is no default currency.
- **Three stylesheets** in `styles/pattern/`: `mzizi-parts.css` (what the others share), `mzizi-cards.css` and `mzizi-data.css`. `mzizi-events.css` has the event parts.
- **`mzizi-core`** has `number` (a decimal held exactly, so 20.1 is 20.1), `price`, `events::rsvp`, and a `data` feature with the rules of a bar chart and of the days of a timeline.
- **`mzizi_roots::kit`** is what these parts share: a picture, a face, an icon with a fact, a name that is the card's one link. `qr-code` draws the same squares as `qr-code.ts`.
- **The number of people is written once.** `mzizi-avatar-stack` and `mzizi-group-card` draw no `99+` beside a total that is written out.
- **A picture that does not load leaves the letters of the name.** They lie under it in `avatar`, with no script, and the dot on an avatar always has words.
- **Breaking, in Rust:** `avatar`, `mzizi-avatar-stack` and `mzizi-meta-tile` write no class and no inline style now, and take the props their contracts name. `avatar_variants` and the avatar's `image`, `fallback`, `badge` and `group_count` are gone: `avatar::node` draws the first three from `name`, `src` and `status`, and `avatar::group` the last. The stack and the tile moved from `mzizi_roots::brand::mzizi_avatar_stack` and `mzizi_meta_tile` to `mzizi_roots::components::avatar_stack` and `meta_tile`, which `brand` still re-exports, and the tile has no `tint`.
- `mzizi-roots` always brings the `qrcode` encoder now, which has no dependency of its own.

### Changed — eleven older Astro parts are drawn by their Rust builds, and a button that is off can be read (2027-01-01, #978)

Refs #978, #973. Owner, 2027-01-01: one build for each part. No app in the organisation installs the Astro build of these eleven: `device-code`, `map-zoom`, `markdown-renderer`, `mzizi-map-sheet`, `mzizi-timeline-scrubber`, `order-summary`, `payment-method-picker`, `payment-receipt`, `payment-status`, `safe-area-frame` and `status-badge`. Each `.astro` file now only asks the Rust for its markup, and the three that change as you look (the device code, the map sheet and the time slider) keep their own small script. The React builds are as they were.

- **Load their stylesheets once** in the app's global stylesheet: `mzizi-device-code.css`, `mzizi-markdown.css`, `mzizi-parts.css` (`status-badge` and `safe-area-frame`), `mzizi-payment.css` and `mzizi-map.css`. These eleven carry no class any more.
- **A button that is off can be read.** "No places left" was the whole button at half strength. It is now ordinary words on a quiet grey, in light and dark.
- **`status-badge` reads as a word** (contract 2.0.0, in React too): "Stable" and "Deprecated" in ordinary letters, not in capitals, and with no line through the last.
- **A picture that does not load leaves an icon**, on the cards for a place, something for sale, a circle and a day. A small face shows one letter, so it is not cut.
- **On a 320px phone** the map's time slider gives the time a row of its own, and a table in somebody's writing wraps its words.
- **`markdown-renderer`:** a code block and a wide table can be reached and scrolled from the keyboard, in React too.
- **An amount in Astro** is written for English, Shona and Ndebele readers. Any other language shows the code and spaces, as in `EUR 1 234.50`, where the browser's own rules were used before.
- **Breaking, in Rust:** `device_code::RenderProps::new` takes the time now, its own QR code is gone for `qr_code`, and `status_badge_variants` and `STATUS_BADGE_STATUSES` are gone. `device_code` no longer needs the `ui` feature, which is empty and stays so that nothing that names it breaks.

### Changed — the page header, a menu's rows, the event card and the search box read better on a phone (2027-01-01, #978)

Found by looking at the pictures of these families.

- **A page's title and its action share one line.** The button sat above the title, beside the trail, and "View docs" sat beside the title. In Rust the trail comes first, then the title with its action, the words, and the link to the documentation, and the keyboard goes in that order.
- **A menu's words start on one line.** A row with no icon keeps the place of one when another row has it, in `dropdown-menu` and `mzizi-action-sheet`.
- **An event card has no empty band.** The place follows the date, and the spare room in a row of cards is at the bottom.
- **The search box keeps the whole line on a phone.** The button is an icon at the end of the field, with its words for a screen reader. From 40rem it is a button with words, as before.

### Added — the account logic the Mukoko apps share is six parts (2027-01-01, #998)

Refs #998, #973, #988, #960. Three apps kept the same files each. Now one part is updated and the apps take it, without a release of a whole app.

- **`shared-interests`**: the 40 interests and 55 activities, with the ids and names every app uses.
- **`use-picks`**: picks made before sign-in join the account once, and a pick shows as chosen only once it is saved. A press before the list was read no longer hides the rest of it, or replaces what the device had.
- **`device-info`**: "Safari on iOS" from a user agent, which is never kept. A browser that says "Microsoft" is no longer called a Chromebook.
- **`address-areas`**: a map is asked for the area of a home or work address, and never told which house it is. Numbers in every script stay behind.
- **`use-tab-address`**: the tab and the open section of a page in its address, with any router or none.
- **`server-account-handover`**: an app tells an account site who is signed in, so nobody signs in twice. The browser carries a code sealed for one app and one minute, never a token. The answer names the app (`iss`, RFC 9207).
- **The `account` feature of `mzizi-core`** has the same rules in Rust. Both are held to the same files in `__tests__/fixtures/account/`. They are functions for a Rust app and not parts, so `step` has no name for them. What a page downloads does not grow.

### Changed — one hero with three looks, and it says when something is missing (2027-01-02, #973)

Refs #973. Owner, 2027-01-02: the hero depends on the app, and all three looks stay. `discover-hero` (contract 2.1.0) and `discover-detail-hero` (contract 1.2.0) take `look` in Rust, Astro and React: `words` first on a panel of the app's colour (the default), `side` by side with a small picture, a date or an icon, and the picture as a `cover`. `design-system/README.md` says when to use which. Weather keeps its own.

- **The two soft stains of colour behind a Discover page are gone.** The page has its own background, and the words stand on a tint of the app's colour. The line under the hero is gone too.
- **No picture, no gap.** Without `image` or `media` every look is the words, and nothing is drawn in place of a picture that an app doesn't have. A picture that never comes leaves a quiet panel of the app's colour.
- **`discover-hero` takes a picture** (`image`, `imageAlt`, `media`), which it did not before.
- **`discover-detail-hero` has the versions it lacked:** `loading` keeps the heading and the room of the picture, and `state` ("failed" or "missing") says in the heading that the item couldn't be read or isn't there. `title` is not needed for those, and an item with no name is one that is missing, so a page always has a heading.
- **What an app puts in `media` and `aside` is held** in React and Astro: if it fails, the name, the search and the actions stay up.
- **Words get the width.** The layout follows the hero's own width and not the window's, and on the smallest phone a long name is drawn a step smaller, so it is not broken in the middle of a word.
- **Load `mzizi-discover.css` once** for `discover-detail-hero` too. Its Astro and React builds carry no class any more.
- **Breaking, in Rust:** the `RenderProps` of both have new fields (`..RenderProps::default()` takes them), and the eyebrow and the title stand in a `discover-hero-head` or `detail-hero-head` of their own.

### Added — four parts of a console have a Rust build (2027-01-02, #401)

Refs #401. All four keep their names and their contracts, and a Rust, an Astro and a React app can ask for them by name. They are plain links and forms, and need no script.

- **`app-form-field`** (contract 1.4.0): a question with its control, its hint and its error, for all seven controls. Two new words in every build: `requiredLabel`, which was always "(required)", and `empty`, which a select or a group says where there is nothing to choose from.
- **`app-form-layout`** (contract 1.2.0): a form in a soft card. Two fields stand beside each other where each has 17.5rem, at any size of text, and one under the other on a phone, where the buttons share the width. `errorTitle` is the words above the error.
- **`app-data-table`** (contract 1.3.0): rows with their cells, a person's picture, a status and what can be done with each. A row becomes a card where its columns have no room, by the room the table has and not the size of the screen, so a table in a narrow column folds too. A screen reader still hears a table. In every build, one menu of a row is open at a time, and it is out of the way when the keyboard goes on to the next row.
- **`app-detail-panel`** (contract 1.1.0): one record in a soft card. Each name stands beside its value, or above it where there is less room. The full record can be reached and scrolled from the keyboard, in every build.
- **New in every build of both:** `loading`, `state` with `label` and `retryHref`, and `emptyTitle` with `emptyMessage`. With nothing to show, while it is on its way and when it didn't come, the part keeps its name and its frame and says so, where it drew an empty frame before. `words` holds the few words that are not the app's data. An app that copied the React or Astro build gets `app-state-message` and `section-error` with it when it installs it again.
- **`section-error`** has `insteadOf`, which gives those words to a part that draws a list or a record. `mzizi_roots::kit::Instead` is the same in Rust.
- **`styles/pattern/mzizi-forms.css`** draws the form parts, and `mzizi-data.css` the table and the panel. In a form, what is read only has a quiet fill and words at full strength.

## [4.87.0] - 2027-01-01

Releases the changes merged since 4.86.0 as the next minor (nyuchi/.github#80).

### Security — `ws` and `js-yaml` move past five known flaws (2027-01-01, #966)

Refs #967. The overrides hold `ws` at 8.23.4 or later and `js-yaml` at 4.3.3 or later. Both come in through development tools (`wrangler` and `markdownlint-cli2`), so nothing that is deployed changes.

### Fixed — an amount can be typed with cents (2027-01-01, #966)

Closes #956. `currency-input`, `send-money-flow` and `split-bill` dropped the decimal point as it was typed, so 12.50 became 1250. The field now keeps what was typed while it still stands for the amount, through `readAmount` and `amountText`, new in `money`. In `send-money-flow` an amount can also be cleared.

These parts are copied into an app when it installs them, so an app that has one should install it again. Each of them now installs `lib/money.ts` too. A comma as the decimal sign (`12,50`) is still dropped, as before.

## [4.86.0] - 2026-12-30

Releases the changes merged since 4.85.0 as the next minor (nyuchi/.github#80). Includes Mzizi Roots 0.29.0, the shared task row description and attention markers, and the accumulated resilience, navigation, map and security improvements below.

### Added — reusable task row descriptions and attention markers (2026-12-30)

Refs #959. The shared Astro and React task item contract accepts an optional task description and an app-owned attention signal (unread or needs attention) with a localized reason. A project-scoped Mzizi primary token colours the marker. Task state and progress remain app-owned; no executor, persistence or permission behaviour is introduced.

### Changed — check registry Mzizi components with released CLI 0.19.0 (2026-12-30)

Refs mzizi-dev/mzizi-cli#41. Use the current signed, published CLI for the registry language and contract checks instead of 0.18.0. The component files and contracts are unchanged.

### Security — update the ESLint minimatch dependency (2026-12-30, #962)

Raise the existing minimatch override to 11.0.31 to resolve [GHSA-p9q2-3w37-w9wr](https://github.com/advisories/GHSA-p9q2-3w37-w9wr). No audit exceptions or component changes.

### Changed — Mzizi Roots crates 0.29.0

Release the framework-free Rust ChatMessage implementation from #958 through crates.io, including its contract and escaping tests. The registry remains the canonical source; consumers can adopt the published crate instead of copying it. Refs #959.

### Added — framework-free Rust chat messages (2026-12-30, #958)

Refs #959. `mzizi-roots::components::chat_message` renders the existing chat message contract without Dioxus, with explicit receipts, escaped text, and host-provided attachments and actions. The same Mzizi styling hooks serve human and AI conversations. Unknown receipts stay absent, and the app owns permissions and delivery state.

### Added — `mzizi-error-page` and `mzizi-connection-notice`: what an app shows when something fails (2026-12-29, #953)

Refs #472. No resilience component had an Astro build, so a site on Astro wrote its own. Both are in Astro and React with one contract each (`app/error-page` and `app/connection-notice` 1.0.0), carry no class, and are drawn by the new `styles/pattern/mzizi-status.css`.

- **`mzizi-error-page`:** 403, 404, 500, 503 and offline, each in plain words that say what to do next, with a link to try again and one to the start page. It needs no script, so an app can save it on the device. It never claims that someone has been told of the fault.
- **`mzizi-connection-notice`:** a line at the foot of the screen, above the phone menu. It says when the connection drops and when it is back, or what the app itself knows: this is a saved copy, or changes wait to be sent. It covers no control, and a person can close it.
- **`mzizi-status-words`:** the words of both, in one place.

The older `error-page` and `offline-banner` do not change.

### Changed — text on the dark tanzanite and sodalite containers holds the reading floor (2026-12-29, #955)

Closes #312, which had this left. `onContainerDark` is `#E3C2E8` for tanzanite (was `#E1BEE7`, APCA Lc 73.3) and `#C7CCEA` for sodalite (was `#C5CAE9`, Lc 73.9). Both now hold Lc 75, the floor for body text, on their own container. They are the values that the premium, documented and licensed badges already had, so those three take the family's token again and don't change. Light does not change.

### Added — what lies on a map: round zoom buttons, a time slider and a sheet (2026-12-29, #951)

Closes #946 and #488. Each comes in Astro, React and Rust from one contract, carries no class, and is drawn by a new sheet, `styles/pattern/mzizi-map.css`, that an app loads once.

- **`map-zoom`** (`MapZoomControls`): two round buttons in one upright pill, 42px on touch in a 45px tap area. Each turns off at the end of its range.
- **`mzizi-timeline-scrubber`** (`TimelineScrubber`): play and pause, one step earlier or later, and the browser's own slider. The app gives each step its words, in the time of the place the map shows, so it never shows the viewer's clock. The time is read out while it is paused, and not while it plays.
- **`mzizi-map-sheet`** (`MapSheet`): what the map shows, its unit and its scale, the layers to choose from, the app's own rows and the map's credit. The scale and the credit stay in view when it is closed. It goes in `map-page`'s `bottomSheet`.
- **`map-parts`**: the types they share, and `setupTimelines` and `setupMapSheets`, the script of the Astro and Rust builds.
- **A recipe for MapLibre** in the same sheet draws `NavigationControl` and its other buttons the same way, for a map that can't mount a component.
- **`map-view`** draws `map-zoom` in place of two square 32px buttons that did nothing, and takes `onZoomIn`, `onZoomOut`, `canZoomIn`, `canZoomOut` and `zoomLabels`. An app that uses it loads `mzizi-map.css`.

### Fixed — a round icon button is round on touch again (2026-12-29, #951)

Closes #947. `styles/pattern/floor.css` gave every button a drawn minimum of `--target-floor`, 45px on touch, so a 42px icon button was drawn 42 by 45: an oval. The drawn minimum is now the smallest standard control, 42px on touch and 28px on a desktop, and the tap area keeps its 45px round it. An app that copies `floor.css` gets this when it refreshes its copy.

`mzizi-css --check` also prints what a stale file should hold.

### Changed — the `.mz` files are checked with the released `mz` (2026-12-29, #952)

Refs mzizi-dev/mzizi-cli#3.

The **Mzizi components** CI job installs `@nyuchi/mzizi-cli` at the version in `scripts/mz-pin` (0.18.0) and runs its `mz check` and `mz contract`. It built an older copy of the command from the language repository, which no longer has one. All 12 files check clean and their 37 contract clauses hold, as before. `pnpm mz:check` reads the same command: `scripts/check-mz.mjs` says how to install it.

### Changed — quieter text holds 7:1 on a tinted band in light (2026-12-29, #949)

Refs mzizi-dev/mzizi-site#109.

`--text-secondary`, and `--muted-foreground` with it, is `#494847` in light (was `#504F4E`). It held the floor on the page and on a card, and measured 6.4:1 on `--secondary`, the band a section heading and its lead stand on. Dark does not change. An app that darkens the lead itself can take its own rule out.

### Added — each colour family carries its text pair in the palette (2026-12-29, #949)

Refs mzizi-dev/mzizi-api#80.

`textLight` and `textDark` are fields of every family in `lib/tokens/palette.generated.ts`, written by `pnpm tokens:sync` from the function that writes `--{mineral,heritage,exp}-<name>-text`, and a test holds the two equal. The API served the pair by calling a build script and reading the stylesheet with a pattern.

### Fixed — the README and AGENTS say what is on disk (2026-12-29, #949)

Closes #583. They say why `registry.json` lists one file for each item while the Astro, Rust and Mzizi builds sit beside it, which `.rs` files have no React build, and how the `.mz` files here arrive and are checked. The README links the latest release where it named an old version.

### Security — a breadcrumb's name can no longer close its data block (2026-12-29)

Refs #471.

- **Fixed, `site-breadcrumb` (Astro):** the trail is also written as search-engine data in a `<script>` element, and a crumb whose name held `</script>` could close that element and put its own markup on the page. `<` is now escaped, as the React build already did. An app that shows names people typed in a breadcrumb should take this version.
- **Fixed, `discover-meta` (Astro and React):** a string passed as `jsonLd` is escaped the same way as an object. Its contract already said so.
- **Changed, contract `site/breadcrumb`:** a new state holds markup in a name, and a check that it stays text.
- **Fixed, the Rust crates' lockfile:** `serde_json` is 1.0.157 (was 1.0.151), clearing RUSTSEC-2026-0649, -0650 and -0659. `hono` 4.13.28 clears a low one in the tooling.
- **Changed:** the five other places that write HTML directly carry a note saying why each is safe, so a scan stops at new ones only.
- **Added:** a pull request can no longer add a package with a known high or critical flaw, and security checks at commit time: `.pre-commit-config.yaml` calls the hooks that all Mzizi repos share. The Husky hook runs them when `pre-commit` is on the machine. They stop a secret or a new Semgrep finding before it is committed.

## [4.85.0] - 2026-12-29

Releases the changes merged since 4.84.0 as the next minor (nyuchi/.github#80), with the Rust crates 0.28.0. In dark, each layer has its own step, so cards, buttons and menus stand apart. On a phone the page's edge is 21px clear on both sides, and the coloured strip takes its own room beside it.

### Changed — cards, buttons, menus and fields stand apart from what is under them (2026-12-29, #944)

Closes #943. In dark, a card was 1.04:1 from the page, and an outline button, an app field and `@bundu/ui`'s popover had the card's own colour. The ladder (`base`, `surface`, `container`, `overlay`, `raised`) keeps its values. The roles now take steps a person can tell apart, 1.1:1 or more:

- **`--card` and `--sidebar`:** `container` in dark, and white in light, as `@bundu/ui` has always drawn it.
- **`--popover`:** `raised` in dark. In light it is `surface` (was `overlay`), a step from the white card, so that its quieter text holds the floor.
- **`--secondary`, `--sidebar-accent` and the neutral status container:** `raised` in dark. Light stays `container`.
- **`--muted`:** `surface` in light (was `#FAF9F5`, 1.05:1 on the white card), so a chosen tab or a chip still shows. Dark does not change.
- **`--border`:** `#393734` in dark (was `#2A2927`), so a line still shows on a menu.
- **`--text-secondary`:** `#D3D3D1` in dark (was `#CCCCCA`). **`--text-tertiary`:** `#BABAB8` in dark (was `#B3B3B1`). Both hold their floor on a card and a menu too. Light does not change.
- **Outline buttons and app fields** have their own fill and the 3:1 `--border-control` edge, in React, Astro and Rust. No size changes.
- **Menu rows** tint with the text colour under a pointer, which shows on every fill. The confirm dialog's backdrop is `--scrim`: it was a tint of the text colour, which lit up the page in dark.
- **`styles/globals.css`** (the `mzizi-tokens` theme): `--popover` and `--secondary` stand apart from `--card`.

An app that installs `mzizi-tokens-globals` or `styles/pattern/tokens.css` gets this when it refreshes its copy. An app that sets `--card`, `--popover` or `--secondary` itself keeps its own. These roles are values now and not aliases, so changing `--surface` or `--container` no longer moves them.

`__tests__/tokens-surface-layers.test.ts` holds every pair, and the contrast gate now measures text and status colours on a card.

### Changed — a phone's page edge is 21px clear on both sides, beside the strip (2026-12-29, #944)

Closes #948.

- **`--space-page-x`:** 21px (7 x 3), was 17px. The tablet, desktop and wide steps stay at 28, 35 and 42.
- **`site-mineral-strip`** (contract 1.1.0): under 48rem the page starts after the strip. `body` takes 6px on the left and sets `--strip-room`, which a bar fixed to the screen adds itself. The strip used to lie over the first 6px of the edge, so the left side had 11px clear and the right side 17px. An app that already makes room for this strip takes its own rule out. A strip in an open drawer takes no room from the page.
- **One token for the edge.** `mzizi-header`, `mzizi-footer`, `app-shell`'s page and footer, `mzizi-bottom-nav`, the page templates and the app sheets (`mzizi-shell.css`, `mzizi-sidebar.css`) read `--space-page-x` on a phone, where they had 16, 17, 18 or 20px by hand. It stays at 21px when the text is made larger. The phone menu keeps 8px on a screen under 360px. In `mzizi-sidebar.css` the page takes the tablet step (28px) from 48rem, as the header does.

## [4.84.0] - 2026-12-29

Releases the changes merged since 4.83.0 as the next minor (nyuchi/.github#80). An app's side menu opens and closes from one button, follows a swipe, and can take a quarter of a desktop. Two new parts: choosing an icon and a colour, and copying text from the page.

### Added — the side menu that moves the page aside: one button, a swipe to close, a quarter of a desktop (2026-12-29, #945)

Refs #913.

- `app-shell` 1.5.0, `drawer="slide"`: the drawer takes 85% of a phone, at least 3.5rem of the page stays in view with the menu button on it, and that one button opens and closes it. The second close button at the foot is gone. A swipe to the left closes it and follows the finger; a short, slow swipe springs back. `drawer="over"` is unchanged.
- `sidebarWidth="quarter"` gives the sidebar a quarter of the screen from 64rem, between 16.25rem and 30rem. The icon rail is the same.
- The `sidebar-actions` slot (`sidebarActions` in React) puts a small button beside the workspace. `mzizi-search-field` 1.1.0 takes `reveal` for it: a round button until it is used, with no script.
- `mzizi-header` 1.2.0 (Astro) takes `drawer`: with `"slide"` its button is named by `navLabel` alone, because it closes the menu too.
- `mzizi-sidebar` takes `nested="fold"`: a button beside a place shows and hides its own pages, and the place that holds the page being shown starts open. `mzizi-dashboard-layout` passes it on. Without it every page is listed, as before.
- `app-nav` exports `closeOnSwipe` for an app with its own drawer.

### Added — `mzizi-icon-picker`: choosing the icon and colour of a channel or a project (2026-12-29, #945)

Refs #910. Contract `app/icon-picker` 1.0.0, in Astro and React. Two sets of radio buttons post the ids of `project-icons` with their form, and the chosen icon shows in the chosen colour with no script.

### Added — `mzizi-copy-button`, and a group of checkboxes in `app-form-field` (2026-12-29, #945)

Refs mzizi-dev/bundu-sdk#40.

- `mzizi-copy-button`, contract `app/copy-button` 1.0.0, in Astro and React: copies the text of an element that the page shows, says so in words, and selects the text where the browser refuses. It stays hidden until its script runs.
- `app-form-field` 1.3.0: `as="checkbox-group"` with `options` and `values`. A choice in a checkbox or radio group can carry a `hint`, and `columns` sets a group in two or three columns.

### Added — the API description lists `GET /v1/brand/marks/{file}` (2026-12-29, #945)

Refs #903. An email or a store page needs the address of a picture. The API serves each brand's mark as a PNG file, such as `mukoko-light.png`, once it moves to this release.

### Changed — the count of a view in `app-tab-nav` is read with its name (2026-12-29, #945)

`app-tab-nav` 1.1.0. "Invited, 3" in place of "Invited3" in some screen readers.

### Added — `mzizi-dashboard-layout` passes on the app's own link component (2026-12-29, #942)

Refs #903. It takes `linkAs` and gives it to the header, the sidebar and the phone menu, which take it since 4.83.0. An app that uses the whole layout can now change pages with no full load.

### Added — the API description lists `GET /v1/engineering-constraints` (2026-12-29, #942)

Refs mzizi-dev/mzizi-api#161. The API serves the seven engineering constraints; `openapi.yaml` describes the answer.

## [4.83.0] - 2026-12-29

Releases the changes merged since 4.82.0 as the next minor (nyuchi/.github#80). The React shell takes an app's own link component, and five older faults are fixed. The Mzizi Roots crates move to 0.27.0.

### Added — the React shell takes the app's own link component, and the sidebar shows a locked place (2026-12-29, #941)

Refs #903.

- `mzizi-header`, `mzizi-sidebar` and `mzizi-bottom-nav` take `linkAs`, as `mzizi-footer` does: pass Next.js's `Link`, so that a page change needs no full load. Without it they draw a plain `<a>`, with the same markup as before. A header section marked `external` stays a plain link.
- `mzizi-sidebar`: an item takes `locked`, the reason in a few words, as in `app-side-nav`. The row shows its name, the reason and a padlock. It is no link and carries no address, Tab reaches it, and a screen reader reads the reason. The app's server still has to refuse the page.

### Added — `mzizi-discovery`: article dates, theme colour, icons, manifest and blog posts (2026-12-29, #941)

Refs #707.

- `SeoConfig` takes `published_time`, `modified_time`, `theme_colors`, `icons` and `manifest`. All are optional, and without them the head is the same as before, byte for byte.
- `blog_posting(...)` builds a `BlogPosting` for JSON-LD.
- `SeoConfig` and `Metadata` have public fields, so a struct literal that lists every field and does not end in `..Default::default()` needs it now.

### Fixed — a chat no longer says a message was read when nobody said so (2026-12-29, #941)

Refs #910.

- `mzizi-message-bubble`: with no `deliveryStatus` it shows no delivery mark. It used to show "read". An app that relied on that must now pass `deliveryStatus="read"`.
- `mzizi-conversation-row`: the unread count shows when there is no message preview too.

### Fixed — `mzizi-settings-page` follows the section it is given, and can leave the main landmark to the shell (2026-12-29, #941)

Refs #866.

- It follows `activeSection` when it changes. It used to read it once.
- Inside a shell that draws the page's `<main>`, pass `landmark={false}`, so that the page has one main landmark. The default is as before. The landmark is now named by `title`.
- A section button is at least 45px tall on touch (`min-h-touch-min`), in place of 48px. The notes no longer say that it is an accordion on a phone, which it never was.

### Fixed — the N4 and N5 pages say what ships in Rust (2026-12-29, #941)

Refs #706. N4 (safety) has no Rust yet, and its page no longer says that it does. N5 (resilience) said that no Rust ships; the crate `mzizi-resilience` does, and its state is now `shipped`. The TypeScript primitives are not rewritten to it yet.

### Changed — `mzizi-resilience` fills the gaps found in a Cloudflare Worker (2026-12-29, #941)

Refs #711, #472. The crate is still below 1.0, so this ships in a minor. **Breaking** for code that does one of these:

- **Builds or reads `ConfigError` as text.** It is now an enum with one variant per rule, such as `ConfigError::Window`. `err.0` and `ConfigError("...")` no longer compile. Match on the variant, or use `to_string()`, whose words are the same.
- **Builds `AllFailed { stages }` or matches it without `..`.** It now also holds why each stage failed. Compare `err.stages` instead.
- **Relies on a half-open probe holding its place for ever.** After the cooldown, a probe that has not reported gives up its place and the next call becomes the probe. If your calls can take longer than the cooldown, set a longer time with `Breaker::with_probe_timeout`.

A build that denies warnings may also stop on an ignored `Permit` or `Admission`: both are now `#[must_use]`.

Added:

- `chain::Chain`, a fallback chain that takes one result at a time, so a stage can be a fetch you await. `run` works as before, and `run_with` turns each error into a reason.
- `chain::Reason`: `BreakerOpen`, `Timeout`, `Rejected`, `Failed` or `Empty`. `AllFailed` gives one per stage, for the first eight, and never any error text.
- `breaker_set::BreakerSet`, one breaker per dependency up to a maximum, with a documented way to keep it in a Worker that leaks nothing. A full set refuses a new key and never forgets an open circuit.
- `last_good::LastGood`, a bounded store for the last good answer. It cannot store "not found", because then anyone could push out the real answers by asking for made-up URLs.
- `Deadline::child` and `Deadline::min`, for a smaller budget inside a request's budget.
- Contracts `lib/breaker-set` and `lib/last-good`. The breaker, fallback chain and deadline contracts are at 1.1.0.

### Fixed — the registry says where the Rust resilience code is (2026-12-29, #941)

- `mzizi-rs/crate-for-node.json` maps `n5-resilience` to `mzizi-resilience`, not `mzizi-data`. No N5 item has a `.rs` file yet, so no API answer changes.
- `mzizi-resilience`, `circuit-breaker`, `retry`, `bulkhead`, `rate-limiter` and `fallback-chain` name the crate in their descriptions. `mzizi-resilience` said that no Rust crate existed, and so did the N5 doctrine page.

### Fixed — `mz floor` finds nothing in the pattern stylesheets again (2026-12-29, #939)

- The chat, page, shell and workspace styles say why nine lines go under a spacing or leading floor on purpose, such as an icon-only button or a heading. No value changed, so nothing looks different (#938).

## [4.82.0] - 2026-12-29

Releases the changes merged since 4.81.0 as the next minor (nyuchi/.github#80). The Mzizi Roots crates stay at 0.26.0.

### Added — `app-notice`, one thing a person still has to do (2026-12-29, #910)

- A row for the top of an app, such as "Complete your profile": a picture, a title, one line, and one link or button. It has no close button and is not an alert, and it waits on the page with `hidden` until the app has something to say.
- Astro and React builds with the same markup and no class, contract `app/notice`, drawn by `styles/pattern/mzizi-shell.css`.

### Security — the lowest `dompurify` the registry accepts is 3.5.0 (2026-12-29, #910)

- The stated minimum was 3.4.17, which has two known faults. The installed version was already 3.5.1.

## [4.81.0] - 2026-12-29

Releases the changes merged since 4.80.0 as the next minor (nyuchi/.github#80). A pay page or a ticket checkout takes its order summary, ways to pay, payment status and receipt from here. The Mzizi Roots crates move to 0.26.0.

### Added — browse across nodes by purpose, source and contract (2026-12-29, #912)

Run `pnpm registry:catalog --purpose pricing` or `pnpm registry:catalog --source astro --contract app/update-prompt`. Combine these with `--node 7` or `--collection shell`. With no filters the command returns every registered item. Purpose labels are curated and partial. A source file indicates implementation availability, while contracts are listed separately. Routing, installation, extension preference and node numbers are unchanged.

### Added — the parts of a pay page, for Rust, Astro and React (2026-12-29, #933)

Refs #569, #932. A pay page or an event ticket checkout takes these from here instead of drawing its own. All three builds have the same markup, held to one contract each.

- `order-summary`: what a person pays for, line by line (items, fees, tax, discounts), and the total, in one currency. It takes `lines` and `totalMinor` in minor units, with `currency` and `locale`. In React the older `items` and `total` still work and look as they did; they are deprecated.
- `payment-method-picker`: the app's own ways to pay as radio buttons, and a phone number where one is needed. It is a plain form control with no script. It has no default list and chooses nothing.
- `payment-status`: waiting for approval on the phone, paid, failed, cancelled, expired, or not confirmed yet. A payment nobody could confirm is never shown as failed, and neither is a state it does not know. The words are in a live region, so a screen reader says them when they change.
- `payment-receipt`: the reference, the date, what was paid for and the total. It prints without its buttons.
- `payment-parts`: the types they share and the six states with their picture and English words. Every word can be passed in, for any language.
- `styles/pattern/mzizi-payment.css` draws them, with no Tailwind.
- `mzizi-roots`: `components::money`, `app_money`, `order_summary`, `payment_method_picker`, `payment_status` and `payment_receipt`. They are on crates.io with the next crate release. `money` writes English, Shona and Ndebele amounts as the TypeScript build does, and any other language with the currency's code.

### Fixed — an amount in some currencies read a hundred times too large (2026-12-29, #933)

`money.ts` asked `Intl` how many digits a currency's minor unit has. `Intl` answers with the digits a currency is usually written with, which some engines give as 0 for 17 currencies whose minor unit has more, among them COP, HUF, IDR, PKR and SOS: 1250 COP cents read as 1,250 pesos, not 12.50. The digits now come from ISO 4217. An app that passed whole units in one of these currencies must now pass minor units. Nothing changes for USD, ZWG, ZAR, KES, UGX or any currency not on that list.

## [4.80.0] - 2026-12-29

Releases the changes merged since 4.79.0 as the next minor (nyuchi/.github#80). The Mzizi Roots crates stay at 0.25.0.

### Added — `mzizi-plugin-item`, a row that says whether a plugin is connected (2026-12-29, #910)

- One plugin or outside service as a row: its mark, what it is for, its state in words and a picture, and one button (`action`), which is a link with `actionHref`. Six states in `mzizi-plugin-state`: not connected, connecting, connected, signed out, not working, turned off. A list with nothing to connect leaves out the state and the button.
- Astro and React builds with the same markup and no class, contract `app/plugin-item`, drawn by `styles/pattern/mzizi-workspace.css`.

### Fixed — a very long line of text costs the Markdown reader less (2026-12-29, #910)

- `markdown-parse` adds plain text a run at a time. One character at a time made a string for each one, so a line over about 160,000 characters slowed down by more than its length. What it draws is the same.

## [4.79.0] - 2026-12-29

Releases the changes merged since 4.78.0 as the next minor (nyuchi/.github#80). The side panel, the menu and the page parts take what the first app to use them needed. The Mzizi Roots crates stay at 0.25.0.

### Added — what the first app to use the working parts had to work around (2026-12-29, [#910](https://github.com/mzizi-dev/mzizi-registry/issues/910))

- `mzizi-side-panel`: as a sheet on a phone it takes the page under it out of reach of keys and screen readers until it closes. `wideLabel` draws a button that makes the panel wider on a desktop.
- `mzizi-action-menu`: as a sheet it shows its `label` over the items, so a person sees which card or row it is for.
- `app-page-header`: `titleId` puts an id on the title, so a section can be named by it.
- `app-empty-state`, `app-state-message` and `app-alert`: `look="plain"` draws no edge or fill, for standing inside a card.

### Changed — the page behind a sheet is dimmed, in dark too (2026-12-29, [#910](https://github.com/mzizi-dev/mzizi-registry/issues/910))

- `mzizi-workspace.css` and `mzizi-chat.css` read `--scrim`, which is black in both themes. They mixed the text colour, so in dark the page turned grey and lighter. An app with its own token file adds `--scrim`.
- The buttons at the top of a side panel stand 14px in from the edge.

## [4.78.0] - 2026-12-29

Releases the changes merged since 4.77.0 as the next minor (nyuchi/.github#80). Words and small icons in a colour are readable in light and dark everywhere. The Mzizi Roots crates move to 0.25.0.

### Fixed — colours used for words and small icons are the readable ones (2026-12-29, [#315](https://github.com/mzizi-dev/mzizi-registry/issues/315), [#312](https://github.com/mzizi-dev/mzizi-registry/issues/312))

- 120 places in 52 files still painted a mineral's fill colour as text with the plain `text-<mineral>` class. They now use `text-<mineral>-text`, which reads at APCA Lc 75 on the page in light and dark. Among them: `status-badge`, `notification-center`, `search-results`, `mzizi-command-palette`, `mzizi-profile-page`, `ai-chat` and the `sidebar-*` blocks, in React, Astro and Rust.
- `pnpm lint:colors` now rejects the plain class too, and reads `.astro` files.

### Fixed — a listing card's cover no longer names a colour that does not exist (2026-12-29, [#288](https://github.com/mzizi-dev/mzizi-registry/issues/288))

- `mzizi-listing-card` read `--color-malachite-dark`, which nothing defines, and ended on a fixed hex. Both ends now come from `--color-malachite-light`, the shade that stays the same in both themes.

### Fixed — the button on a task card stands on the title's line (2026-12-29, [#910](https://github.com/mzizi-dev/mzizi-registry/issues/910))

- On a card, `task-control` sat a little under the title while the box to tick stood on its first line. Both now centre on that line, at any button height.

## [4.77.0] - 2026-12-29

Releases the changes merged since 4.76.0 as the next minor (nyuchi/.github#80). A chat is drawn from here, between people and with an assistant alike. The Mzizi Roots crates stay at 0.24.0.

### Added — a message, the box it is written in and the list "/" opens, for Astro and React (2026-12-29, [#910](https://github.com/mzizi-dev/mzizi-registry/issues/910))

- `mzizi-chat-message`: one message, the reader's own, another person's or an assistant's answer. Who wrote it is always in words. It has room for attachments and actions, and what is not given is not drawn.
- `mzizi-message-receipt`: how a message is doing, in nine states with the picture and words of each. It hangs off the message's corner, so a change of state moves nothing.
- `mzizi-message-box`: a box that grows with what is typed, a row of tools, and one round button that sends, or stops an answer that is being written. Enter sends, Shift+Enter starts a new line, and the Enter that picks a word in a keyboard does neither. While an answer is written nothing is sent and the words wait. It is a form, so it sends with no script.
- `mzizi-pick-list`: what "/" offers in a message box, or an app's commands under a search box. It narrows as a person types, finds without accents, and focus stays in the field. `fillPicks` changes its items from a script.
- `styles/pattern/mzizi-chat.css` draws them, with no Tailwind.

## [4.76.0] - 2026-12-29

Releases the changes merged since 4.75.0 as the next minor (nyuchi/.github#80). One shared sidebar serves an app with Tailwind and an app without it. The Mzizi Roots crates stay at 0.24.0.

### Added — the sidebar shows what waits and what is locked, and the page can move aside (2026-12-29, [#913](https://github.com/mzizi-dev/mzizi-registry/issues/913), [#903](https://github.com/mzizi-dev/mzizi-registry/issues/903))

- `app-shell` takes `drawer="slide"`: on a phone the page moves aside and its edge stays in view, instead of the sidebar lying over it. It moves at once for someone who asked for less motion. The default is as before.
- A link chosen in the open drawer closes it, also in an app that changes the page itself. A link that opens a new tab leaves it open.
- `app-side-nav` takes `count` and `countLabel` on an item, such as 3 with "3 unread". In the icon rail a dot stands for it.
- `app-side-nav` takes `locked` on an item: the reason a person can't open it. The row says so, is no link and carries no address, and the command palette and `mzizi-bottom-nav` leave it out.
- `styles/pattern/mzizi-sidebar.css` draws the frame, the sidebar and its list for an app that does not use Tailwind.

### Changed — the foot of the sidebar is there on a phone (2026-12-29, [#913](https://github.com/mzizi-dev/mzizi-registry/issues/913))

What an app puts in `app-shell`'s `sidebar-footer` slot is now drawn at every width, above the button that closes the drawer. It was drawn from 64rem only.

### Changed — the icon rail leaves out places with no picture (2026-12-29, [#913](https://github.com/mzizi-dev/mzizi-registry/issues/913))

A collapsed `app-shell` drew an empty row for an item without `icon`. It now leaves the item out, and a group with no pictures at all. They are there again when the sidebar is opened. Give an item an icon to keep it in the rail.

## [4.75.0] - 2026-12-29

Releases the changes merged since 4.74.0 as the next minor (nyuchi/.github#80). The parts of a page of work are shared: an app takes its search box, task rows and board from here instead of drawing its own. The Mzizi Roots crates stay at 0.24.0.

### Added — a search box, a task, a board column, a side panel and a menu, for Astro and React (2026-12-29, [#910](https://github.com/mzizi-dev/mzizi-registry/issues/910))

- `mzizi-task-item`: one task as a row in a list or a card on a board, with the same markup. Its state is words and a picture, never colour alone. It has a box to tick where a person may finish it, and room for a preview, a review and a control. What is not given is not drawn.
- `mzizi-task-state`: the eight states with the picture and words of each, tied to no product's records.
- `mzizi-task-column`: one column of a board. Columns in one element with `data-slot="task-columns"` stand side by side where there is room and under each other on a phone.
- `mzizi-search-field`: the box that searches one page's list.
- `mzizi-side-panel`: more about what is on the page, as a column beside it on a desktop and a sheet over its lower part on a phone.
- `mzizi-action-menu`: a button that opens a short list of links and buttons, under it on a desktop and as a sheet on a phone.
- A task's or a menu item's address that would run a script is not drawn as a link.
- `styles/pattern/mzizi-workspace.css` draws them. None carries a class, and only the side panel has a small script. There is no Rust build yet.

### Added — page headers and empty, error and loading states without Tailwind (2026-12-29, [#910](https://github.com/mzizi-dev/mzizi-registry/issues/910))

- `styles/pattern/mzizi-page.css` draws `app-page-header`, `app-empty-state` and `app-state-message` for an app that does not use Tailwind. An app that does use it changes nothing and does not load the sheet.
- `app-page-header` and `app-empty-state` name their inner parts with `data-slot`, so a stylesheet can reach them.

## [4.74.0] - 2026-12-29

Releases the changes merged since 4.73.0 as the next minor (nyuchi/.github#80), with the Mzizi Roots crates 0.24.0. The profile and settings pages can be in any language, a project can have an icon and a colour of its own, and an app that installs from the registry sees which switch is on and which tab is open.

### Added — profile and settings pages in any language (2026-12-29, bundu-sdk#205)

`mzizi-profile-card`, `mzizi-profile-parts` and `mzizi-profile-tabs` had their own words written into them, in English. Every one of those words is now in `mzizi-profile-words`. Put `ProfileWordsProvider` round the page and pass the words in the reader's language. A word you leave out stays in English, so nothing changes for an app that passes none.

### Added — forty subjects for a project, and thirteen icons (2026-12-29)

`project-icons` lists 40 subjects a person can pick for a project, each with an icon of its own and one of five palette colours. The ids are Mukoko's interest categories, so farming looks the same as a project and as an interest. The set gains `laugh`, `gamepad`, `bitcoin`, `football`, `dumbbell`, `drum`, `shirt`, `paw-print`, `plane`, `route`, `car`, `scroll-text` and `baby`, drawn by Mzizi for Astro, React and Rust.

### Fixed — on, off, open and closed show in apps that install from the registry (2026-12-29, bundu-sdk#206)

The stylesheet that apps copy, `mzizi-tokens-globals`, left out the rules behind `data-open:`, `data-checked:` and `data-active:`. A switch, a tab or a menu then looked the same in both states, though it was right on this site. The rules are now in it, and so is the default border colour: a border with no colour class was drawn in the text colour. An app that added either by hand can remove its own copy.

### Fixed — the sidebar brings what its tooltips need (2026-12-29, bundu-sdk#206)

`SidebarProvider` now puts `TooltipProvider` round its content. An app that used the sidebar without one crashed on the first closed-sidebar name.

### Security — two notes from a review of the shared parts (2026-12-29)

`mzizi-trust-gate` no longer writes a person's trust score to the browser console. The footer's extra link attributes can no longer replace a link's address, `target` or `rel`.

## [4.73.0] - 2026-12-29

Releases the changes merged since 4.72.0 as the next minor (nyuchi/.github#80), with the Mzizi Roots crates 0.23.0. Fields have an edge you can see, a progress bar fills by its own maximum, a Markdown table has a size limit, and every item installs all the files it imports.

### Fixed — every item installs the files it imports (2026-12-29, #867)

Refs #532. 263 items imported something they did not list, 319 imports in all, so an app that added one of them alone did not compile. Mostly this was the icons, `card`, `separator` and the harness. Each now lists what it needs, and `pnpm registry:validate` fails on an import that nothing installs. The button that switches the theme, which `mzizi-header` and `mzizi-sidebar` import, is now an item of its own, `theme-toggle`. Its words can be given in any language. An app that wrote `components/theme-toggle` by hand can keep its own.

### Fixed — a visible edge on every field (2026-12-29, bundu-sdk#207)

A box to type in had almost no edge: its border was `border-input`, the same colour as its fill, so it all but disappeared in the dark theme. Every field, select, checkbox, radio and outline toggle now draws its edge with `border-control`, which meets 3:1 (WCAG 1.4.11) in both themes, in the React, Astro and Rust builds. An off switch takes the same colour in the dark theme, where it was nearly invisible. This is slice 4 of #484, and the contrast gate has nothing left pending.

### Fixed — a progress bar fills by its own maximum (2026-12-29, #718)

The React `Progress` read `value` as a percentage, so 25 of 50 drew a quarter instead of a half. It now fills `value / max`, held between empty and full, and tells a screen reader the same reading. Before, it reported none. The Rust build already filled correctly.

### Fixed — the docs shell's brand and menu button (2026-12-29, #860)

On a desktop the brand no longer shows twice, and the phone menu button's tap area is 45px while it is still drawn at 42px. `page.css` workarounds for either can go.

### Security — a limit on the size of a Markdown table (2026-12-29, #717)

A few characters of Markdown could draw thousands of table cells, because every short row is padded to the header's width. A table wider than 64 columns is now read as text, and one text may have 10,000 missing cells filled in. The rows after that are read as text. The Rust and TypeScript parsers share both limits.

## [4.72.0] - 2026-12-28

Releases the changes merged since 4.71.0 as the next minor (nyuchi/.github#80), with the Mzizi Roots crates 0.22.0. Twelve new icons for chat and workspace apps, one footer and one app list for every Mukoko app, a phone drawer that closes from the bottom left, an update prompt that names both releases, and ticket prices in the event's own currency.

**Breaking:** `MziziFooter` requires `appName` (Rust: `app_name`), and loses `companyName` and `showMineralStrip` (Rust: `company_name`, `show_mineral_strip`) and the built-in Platform, Developers and Company links. In Rust, `default_sections` goes too. Pass your own `sections`.

### Added — twelve icons for chat and workspace apps (2026-12-29, #922)

Refs #839. The set gains `list-checks`, `files`, `puzzle`, `hammer`, `gauge`, `signal`, `languages`, `plug`, `graduation-cap`, `folder-input`, `pin-off` and `audio-lines`, for tasks, saved work, plugins, building, usage, language and voice. Shamwari was standing in for them with icons that meant something else. Each is Mzizi's own drawing, and the Astro, React and Rust builds get the same paths. `@/lib/icons` now answers those names with Mzizi's icon instead of Lucide's.

### Changed — one footer and one app list for every Mukoko app (2026-12-28, #920)

`MziziFooter` is rebuilt from Mukoko Weather's footer, so that Weather, Events and Kweli can share it. From top to bottom: a row of the Mukoko apps with the one a person is in marked, the app's name and own columns, an Ecosystem column that is the same everywhere, the languages and the theme button, the credits an app owes, and the company line with the registered name and number. Every text is a prop, so it reads in any language. It has no hook, so it draws on the server. `MziziFooterLanguages` draws the language links. **Breaking** for the props: `companyName`, `showMineralStrip` and the built-in Platform, Developers and Company links are gone, and `appName` is required. No app used them. The Rust footer in `mzizi-shell` follows.

The one list of apps moves from `app-switcher` to `mzizi-footer`, because a server component cannot call into a client one. It gains Mukoko Kweli, Mukoko Lingo and BushTrade. `app-switcher` still exports `BUNDU_APPS`, `bunduAppsFor` and `BunduApp`.

### Changed — Bundu SDK repository references (2026-12-27, #915)

Updated active references to the renamed `mzizi-dev/bundu-sdk` repository, including the canonical contract runner comment. Mzizi remains the source of components and contracts. Historical links remain unchanged.

### Fixed — the mobile application shell closes from the bottom-left (2026-12-27, #913)

Refs #913. Astro and React AppShell keep the close control at the foot of the drawer, outside the scrolling navigation, with clearance for the phone safe area. The desktop collapse control is unchanged. Contract `app/app-shell` 1.3.0.

### Added — event ticket prices use the event currency (2026-12-27, #569)

The registration card and RSVP button take optional `currency` and `locale`. Numeric ticket prices and the total use the same currency. Existing callers keep USD and their runtime locale. The RSVP button announces status changes. The separate minor-unit Money contract is unchanged.

### Added — the update prompt names both releases (2026-12-27, #905)

Pass `currentVersion` alongside `version` to show “Version 0.25.0 is ready. You have 0.24.1.” on the card or badge. React, Astro and Rust use foreground text at 14px. Critical updates keep their instruction. React apps can share `useUpdateFormGuard(pageKey)` to hold back an update while someone is filling in a form.

## [4.71.0] - 2026-12-27

Releases the fixes merged since 4.70.0 as the next minor (nyuchi/.github#80). A Discover card with a square picture puts its facts beside the picture. On a phone, a card deck's two buttons stand on the picture, and a swipe can start on one of them. The Mzizi Roots crates stay at 0.21.0.

### Fixed — a swipe on a card deck can start on one of its buttons (2026-12-26, #907)

Closes #906. On a phone the deck's two buttons stand on the picture, just where a thumb comes down to swipe, and a swipe that started on one did nothing. It now moves the card as it does anywhere else on the picture. A tap on a button still turns one card, and so does a tap that slipped a little.

### Fixed — a Discover card with a square picture puts its facts beside it (2026-12-26, #902)

Refs #866. With `mediaPosition="end"` the `facts` came below the picture, which left a gap under a short title. They are now under the title, beside the picture, as Mukoko Events draws its event cards. A fact that wraps keeps its icon on its first line. Astro and React; **contract `discover/discover-card` 1.2.0**.

### Fixed — on a phone, a card deck's buttons stand on the picture (2026-12-26, #902)

Refs #866. The buttons were under the card, so on a shorter phone they started below the screen or behind the app's bar, and only a swipe could turn the deck. Under 40rem wide they are now on the two sides of the picture, halfway down it, and the count stays under the card. The deck is about 2rem shorter there. It is for cards with a picture on top: `discover-card` says so with `data-media="top"`, and so can any other card. A deck of cards without one keeps its buttons below.

## [4.70.0] - 2026-12-26

Releases the change merged since 4.69.0 as the next minor (nyuchi/.github#80), with the Mzizi Roots crates 0.21.0. The phone menu holds up to five places in its pill, evenly shared, each a button with its icon and its name well inside. The header has plain icons on one capsule and a bigger mark and name.

**A fifth item now stands in the pill.** An app that wants it outside, as the round button, sets `aside` on it.

**Breaking (Rust):** `BottomNavItem` gains `aside`, so an item that lists every field must end in `..BottomNavItem::default()`. React and Astro apps change nothing.

### Changed — the phone menu holds five places in its pill, evenly shared, and the header follows Bundu Family's (2026-12-26, #901)

Refs #866. The owner (2026-12-26), of Bundu Family's header and bar: "the best I have seen so far", and of four example bars: "how everything fits inside the icon really well the icon plus the text inside the icon button", "evenly spaced, depending on the amount of icons".

- **`mzizi-bottom-nav` (React, Rust and Astro, and `mzizi-shell.css`):** up to five places share the pill equally, however many there are. Each is one 56px button (49px under 360px wide) that holds its icon and its name with room round both, and the current place fills its share. A long name, such as "Downloads", takes a little from the others, and no place ever runs past the pill. The bar is 68px tall (62px before).
- **`aside`:** an item with `aside` stands to the pill's right as the round button. **A fifth item no longer goes there by itself:** it takes its share of the pill. An app that wants it outside sets `aside` on it.
- **Larger text:** the other places show only their icon, evenly spread and each at least 45px wide, once the pill is under 13rem, or 16.25rem with five places.
- **`mzizi-header` (React and Astro):** the icons are plain on one capsule, with no circle behind each; only the current one, or the one under a pointer, is filled. The name is 17px on a phone (14px before) and 20px from 420px, and takes a second line before it is cut. The mark is 33px (28px before). The menu button is quieter, and with larger text every part of the header still fits a phone.
- **A site's own mark:** the Astro header has a `logo` slot, as the React one has a `logo` prop.
- **A site with no sign-in:** `icons.search`, `icons.action` and `icons.profile` can each be left out, so a public site shows search and its own action alone.
- **Clearance:** `BOTTOM_NAV_CLEARANCE`, the app shell and the reading page keep 6.5625rem plus the safe area clear under a page, and the update prompt and the toasts stand 6.125rem plus the safe area up on a phone, in every build, so they don't touch the bar.
- **Breaking (Rust):** `BottomNavItem` gains `aside`, so end an item in `..BottomNavItem::default()`. React and Astro apps change nothing.
- **Contracts `app/bottom-nav` 1.3.0 and `app/header` 1.1.0.**

## [4.69.0] - 2026-12-26

Releases the changes merged since 4.68.0 as the next minor (nyuchi/.github#80). The Discover card can be a city's or a place's card, React gets a deck of cards to swipe through, and Markdown reads strikethrough and bare web addresses. Everything already in use draws as before, except that Markdown text with those marks now shows them. The Mzizi Roots crates are not released with it and stay at 0.20.0.

### Added — `card-deck`: a stack of cards to swipe through (2026-12-26, #897)

Refs #866. Mukoko Events had its own deck of cards beside the headings of Home and Discover, and the registry had none. It is now a component, for React.

- **Any cards go in it.** The front one is in reach, the next two show behind it, and it goes round. It never moves by itself.
- **A finger, a mouse, two buttons or the arrow keys turn it.** On an iPhone a swipe turns it too: Safari reports a finger that passes from one part of a card to the next as if it had let go, and the deck knows the difference. A finger that goes up or down scrolls the page, and a swipe never opens the card.
- **No styling class.** The look is in `styles/pattern/card-deck.css`, which an app loads once. Without it the cards are a plain column.

### Added — the Discover card is a place card too: a photo with its credit, and facts with an icon (2026-12-26, #894)

Refs #866. The owner (2026-12-26), on the city cards of events.mukoko.com: "That place card should be an Mzizi component so it can be reused where needed". Mukoko Events had its own copy of `discover-card` with these parts. They are now in the component, in Astro and React, under contract `discover/discover-card` 1.1.0.

- **`mediaPosition`:** a picture goes across the top or in a 96px square on the right, for every variant. A place's `image` can now fill the top of its card. Unset, each variant draws its picture where it did before.
- **`credit`:** who took the picture, in a badge inside it. Its links sit above the card's own link.
- **`facts`:** facts with an icon, one to a line, such as "24 events" and "24°, partly cloudy". The card fetches nothing. An empty fact keeps its line's room, so weather that is read after the card shows moves nothing when it arrives.
- **`as`:** the card is a `<div>` where it isn't in a list, such as in a card deck.

### Added — strikethrough and bare autolinks in `markdown-parse` (2026-12-26, #898)

Matching mzizi-dev/packages-npm#198. `markdown-parse` reads `~~strikethrough~~` as a typed `del` inline, and a bare `https://` or `http://` address as a link. Trailing sentence punctuation stays outside the address, a `)` stays when the URL itself holds a matching `(`, and every autolink still passes `safeLink` (scheme allow-list, host, no credentials). Code spans and fenced code keep the marks as text. `MarkdownRenderer` draws strikethrough as `<del>` in the Astro, React and Rust builds. Rich text maps `<del>`, `<s>` and `<strike>` onto the same node. **Contract `ui/markdown-renderer` 1.3.0.** Adding a `del` variant is additive; consumers that switch on `t` exhaustively need a `del` branch.

### Fixed — a bare address that ends in a long run of brackets no longer slows `markdown-parse` (2026-12-26, #899)

The trim that keeps `https://en.wikipedia.org/wiki/Foo_(bar)` whole counted every bracket again for each one it took off, so a message with 40,000 closing brackets after an address held the page for over a second. It counts once now, in the TypeScript and Rust builds, with a hostile-input test. What becomes a link is unchanged. Found in the review of mzizi-dev/packages-npm#198, before any `@bundu/ui` carried it.

## [4.68.0] - 2026-12-26

Releases the changes merged since 4.67.0 as the next minor (nyuchi/.github#80). The Profile and Settings pages have more room round their titles and rows, and every pattern stylesheet passes `mz floor`. No app changes its code. The Mzizi Roots crates stay at 0.20.0.

### Fixed — Profile, Settings and the update prompt keep the spacing floor (2026-12-26, #866)

Refs #866. `mz floor` flagged 34 lines in four pattern stylesheets, so the beta's Checks page failed. The lines that were too tight have more room, and the ones that are right say why.

- **`mzizi-profile.css`:** a group's title and description, and an open section's title, description and way back, start 14px in, in line with the words in the cards under them (5px before). A row's label and its description are 7px apart, as are the name, handle, place and email on the profile card (3px before). The theme choice has 14px round it (12px before).
- **`mzizi-shell.css`:** the Astro update prompt's buttons have at least 14px beside their words (12px before).
- **Lines that stay, each with its reason in the file:** headings and initials set tighter than body text, a photo over its band, icon-only buttons, the pencil beside a name, a tab's least room on a small phone, the theme pictures, screen-reader-only clips, and parts whose contents carry the inset.
- **No size changes** in `mzizi-reading-page.css` and `mzizi-tv-settings.css`.

## [4.67.0] - 2026-12-26

Releases the changes merged since 4.66.0 as the next minor (nyuchi/.github#80). The agent skills are 0.33.0, so the API serves the same skills as npm and the MCP server. No component, token or stylesheet changes. The Mzizi Roots crates stay at 0.20.0.

### Changed — take `@nyuchi/mzizi-skills` 0.33.0 (2026-12-26, #866)

Refs #866. The agent skills teach the phone menu's four places with a fifth beside them, the header, phone menu, Profile and Settings for sites with no React, the crates at 0.20.0, and the Dashboard Standard's buttons and fields as pills. Generated with `pnpm skills:generate` and `pnpm plugin:skills`; the plugin descriptions name 0.33.0.

## [4.66.0] - 2026-12-26

Releases the changes merged since 4.65.0 as the next minor (nyuchi/.github#80). The Astro phone menu takes each item's own current, so a page built once as a shell can use it. In React, the menu's round button shows that it is the current page. No app changes its code. The Mzizi Roots crates stay at 0.20.0.

### Fixed — the phone menu's round button shows that it is the current page, in React (2026-12-26, #892)

Refs #866. `mzizi-bottom-nav` in React lost the muted disc on a current fifth place, so only the icon's colour told it apart. It now fills like the current place in the pill. The Astro and Rust builds already did.

### Added — the Astro phone menu takes each item's own current (2026-12-26, #889)

Refs #866. A page built once as a shell, such as app.mukoko.com's, fills in which place is current per request. It can now use `mzizi-bottom-nav.astro` itself in place of a copy.

- **`BottomNavItem`:** a `NavItem` with an optional `current`, read as DiscoverShell's links read theirs: true or "page" sets `aria-current="page"`, false leaves it off, and any other string is written as it is. Without it, the menu works as before.

## [4.65.0] - 2026-12-25

Releases the change merged since 4.64.0 as the next minor (nyuchi/.github#80). The phone menu holds four places, and a fifth stands beside it as its own round button, on a solid strip in place of the fade. No app changes its code. The Mzizi Roots crates stay at 0.20.0.

### Changed — the phone menu holds four places in its pill, with a fifth as a round button beside it, on a solid strip (2026-12-25, #890)

Refs #866. The owner (2026-12-25): "I think 4 is enough", "A fifth icon is outside the group to the right", and text still showed where the bar met the page.

- **`mzizi-bottom-nav` (React, Rust and Astro, and `mzizi-shell.css`):** up to four places take equal slots of the pill, with room on both sides of each name down to 320px. A fifth place is its own round button 8px to the pill's right, as tall and as wide as the pill is tall, showing its icon only; its name stays in the link for a screen reader, and as the current page it fills with the muted colour inside the same 5px inset. With no fifth, the pill takes the whole width. With a centre button or the page's own controls, every place stays in the pill as before.
- **No fade:** the bar stands on a solid strip in the page's own colour, with a hairline at its top, from 0.5rem above it to the foot of the screen, so no row shows through, beside or between its parts. The separate fade element is gone.
- **Sizes:** each place is at least 50px tall (46px under 360px wide), its icon 24px (at most 32px with larger text); the screen's edge is 8px under 360px and 18px above. A long name widens its own slot a little and the others give way, so four names of up to nine letters, such as "My events", fit at 320px. The pill switches to icons for the other places under 13rem.
- **Clearance:** `BOTTOM_NAV_CLEARANCE`, the app shell and the reading page keep 6rem plus the safe area clear under a page.
- **Docs:** the component's notes, contract and registry entry say four plus one outside.

## [4.64.0] - 2026-12-25

Releases the changes merged since 4.63.0 as the next minor (nyuchi/.github#80). The phone menu is laid out like a phone's own tab bar, and no page text shows behind it. A site with no React gets the update prompt, as a card and a small badge. The Mzizi Roots crates stay at 0.20.0.

### Changed — the phone menu is laid out like a phone tab bar (2026-12-25, #887)

Refs #866. The owner's picture of a phone tab bar (2026-12-25) is now Mzizi's phone menu.

- **`mzizi-bottom-nav` (React, Rust and Astro, and `mzizi-shell.css`):** every place takes an equal slot, from two to five; the current place fills its slot in the muted colour. The bar is 62px tall with a 5px inset, 18px from the screen's sides and 16px above the bottom; icons are 24px and names 12px medium. Neither the inset nor the screen's edge grows with text.
- **Larger text:** once the bar is under 16.5rem, the other places show only their icon (at most 32px) and the current place keeps its name; every name stays in its link for a screen reader. The `data-crowded` mode is gone.
- **Clearance:** `BOTTOM_NAV_CLEARANCE`, the app shell and the reading page keep 5.75rem plus the safe area clear under a page, for the lower bar.
- **Update prompt:** above the phone menu it now sits 5.75rem plus the safe area from the bottom, clear of the lower bar.
- **Docs:** the component's notes, contract and registry entry describe the new layout.

### Added — the update prompt for Astro (2026-12-25, #859)

Refs #859. A site with no React, such as the Mukoko app, can now tell people that a new version is ready with the same badge as the other products. Until now it had to carry its own copy.

- **`mzizi-update-prompt`** has an Astro build, as the full card and the one-row `compact` badge. It has the same words, sizes, colours and keyboard use as the React build. An update that can wait is announced and never takes focus. A critical one takes focus and cannot be put off.
- The page opens it with an `update-prompt:show` event, and hears `update-prompt:update` or `update-prompt:dismiss` when a button is pressed. The page decides when to look for a new version, and what "Update" does.
- It carries no class: `styles/pattern/mzizi-shell.css` draws it. Where the Astro phone menu is shown, it stands above the menu.
- **Contract `app/update-prompt`** 1.0.0. The React build is held to the same words and roles. The React and Rust builds do not change.

### Fixed — page text no longer shows at the phone menu's top, and names never touch or run past it (2026-12-25, #886)

Refs #866. The new layout above (#887) replaces how the places share the menu. Seen on app.mukoko.com with @bundu/ui 1.2.0 and on events.mukoko.com: the row of text just above the floating phone menu showed at its top edge and beside its round ends.

- **`mzizi-bottom-nav` (React, Rust and Astro), the fade:** it was solid only up to 65% of its 7rem, about 4.55rem, while the menu's top is at the safe area + 1.3125rem + 4.375rem = 5.6875rem. It is now solid up to that line and fades out over the 1.3125rem above.
- **The gap:** the menu keeps `--space-pill-gap-dense` (3px) between its places at every width, so two names never touch.
- **Larger text:** no place is wider than its share (`min-width: 0`), so with the text size raised a name ends in "…" inside the menu instead of running past its edge; the link keeps its whole name. So that no name is cut at the normal size, five places share the menu by the length of their names at every width, not only under 360px. Two to four keep equal shares. **Contract `app/bottom-nav`:** the wording on five places changes with it.

## [4.63.0] - 2026-12-25

Releases the changes merged since 4.62.0 as the next minor (nyuchi/.github#80), with the Mzizi Roots crates 0.20.0. The phone menu's items share the bar evenly and their names are 12px. A site with no React gets the header, the phone menu, an account panel, and the Profile and Settings pages.

**Breaking (Rust):** an app that already uses `mzizi-bottom-nav` must give each `BottomNavItem` an `icon`, and end it in `..BottomNavItem::default()`. React and Astro apps change nothing.

### Changed — the phone menu's names are 12px (2026-12-25, #866)

Refs #866. The owner's decision, for the phone menu only: "12px, then release". Everything else keeps the 14px minimum.

- **`mzizi-bottom-nav` (React, Rust and Astro):** the names are 12px, in `rem`, so they still grow with a person's own text size. They were 14px. Icons keep their size.
- Five items now have equal shares from 360px wide. At 14px that needed 412px.
- **`CAPTION_EXCEPTIONS`** in `lib/tokens/roles.source.ts` names the exception. Tests hold it to this one component, and now read the pattern stylesheets too.
- **Contrast:** the current item's name was 3.4:1 to 4.2:1 on its tint in the default, terracotta and copper brands. It now mixes in some of the text colour, at least 4.5:1 in every brand. The icon keeps the brand's colour. The Astro sidebar's current row (`mzizi-shell.css`) has the same fix.
- **Contract `app/bottom-nav`** 1.2.0.

### Fixed — the Rust phone menu draws its icons (2026-12-25, #882)

Refs #866. The Rust `mzizi-bottom-nav` showed names only, where React and Astro show an icon over each name.

- **Breaking (Rust):** `BottomNavItem` gains `icon` and `active_icon`: the path of a glyph on Mzizi's 24px grid, such as `icon_path("home")` from `mzizi-roots`. It has a `Default` now, so end an item in `..BottomNavItem::default()`.
- The centre button draws Mzizi's `plus` icon in place of a "+" character.
- A test renders the menu and holds it to the markup that was drawn beside the React build.

### Fixed — the phone menu's items share the bar evenly (2026-12-25, #866)

Refs #866. The owner found the padding too tight in the Mukoko admin, where the tint of the current item touched its name.

- **`mzizi-bottom-nav` (React, Rust and Astro):** every item takes an equal share of the bar, from two items to five. An item's width followed the length of its name before. The space round the items is the same 7px on every side, and the tint fills the item's whole share. On a small phone, five names do not fit five equal shares: there each item is as wide as its name, and the room left over is shared equally.
- Icons and labels keep their size. Beside a `middle`, the items keep to their own width as before.
- **Contract `app/bottom-nav`** 1.1.1.

### Added — the Profile and Settings pages for Astro, and their groups and rows (2026-12-25, #866)

Refs #866. A site with no React, such as the Nyuchi Console, can now give people the same Profile and Settings pages as the other products.

- **`mzizi-profile-card`, `mzizi-profile-tabs` and `mzizi-profile-page-layout`** have an Astro build. It needs no script: the tabs are links with their own address, and the camera and the pencil lead to a form. Contracts `app/profile-card`, `app/profile-tabs` and `app/profile-page`. The React builds look and behave as before.
- **`mzizi-settings-group` and `mzizi-settings-row`** (new, Astro and React): a titled group, and one setting with its value, its control or a page of its own. A row says in words why a setting cannot be changed. Contracts `app/settings-group` and `app/settings-row`.
- They carry no class: `styles/pattern/mzizi-profile.css` draws them.
- The hexagon band's shape is now `MINERAL_HEXAGONS` in `mzizi-identity`, so both builds draw the same one.
- The contract format accepts node 13 (identity).
- **Contrast:** the open tab, the "saved" line and the way back were 3.99:1 on the page in Bundu's copper. In `mzizi-profile.css` and `app-tab-nav` their words now mix in a little of the text colour, at least 4.5:1 in every brand.

### Added — an account panel for the header's profile button, and tabs that are links (2026-12-25, #866)

Refs #866. Found and asked for by the Nyuchi Console, the first site on `@bundu/ui` 1.0.0.

- **`app-account-panel`** (Astro and React): who is signed in, the app's own actions and sign-out, in a popover that the header's profile button opens by its id. `app-account-menu` draws its own button, so it could not. Contract `app/account-panel`.
- **`app-tab-nav`** (Astro and React): the views of one page as links, with the look of the Profile and Settings tabs. It finds the view shown from the page's address. Contract `app/tab-nav`.
- Both carry no class: `styles/pattern/mzizi-shell.css` draws them. It now also reads `--popover` and `--popover-foreground`.

### Changed — the app buttons and fields are pills (2026-12-25, #866)

Refs #866. The `app-*` components had square corners where the rest of Mzizi has round ones, so one page showed both.

- **`ui-variants`:** `appButtonVariants` and `appInputClasses` are fully round, and `appTextareaClasses` has 17px corners. This reaches `app-button`, `app-input`, `app-filter-bar`, `app-form-field`, `app-confirm-action`, `app-data-table`, `app-plan-summary` and `app-tier-status`. Heights and touch targets are the same; a button has a little more room beside its words.
- **`app-quick-search`** is a pill too.

### Fixed — which item is the current one, long names in the phone menu, and the search button's name (2026-12-25, #866)

Refs #866. Found by the Nyuchi Console.

- **`app-nav`:** a link to a part of a page, such as `#who`, was marked as the current page on `/`. It is never marked. An item can be `exact`: a home such as `/dashboard` is then not marked on a page below it that the menu does not list.
- **`mzizi-shell.css`:** five longer names, such as "Developer" and "Licences", were cut short in the Astro phone menu at 320 px.
- **`app-quick-search`:** its spoken name left out part of what it shows. It is now named by its visible words, and the collapsed sidebar keeps that name for a screen reader.

### Fixed — three faults in the Astro header and phone menu, before their first release (2026-12-25, #866)

Refs #866. Found by review of `@bundu/ui` 1.0.0.

- **`mzizi-shell.css`:** a button in the header's `actions` slot lost its text colour and size. The header now resets its own parts only.
- **`mzizi-bottom-nav` (Astro):** a page under one of a place's `children` marked no place. It marks the place that holds it.
- **`mzizi-shell.css`:** with `hideFrom="never"` the menu and its fade lay over the sidebar on a desktop. They start beside it.

### Added — the header and phone menu for Astro (2026-12-25, #866)

Refs #866. A site with no React, such as the Nyuchi Console, can now have the same header and menus as the other products.

- **`mzizi-header` and `mzizi-bottom-nav`** have an Astro build. They carry no class: `styles/pattern/mzizi-shell.css` draws them, and an app loads it once. They work with no script. Contracts `app/header` and `app/bottom-nav`.
- **`app-shell`** takes a `header`. It then stands in place of the top bar, carries the menu button and the collapse toggle, and the sidebar takes the look that goes with it. A shell with no `header` looks the same as before. Contract `app/app-shell` 1.2.0.
- **`app-shell`, collapsed:** its icons had no name for a screen reader, because their words were taken away. The words now leave the eye only.

### Changed — take `@nyuchi/mzizi-skills` 0.32.0 (2026-12-25, #838)

Refs #838. The agent skills now teach the shared header, menu and sidebar, Profile and Settings from N13 identity, the television parts, Bundu Family in baobab, and the 247 icons. `/v1/skills` serves 0.32.0 once the API reads the next release. Generated with `pnpm skills:generate` and `pnpm plugin:skills`; the plugin descriptions name 0.32.0.

## [4.62.0] - 2026-12-24

Releases the changes merged since 4.61.0 as the next minor (nyuchi/.github#80). The phone menu shows five names in full on the smallest phones.

### Fixed — the phone menu at 320 px and with no address (2026-12-24, #866)

Refs #866. Found by the Bundu Family website.

- **`mzizi-bottom-nav`:** with five items on a phone under 390 px, the names had too little room and were cut short. The gaps between them are smaller there; each item keeps its 45 px target.
- **`mzizi-bottom-nav` and `mzizi-sidebar`:** a page with no address yet (`usePathname()` gives `null`) stopped with an error. Now no item is marked as the current one.

## [4.61.0] - 2026-12-24

Releases the changes merged since 4.60.0 as the next minor (nyuchi/.github#80). The phone menu can stand below the page, and a long name keeps its pencil.

### Added — a phone menu below the page (2026-12-24, #866)

Refs #866. `mzizi-bottom-nav` takes `inFlow`. It then stands where it is placed, with the same look and no fade, in place of over the page. The Bundu Family chat needs it, because it fills the screen and has its own field at the foot. Without `inFlow` nothing changes.

### Fixed — the first opening of the menu, long names, the app list and a slow photo (2026-12-24, #866)

Refs #866. Found in the review of `@bundu/identity`, and in News, Events and Weather.

- **`mzizi-sidebar`:** an app that loads it when the menu is first opened sees it open; it closed itself on its first render. The line under its header no longer sticks out past the panel; `sidebar`'s own separator had the fault.
- **`mzizi-header`:** on a phone under 360 px the mark stands alone, where the name was cut to a few letters. Screen readers still hear the name.
- **`mzizi-profile-card`:** on a phone, the pencil beside a long name was cut off by the card's edge. The name now wraps and leaves room for it.
- **`AppList`:** an app with the tone `gold`, `terracotta`, `sodalite` or `copper` fell back to the product's own colour. It gets its own.
- **`WelcomeStep`:** Continue waits until a chosen photo has opened, so one that cannot be opened is never sent.

## [4.60.0] - 2026-12-24

Releases the changes merged since 4.59.0 as the next minor (nyuchi/.github#80). Mukoko Events can draw all its icons from Mzizi.

### Added — 18 icons for events, voting and places to go (2026-12-24, #866)

Refs #866. Mukoko Events still took these from Lucide: `radio-tower`, `arrow-up-circle`, `cloud-upload`, `trophy`, `shield-alert`, `message-warning`, `calendar-range`, `calendar-plus`, `calendar-clock`, `image-plus`, `rows-3`, `accessibility`, `mountain`, `vote`, `utensils`, `lightbulb`, `shuffle` and `corner-down-left`. Each is Mzizi's own drawing, and `@/lib/icons` exports it under the names that Lucide uses, aliases included. The crates move to 0.19.0, because `mzizi-roots` carries the icons.

### Fixed — a photo and an address that are still on their way (2026-12-24, #866)

Refs #866. Found in the review of `@bundu/identity`.

- **`mzizi-profile-card`:** opening the name editor while a photo uploads no longer hides "Saving" and frees the camera button, so a second photo cannot overtake the first. The pencil waits until the photo is up.
- **`AddressForm`:** when the app tidies the address it was sent and gives back a new one, the field shows that, and Save goes away.

## [4.59.0] - 2026-12-24

Releases the changes merged since 4.58.0 as the next minor (nyuchi/.github#80). Settings gets a page made for the TV remote.

### Added — `mzizi-tv-settings`: Settings on a television, for a remote (2026-12-24, #866)

Refs #866. It comes from the Bundu Family app. The sections stand down the side and the open one is beside them, in place of the tabs that a phone has. Up and down show each section, right goes into it, left comes back, and Back closes it. Load `styles/pattern/mzizi-tv-settings.css` once.

- **`mzizi-profile-parts`:** the rows of the parts are marked for a remote, so theme, devices, organizations, interests and apps work inside it as they are.
- **`use-remote-navigation`:** a row around other rows no longer counts as a step of its own, so an app that had wrapped a part keeps working.

### Added — a short name beside the mark (2026-12-24, #866)

Refs #866. `mzizi-header` and `mzizi-sidebar` take `shortName`, for an app whose mark already says the rest: Bundu Family shows "Family" beside the wild dog. The home link keeps the full `appName` for screen readers, and on a phone under 384 px the header shows the mark alone. An app that does not pass it sees no change.

### Changed — one button and one heading in the interest and activity tabs (2026-12-24, #866)

Refs #866. "Sign in", "Add an interest" and "Try again" took the app's own button, so they were 36 px high in Mukoko Events and 56 px in Mukoko Weather. `mzizi-profile.css` now draws them, 45 px high and in the chips' text size, and sets the heading above each group of activities. The text size is still the app's `--fs-body`: an app that wants the same size as the others uses Mzizi's value.

### Fixed — five sections fit the floating menu, and one key opens one sidebar (2026-12-24, #866)

Refs #866. Found while Mukoko Events took the shared header and sidebar.

- **`mzizi-bottom-nav`:** five sections with longer names, such as "My events", fit on a 390 px phone. A name that still does not fit is cut with an ellipsis and stays inside its button.
- **`sidebar`:** Ctrl or Cmd and B no longer opens an outer sidebar as well when one is inside another.

### Fixed — three faults in the identity parts (2026-12-24, #866)

Refs #866. Found in review of the npm package that will carry them.

- **`WelcomeStep`:** a photo that the browser cannot open is not sent, and the page says so. Before, it was sent while the page still showed the old one.
- **`WelcomeStep`:** a name that arrives after the page has drawn is filled in, unless the person has started typing.
- **`MziziProfileTabs`:** with an address that names no tab, the arrow keys move on from the first tab, which has the focus.

## [4.58.0] - 2026-12-24

Releases the changes merged since 4.57.0 as the next minor (nyuchi/.github#80). Television gets a menu made for a remote, and reading pages get one layout.

### Added — a TV menu and arrow-key navigation (2026-12-24, #866)

Refs #866. Both come from the Bundu Family app, where they are in use.

- **`mzizi-tv-nav`:** a floating bar with the main sections, and a sidebar with everything past its left end. Left past the start of the bar opens the sidebar; right or Back closes it. The bar fades after ten seconds, and the first key then only brings it back, OK included, so nobody opens something they could not see. The screen goes inside it as children, and `paused` hands the remote to a dialog. Load `styles/pattern/mzizi-tv-nav.css` once.
- **`use-remote-navigation`:** moves focus with the arrow keys between rows, columns and grids that the page marks with data attributes. Text fields, sliders and selects keep the arrows they need, and right-to-left pages swap left and right.

### Added — `mzizi-reading-page`: one layout for pages that are read or filled in (2026-12-24, #866)

Refs #866. One title, one way back (a link or an action) and one reading width, with room for the app's header and menu. `MziziPageBody` is the content alone, for a page inside a shell, and `screen="tv"` sets the text for a sofa's distance. Load `styles/pattern/mzizi-reading-page.css` once.

### Added — a signed-out profile card, and the icons `log-in` and `laptop` (2026-12-24, #866)

Refs #866. Found while Mukoko Weather became the first app on the identity node.

- **`mzizi-profile-card`:** pass `signIn={{ href }}` or `signIn={{ onSignIn }}` when nobody is signed in. The card then says so and offers a Sign in button, in the profile and the settings view, and `name` can be left out. It draws no photo, name or pencil in that state.
- **Icons:** `log-in` and `laptop`.
- **`mzizi-profile.css`, `mzizi-tv-nav.css` and `mzizi-reading-page.css`** each open with the list of tokens they read, for an app that has its own token file. A test keeps the lists true.

### Fixed — `switch` keeps its shape beside a minimum touch height (2026-12-24, #866)

Refs #866. An app that gives every button a minimum height stretched the switch into a tall pill. The track now ignores that height; the touch area around it is unchanged.

### Fixed — an app's own content keeps its spacing inside the profile tabs (2026-12-24, #866)

Refs #866. `mzizi-profile.css` cleared the margins of every heading, paragraph and list inside the tabs, the app's own included. That one rule is now in `@layer components`, so an app's classes win.

### Changed — `mzizi-rs` crates 0.18.0: the icons `log-in` and `laptop` (2026-12-24, #866)

Every crate moves from 0.17.0 to 0.18.0.

## [4.57.0] - 2026-12-24

Releases the changes merged since 4.56.0 as the next minor (nyuchi/.github#80). Identity becomes a node of its own, Interests and Activities behave the same in every app, and the keyboard focus ring shows again.

### Changed — `mzizi-rs` crates 0.17.0: the menu's focus ring, the identity node and `video-off` (2026-12-24, #866)

Every crate moves from 0.16.0 to 0.17.0.

### Added — N13 identity: a person's own pages are a node of the helix (2026-12-24, #866)

Refs #866.

- **The rung.** N13 identity holds Profile, with its Interests and Activities tabs, and Settings, and the rules behind them. Its covenant: "A person is the same person in every app, and what others see is theirs to choose." `/v1/architecture` now lists 8 nodes and 5 rungs. It holds no sign-in secret and no person's data.
- **`mzizi-identity`:** the rules as plain functions with no screen in them. `personName`, `profileInitials`, `isChild`, `profileVisibility` (a child's profile is never public; a value it does not know is private), `canSeeProfile`, `withChoice` and `activityGroups`.
- **What moved:** `mzizi-profile-card`, `-tabs`, `-parts`, `-page`, `-page-layout`, `-block`, `-header`, `-settings` and `mzizi-settings-page` now live in `components/registry/n13-identity/`. Their names, install addresses and installed paths are the same, so an app changes nothing. Their node reads 13, and `ui.mzizi.dev` still serves them.

### Fixed — the focus ring shows again in the header, menu, sidebar and settings rows (2026-12-24, #866)

- `outline-none` beside `focus-visible:outline-2` turned the ring off in every state, so someone using a keyboard or a TV remote could not see where they were. Fixed in `mzizi-header`, `mzizi-bottom-nav` (React and Rust), `mzizi-sidebar`, `sidebar`, `settings-layout` and `mzizi-user-menu`. **Reinstall these from 4.57.0 if you took them from 4.56.0.**
- In the header's icon group the ring takes the colour of the icons, because the page's ring disappears on the brand colour.
- A test now refuses the combination.

### Added — `video-off` icon (2026-12-24, #866)

`VideoOff` in `mzizi-icons`, for a call with the camera off.

### Changed — Interests and Activities behave the same in every app (2026-12-24, #866)

- **`ActivityPicker`** takes `interests`, the ids a person chose, and then the whole list in `groups`. It leaves out an interest with no activities, and puts activities still chosen under an interest that no longer is last, under "Other activities you chose", so that they can be removed. Without `interests` it draws the groups given, but no longer an empty one.
- **Both pickers** take `signIn`, for someone who is signed out: "Sign in to keep these in News, Events and Weather", with a Sign in button above the chips.

## [4.56.0] - 2026-12-24

Releases the changes merged since 4.55.0 as the next minor (nyuchi/.github#80). Every Bundu app gets the same header, floating menu, sidebar, and Profile and Settings pages, and Bundu Family is a brand of its own.

### Changed — `mzizi-rs` crates 0.16.0: the floating menu, the brand marks and the icons (2026-12-24, #866)

Every crate moves from 0.15.0 to 0.16.0.

### Added — one Profile and one Settings page for every Bundu app (2026-12-24, #866)

Refs #866.

- **`mzizi-profile-card`:** the top of both pages. The person's photo and name on a band of the seven minerals, a camera and a pencil to change them, and one button in the same corner to move between Profile and Settings. `view="settings"` draws the same card, shorter.
- **`mzizi-profile-tabs`:** the tab bar under it, the same on both pages: You, Interests, Activities and the app's own tab, or General, Notifications, Privacy and Security. Arrow keys, Home and End move between tabs. A row can open its section in place, with a way back, and focus returns to the row.
- **`mzizi-profile-parts`:** what goes inside: `ThemeChoice`, `DeviceList`, `OrganizationList`, `InterestPicker`, `ActivityPicker`, `AddressForm`, `AppList` and `WelcomeStep`. Each says in words when it is loading, saving, saved or failed.
- **Load the look:** these three carry no styling class. Load `styles/pattern/mzizi-profile.css` once in the app's global stylesheet, as with `mzizi-theme.css`. Without it they are plain.
- **`settings-layout`:** `SettingsLinkRow` (a row that opens something, with its value under the name) and `SettingsChoice` (one choice from a short list). `SettingsSection` gains `quiet` and `hideTitle`.
- **`app-switcher`:** `BUNDU_APPS` and `bunduAppsFor()` are the one list of apps, with their names and colours. Bundu Family shows only to people who belong to it.
- **`briefcase` icon**, for a work address.
- There is no Rust build of the new pages yet.

### Changed — `mzizi-profile-page-layout` takes the new card and tabs (2026-12-24, #866)

Pass `card` for a person's own profile. Without it the layout is still the public profile, now with the same tab bar and `mzizi-verified-badge`.

### Deprecated — `mzizi-profile-settings` (2026-12-24, #866)

It carries sample names and its own copy of each setting. Use `mzizi-profile-tabs` with `mzizi-profile-parts` and `settings-layout`.

### Fixed — the phone sidebar can be closed, and the switch keeps its shape (2026-12-24, #866)

- `mzizi-sidebar`: a Close button on phones, where a person using a keyboard or a screen reader had only Escape.
- `switch`: the theme's inset for controls no longer squeezes the thumb.
- `mzizi-bottom-nav`: five items fit inside the floating bar on a 360px phone.
- `mzizi-header`: the product's name stays on one line on a phone, a little smaller, and ends in "…" where it cannot fit.

### Changed — one header, one floating menu and one app shell for every product (2026-12-24, #866)

Refs #866, #487.

- **The main icon follows the brand:** `brand="nyuchi" | "mukoko" | "kweli" | "bundu" | "bundu-family"` on the header, sidebar and dashboard layout draws that brand's official mark, light or dark, through `app-brand-mark`, which gains the Bundu Foundation's round mark and Bundu Family's wild dog. `logo` still replaces it with a product's own.
- **`mzizi-header`:** draws the product's mark and name, the mineral strip (`mineralStrip`) and the sidebar button, with the sections in the middle and the one shown marked (`activeHref`). The icon group is now fixed: `icons={{ search, action, profile }}` always draws search, the product's own action, then profile, and `profile.unread` puts a mark on the profile button and reads it out. `pillActions` still works and is deprecated.
- **What an app will notice:** mzizi.dev's own four links no longer appear when `navItems` is left out. Pass the product's sections.
- **`mzizi-bottom-nav`:** floats by default, solid, over a fade that hides the page behind it. `variant="docked"` keeps the bar against the edge. New: `middle`, `showLabels`, `hideFrom`, `label`, and `BOTTOM_NAV_CLEARANCE` to keep the last row clear. The current item carries `aria-current="page"`. The Rust build matches.
- **`mzizi-sidebar`:** shows the product's name and `logo`, and `version` only when given (it printed `v4.0.1` in every product). Every product has one: the header's button is always drawn (`sidebarTrigger`). On a phone it slides over the page and closes when the person moves to another page; `sidebar="over"` on the layout, or `SidebarProvider overlay`, does the same at every size.
- **`mzizi-dashboard-layout`:** takes `logo`, `icons` and `version`, has one main landmark, brings its own `TooltipProvider`, and keeps the last row clear of the menu.

### Added — Bundu Family, in baobab (2026-12-24, #866)

`bundu-family` is a brand of its own in `/v1/brand` and in the stylesheet: `data-brand="bundu-family"` makes baobab, from the heritage palette, the primary. The mark is baobab itself (`#4E342E` on light, `#A1887F` on dark); buttons and text use its readable tone, `#4E342E` on light and `#D9CFCC` on dark. It is the second brand after `mzizi` to wear a heritage tone. The brand is version 4.2.0.

### Added — setting rows in `settings-layout` (2026-12-24, #866)

`SettingsRow` and `SettingsSwitchRow` draw a setting with its name, description and note, and one control. A switch row changes from anywhere on the row and is named by its label. `SettingsNavGroup` gives neighbouring sections a quiet label.

### Added — thirteen icons (2026-12-24, #866)

`cloud-rain`, `cloud-drizzle`, `cloud-snow`, `cloud-lightning`, `cloud-fog`, `cloud-moon`, `mic-off`, `camera-off`, `phone-off`, `pin`, `arrow-down-right`, `circle` and `circle-user`, drawn once for React, Astro and Rust.

### Fixed — an off switch can be seen, and only the current item looks current (2026-12-24, #866)

- `switch`: the off track is a grey that shows on a card. It was nearly the card's own colour.
- `sidebar`, `pagination`, `input-otp`: an item that is not current no longer carries `data-active="false"`, which the `data-active` styles also matched.
- `SidebarTrigger`: draws its own round, centred button. Its `data-slot` had taken it out of the theme's button rule, so it had no hover, focus ring or centring.

### Added — `mzizi-beta`: beta.mzizi.dev, a live test bed built in Rust (#804)

A new unpublished crate, `mzizi-rs/crates/mzizi-beta`, writes beta.mzizi.dev with the Mzizi Roots element tree and components inside the Roots docs shell, with no framework and no client script. It shows the Roots components in their states, the identity (mark, wordmark, mineral strip, icons) and the tokens, and checks every build: the Bundu floor and contrast from `tokens.css`, the pill rule, the shell and identity on every page (a failing page fails the build), which Roots components still lack the Mzizi look in Rust, and the Roots tests and `mz floor`. It deploys as the static-assets Worker `mzizi-beta` through Workers Builds: `main` to beta.mzizi.dev, other branches to preview URLs.

### Added — economy topics in `semanticIcons` (2026-12-14, #796)

Thirteen semantic names for the topics of an economy page, so `<Icon name="mining" />` works and a later change of glyph happens here once (#797):

- **Economy group:** `growth`, `money`, `markets`, `trade`, `mining`, `minerals`, `farming`, `tobacco`, `fuel`, `power`, `water`, `costOfLiving` and `government`.
- **No new glyphs:** each name draws Mzizi's own icon from the set, so the group stays in one style. First user: the Zim Economy dashboard (economy.travel-info.co.zw).

### Fixed — `/v1/brand` serves ink `primary` and `ring` and a gold default `brand-accent` (2026-12-24, #813)

The brand canon (`lib/tokens/brand.source.ts`) still gave `primary` and `brand-accent` as tanzanite and `ring` as cobalt, while the stylesheet and the design system ship ink and gold. `/api/v1/brand` and the Mzizi MCP's `get_tokens` serve the canon, so agents were told the wrong primary colour. The three rows now carry the stylesheet's values (`primary` and `ring` `#141413` / `#F5F5F4`, high contrast `#000000` / `#FFFFFF`; `brand-accent` `#7A5C00` / `#FFD740`, no high-contrast value) and usage notes, `accessibility.focusIndicator` describes the ink ring the components draw, and the brand is version 4.1.0, updated 2026-12-17. No CSS changes: only the status rows of `semanticColors` feed the stylesheet. `accent`, `border` and `input` still differ from the stylesheet and are left for #484.

### Fixed — React input, select and textarea radii match the registry spec (2026-12-24, #790)

`inputClasses` and `selectClasses` were `rounded-lg` (14px) and `textareaClasses` was `rounded-lg` too, while `componentSpecs.input` is a pill (9999), the select trigger is `rounded-full` and the textarea is `radius-xl` (17px). The React primitives now match the Astro input and the registry sources. The `react-button` and `react-input` comments name the 45px touch floor, not a 48px minimum.

### Added — `mzizi-update-prompt` has a small badge, `size="compact"` (2026-12-22, #859)

- One row: "Update available", the version, "Update" and "Later". The card stays the default, and a critical update always draws it.
- **Accessibility:** an update that can wait is announced politely and never takes focus. Only a critical update is an `alertdialog`, now described by its text, with focus on "Update".
- **Behaviour:** while hidden, the component renders an empty, visually hidden live region where it rendered nothing, so that showing it is announced. The React build's entrance is a class, not an inline style.

### Added — `design-system/`: the website headings, and no side stripe (2026-12-24, #838)

Refs #838. The design system saved in Claude follows registry 4.55.0.

- **Tokens:** `design-system/tokens.json` has a "Website headings" group, `site-display` to `site-h6`. The generator reads the sizes from the `data-mzizi-headings="site"` block of the shipped stylesheet, on a phone and from a tablet up. The app type styles are unchanged.
- **Brand book:** when to use the website headings, and that listing rows, place rows and the alert banner draw a full outline instead of a side stripe, as #841 ships them.
- `__tests__/design-system.test.ts` holds every website heading to the Bundu Order and to the numbers in the README.

## [4.55.0] - 2026-12-23

Releases the changes merged since 4.54.0 as the next minor (nyuchi/.github#80). Websites can opt in to bigger headings, seven more icons are Mzizi's own, the listing, place and alert cards lose their side stripe, and brand names in the demos take a capital.

### Changed — agent skills regenerated from `@nyuchi/mzizi-skills` 0.31.0 (2026-12-23, #838)

Refs #838. The design skill tells an agent to put `data-mzizi-headings="site"` on a website and to leave app screens alone, and counts 212 icons.

- **Changed:** the dependency is `^0.31.0`; `lib/skills.generated.ts`, the copies under `plugin/skills/` and `plugin-dev/skills/`, and the manifests that name the skills version follow.

### Changed — `mzizi-rs` crates 0.15.0: the new icons and the alert banner (2026-12-23, #838)

Every crate moves from 0.14.0 to 0.15.0, so `cargo add mzizi-roots` draws the 212-icon set and the alert banner without its side stripe.

### Added — website headings, `data-mzizi-headings="site"` (2026-12-22, #838)

- The owner (2026-12-22): "Headings need to be a bit bigger outdoor readable. Something's also some things don't have
  to move". A page or a subtree with `data-mzizi-headings="site"` takes bigger headings, and nothing else changes:
  on a phone display 39, display-sm 35, h1 35, h2 30, h3 27, h4 24, h5 21, h6 17px (39, not 42, so a long word
  still fits a 320px screen); from a tablet up the brand canon's website sizes,
  display 57, display-sm 48, h1 48, h2 36, h3 30, h4 24, h5 21px. All on the Bundu Order.
- None is smaller than bundu.org, nyuchi.com and mukoko.com drew on @bundu/ui 0.20.0, so the wordmarks beside the
  logos (h4 and h5) keep their size. `__tests__/bundu-order.test.ts` holds both.
- The owner chose "Sites only" (2026-12-23). App screens without the attribute keep today's headings, and body text, captions, controls and spacing do not move.
  The sizes are in `design-system/tokens.json` as `siteHeadings`.

### Fixed — the last lowercase wordmarks in components take a capital (2026-12-23, #861)

The owner ruled on 2026-11-23 that every brand wordmark takes an initial capital. A recheck found 28 components and three contract examples still showing the name in lowercase text.

- **Visible:** the sidebar, login, signup, splash, auth-layout, onboarding, profile, search and dashboard demos show `Mukoko` (was `mukoko`); `sidebar-15` shows `Bundu`; `ai-chat` says "Shamwari is thinking…", "How can Shamwari help you?" and "Ask Shamwari anything…".
- **Contracts and docs:** the `discover-shell` doc comment's example home label is "Mukoko Circles, home"; the `workspace-switcher` example mark is `Nyuchi console` (the muted suffix stays lowercase, as `BrandMark` draws it), the `discover-shell` example brand is `Mukoko Circles`, and two `brand-mark` clauses say "the Mukoko icon".
- Not breaking: ids, props, `app-switcher`'s `name` values and the Mukoko lockup SVGs keep their spelling.

### Security — domutils, es-toolkit and postcss-selector-parser at their patched versions (2026-12-23, #838)

Advisories published on 2026-12-23 failed the Security Audit on every branch. No component, token or API response changes.

- **domutils:** `css-select` 6 pins domutils 3, which is flagged and has no patched 3.x. It moves to 7.0.0, on domutils 4.1.2, for the contract runner and, by an override, for `svgo` (a build dependency of `astro`). `htmlparser2` 12 and `domhandler` 6 move with it, so one copy of each is installed. svgo's output is the same on css-select 6 and 7 for the 30 SVG files checked.
- **es-toolkit** 1.54.0 (through `recharts`; fixed in 1.53.1) and **postcss-selector-parser** 7.2.1 (through `shadcn`; fixed in 7.1.8), both inside the range their parent asks for.

### Changed — listing, place and alert cards drop the coloured side stripe (2026-12-22, #841)

The owner ruled on 2026-12-22 that a thick coloured stripe down one side of a row is not Mzizi styling. Three components drew one; they now draw quiet rows with a full 1px outline, as `mzizi-timeline` already does, and keep the mineral where it was already shown.

- **`mzizi-listing-card`** (`row` variant): no 4px mineral left border. The `mineralAccents` map is gone; the card keeps its `ring-1 ring-foreground/10` outline, the mineral shows in the category badge, and the row insets `px-3.5 py-3` (was `py-3 pr-4 pl-3`).
- **`mzizi-place-card`** (`row` variant): no 4px left border and no inline `border-left-color` style. The icon tile keeps the mineral accent; the row insets `px-3.5 py-3`.
- **`mzizi-alert-banner`** (`.tsx` and `.rs`, and the generated copy in `mzizi-brand`): the 3px mineral left border is a full 1px `border border-border`, and the inline `border-left-color` is gone. The tinted background, the coloured severity label and the details-button fill stay. The Rust contract test no longer allows a `border-left-color` inline style.
- Not breaking: no prop, variant, slot or API field changed. Other components that still draw a side stripe are not changed here.

### Added — seven more icons of Mzizi's own (2026-12-22, #839)

Refs #839. The set is 212 glyphs, from 205. `Brain`, `ChefHat`, `Cpu`, `Dna`, `FlaskConical`, `Ruler` and `Scale` drew
Lucide's until now; docs.mzizi.dev uses all seven.

- **Visible:** an app that imports one of those names from `@/lib/icons` draws Mzizi's icon from this release.
- **By name:** `brain`, `chef-hat`, `cpu`, `dna`, `flask`, `ruler` and `scale` in the Astro, React and Rust `Icon`.

### Changed — `design-system/`: the icon in a button is 17px (2026-12-22, #838)

Refs #838. The button rendition, its note and the brand book follow the Button pattern (#854). The README no longer names a component size that is off the Bundu Order.

### Fixed — `max-w-sm`, `max-w-lg`, `max-w-2xl` and the other container widths are wide again (2026-12-22, #838)

- The spacing ladder was registered as `--spacing-xs` to `--spacing-6xl`. Tailwind v4 reads `max-w-*` and `w-*` from
  `--spacing-*` before `--container-*`, so `max-w-sm` drew at 9px, `max-w-lg` at 24px and `max-w-2xl` at 49px in any
  app using this stylesheet (the drawer, empty state, data table and reader among them). Rungs that share a name with a
  container size now stay `--space-*` values only; `xxs`, `xs-plus`, `sm-plus`, `base`, `base-plus`, `xl-plus`,
  `2xl-plus` and the numeric steps are still utilities. A test keeps the clash out.

### Fixed — the Button pattern's default icon is 17px, like `size-4` everywhere else (2026-12-22, #838)

- `styles/pattern/mzizi-theme.css` drew an icon without a size class at 16px; it is now 17px, on the Bundu Order and the
  same as an icon in a tab or a menu item.

## [4.54.0] - 2026-12-22

Releases the changes merged since 4.53.0 as the next minor (nyuchi/.github#80). Stage three of the Bundu Order: Tailwind's numbered steps and the components' own sizes follow it, the default Switch thumb sits inside its track, and the design system and the Mzizi mark are current.

### Changed — agent skills regenerated from `@nyuchi/mzizi-skills` 0.29.0 (2026-12-22, #838)

Refs #838. The skills give the phone page title as 35px, say what each Tailwind step is from this release (`gap-4` is 17px), and install the plugins from mzizi-dev/mzizi-plugin.

- **Changed:** the dependency is `^0.29.0`; `lib/skills.generated.ts`, the copies under `plugin/skills/` and `plugin-dev/skills/`, and the manifests that name the skills version follow.

### Changed — `mzizi-rs` crates 0.14.0: the meta tile and bottom nav on the Bundu Order (2026-12-22, #838)

Every crate moves from 0.13.0 to 0.14.0, so `cargo add mzizi-roots` draws the same meta tile and bottom nav as the registry's React and Astro builds.

### Changed — `design-system/`: component renditions follow stage three of the Bundu Order (2026-12-22, #838)

Refs #838. The renditions still drew the sizes from before #850 and #851. **Visible:** gaps and padding inside the renditions grow by about 1px.

- **Changed, `bundle.css` and the component notes:** gaps 8 → 9px, side padding 16 → 17px, inner padding 4 → 5px, compact card 16 → 17px, checkbox 16 → 17px, tab icon 16 → 17px, switch 32 × 18.4 → 33 × 19px with a 17px thumb (as #852 ships it).
- **Published:** the artifact takes these and the stage-two sizes (#848) in one publish.

### Fixed — the default Switch thumb sits inside its track (2026-12-22, #838)

- With the Order's 17px thumb, the 18.4px track left the thumb 1px past the end when on. The track is now 19px high and the thumb travels 14px, which leaves 1px all round.

### Changed — Bundu Order stage three, part two: component sizes on the Order (2026-12-22, #838)

- 62 components under `components/registry` drop their off-Order bracketed sizes for the next Order value up:
  16→17, 20→21, 22→23, 26→27, 32→33, 52→53, 64→66, 76→77, 80→81, 100→101, 160→161, 200→201, 220→222, 250→251
  and 400→401 px, and the rem sizes 0.2 and 0.3→0.3125, 8→8.0625, 13→13.125, 32→32.0625 and -0.15→-0.1875.
- `lib/registry-source.generated.json` and the generated Rust tiles for the meta tile and bottom nav follow.
- Hairlines (1px), breakpoints and body and caption text stay as they are.

### Changed — Bundu Order stage three, part one: Tailwind's spacing steps on the Order (2026-12-22, #838)

Refs #838. The owner (2026-12-22): "The order should be moved and mzizi updated that happens now". Tailwind draws every spacing utility (`p-*`, `m-*`, `gap-*`, `space-*`, `w-*`, `h-*`, `size-*`, `inset-*`, `translate-*`) from a 4px step unless the theme names that step. The theme now names each step whose value is off the Order, rounded up to the next Order value, so the 4,000-odd component classes move without a file changing: 1 → 5px, 2 → 9, 2.5 → 11, 4 → 17, 5 → 21, 8 → 33, 9.5 → 39, 10 → 41, 11 → 45, 13 → 53, 15 → 61, 16 → 66, 20 → 81, 32 → 129, 40 → 161, 44 → 177, 50 → 201, 52 → 210, 64 → 257, 80 → 321. Steps already on the Order keep the multiplier. `shadow-2xl` is named too (offset 27, blur 51). **Visible:** most gaps and paddings grow by 1px, 16px icons draw at 17, 32px avatars at 33. Arbitrary values in brackets (`w-[...]`) and px literals are part two.

- `scripts/render-globals-css.ts`: `TAILWIND_STEPS`, emitted as `--spacing-<step>` in the `@theme inline` block; `SHADOW` gains `2xl`.
- `__tests__/bundu-order.test.ts`: each named step is on the Order and the nearest one above, and every Tailwind step up to 96 is either on the Order or named.

### Changed — `design-system/`: rebuilt on the shipped sizes, and published to the Design System artifact (2026-12-22, #808, #838)

Refs #808, #838. The design system on claude.ai was still the 4.2.0 copy, and this folder had fallen behind the components it describes. It is rebuilt here and published. The stage-two sizes (#848) came after that publish: they are in this folder and reach the artifact with the next one.

- **Changed, the generator:** `scripts/generate-design-system.ts` now reads type sizes, control heights, layer spacing, page widths and elevation from the shipped stylesheet (`mzizi-tokens-globals.css`), phone and desktop, instead of the type scale in `brand.source.ts`, which disagrees with what ships (display 72 against 42 / 48). New tokens: the `space-*` layers and page margins, `size-control` 42 / 36, `-sm` 42 / 33, `-lg` 49 / 42, `-xl` 56 / 49, `-dense`, `size-field` 45 / 36, the container widths, `measure`, `column-min` and `elevation-*`.
- **Changed, the brand book:** sizes follow the Bundu Order and the page margins 17 / 28 / 35 / 42; the large button is only for hero buttons and calls to action; the mark is the tree.
- **Changed, the renditions:** `bundle.css`, the component notes and previews draw what the primitives ship on touch and on a desktop (`data-density="desktop"` forces the desktop size), keep the 45px tap area, and use Mzizi's own glyphs.
- **Changed, the title:** `Mzizi`, with an initial capital (owner, 2026-11-23); `__tests__/design-system.test.ts` pins it.
- **Not moved:** the artifact stays at the address in `design-system/PUBLISHING.md`. It is live, so #808 needs no new address.

### Fixed — the Mzizi mark is the tree, not the seven-node network (Refs #808)

The registry's `mzizi-mark-{light,dark}` still drew the old network of seven nodes, while mzizi-site has carried the current mark (a tree whose roots mirror its crown) since 2026-11-04. Both SVGs are now generated from the site's master `public/brand/mzizi-mark.svg` with a fixed hematite per theme, and their PNGs re-rendered at 500px. File names and the shadcn install URLs are unchanged. `mzizi-badge.svg`/`.png` (the icon on a hematite disc) join `components/registry/assets/` and the design system's Logos group. The Logos notes, the two registry items' accessibility notes ("Strokes clear 4.5:1") and the design-system cover, which drew the node network as its pattern, now follow the tree.

## [4.53.0] - 2026-12-22

Releases the changes merged since 4.52.0 as the next minor (nyuchi/.github#80). Spacing, corners, page margins, headings, content widths and shadows follow the Bundu Order; on touch a standard control is drawn at 42px inside its 45px hit region, and 49px is for hero buttons and calls to action; the large desktop control is 42px; the components draw Mzizi's own icons; and the Claude Code and Codex plugins live in mzizi-dev/mzizi-plugin.

### Changed — agent skills regenerated from `@nyuchi/mzizi-skills` 0.27.0: Bundu Order sizes, 42px touch controls, own icons (2026-12-22, #838)

Refs #838. Agents reading the skills stop generating 49px and 56px buttons, a 4px corner and Lucide icons.

- **Changed:** the dependency is `^0.27.0`; `lib/skills.generated.ts` and the committed copies under `plugin/skills/` (`mzizi-design`, `mzizi-roots`, `mzizi-architecture`) follow, and the manifests that name the skills version say 0.27.0.
- **Fixed, `docs/sizes-and-density.md`:** the control heights table still said 49 / 49 / 56px on touch and 49px fields. It now lists 42 standard, 45 fields, 49 hero and call to action, and 56 extra large, with 28 / 33 / 36 / 42 / 49px on a desktop, and the 35px and 42px page margins.

### Changed — `mzizi-rs` crates 0.13.0: Mzizi's own icons in Rust, Bundu Order tokens (2026-12-22, #838, #839)

Every crate moves from 0.12.0 to 0.13.0, so `cargo add mzizi-roots` gets today's changes: `mzizi_roots::components::site_icon` draws one of Mzizi's 205 own glyphs, and `mzizi-tokens` carries the Bundu Order spacing, the 5px smallest radius and the 42 / 45 / 49 / 56px control sizes.

### Changed — Bundu Order stage two: type sizes, content widths, shadows and component tokens (2026-12-22, #838)

Refs #838. The owner (2026-12-22): "Cover everything" and "The order should be moved and mzizi updated that happens now". Every size is rounded up to a multiple of 3, a multiple of 7 or a prime, page layout to a multiple of 7. `__tests__/bundu-order.test.ts` now holds all of these. **Visible:** headings 1px larger at most steps, reading and wide columns 1 to 3px wider, shadows 1px deeper; body text and captions do not move.

- **Type (`--fs-*`, `/v1/brand` typography):** touch display 40 → 42, display-sm 34 → 35, h1 34 → 35, h3 22 → 23, h4 20 → 21; tablet and desktop display-sm 40 → 41; desktop h1 32 → 33, h3 20 → 21. `/v1/brand`: Display fluid minimum 40 → 42, H1 fluid minimum 32 → 33, H5 20 → 21. Body 17 / 15, captions 14 and the legacy opt-out are unchanged.
- **Widths, in 7s:** `--container-wide` 1280 → 1281px (80.0625rem), `--container-prose` 768 → 770px (48.125rem), `--measure` 832 → 833px, `--column-min` 256 → 259px, `--label-column` 144 → 147px. `--container-narrow` 672px was already in 7s. Breakpoints are not changed.
- **Shadows (`--elevation-*`):** md offset 4 → 5, lg 8 → 9, xl 20 → 21, inner blur 4 → 5, focus ring 4 → 5. 1px offsets stay (the hairline exception).
- **Component tokens (`componentTokens`):** sidebar 256 / 64 → 259 / 70, avatars 32 / 40 / 64 / 80 → 33 / 41 / 66 / 81, bottom nav 80 → 84, FAB 52 → 53, page max width 1280 → 1281, mineral strip 4 → 5px.

### Changed — control size set 42 / 45 / 49 / 56 on touch: extra-large 56px added, desktop large 41 → 42px (2026-12-22, #838)

Refs #838. The owner (2026-12-22): "42, 45, 49 and 56 these are the variables" and "Yes, 42 for both" (the desktop large control matches the touch standard control). **Visible:** large controls on a desktop grow by 1px; nothing else moves, since no component uses the new size by default.

- **Added, `spacing-control-xl`** (`--size-control-xl`, `h-control-xl`, `componentSpecs.button.heights.xl`, `button.heightXl`): 56px on touch, 49px on a desktop: the touch hero size, so phone and desktop share numbers (changed from 47 before release, 2026-12-22). Floored at 45px like `control-lg`. A variable only; 49px (`control-lg`) stays the hero and call-to-action size.
- **Changed, desktop `control-lg`:** 41 → 42px. The desktop set is 28 dense, 33 small, 36 standard, 42 large, 49 extra large.
- The contract evaluators' role tables and the segmented control's small-segment density row follow.

### Changed — touch controls drawn at 42px, 49px only for hero buttons and calls to action, fields 45px (2026-12-22, #838)

Refs #838. The owner (2026-12-22): "49 is lowered to 42 49 is only for hero buttons or CTA". On a touch screen the default, small and icon controls (`--size-control`, `-sm`, `-icon`) are now drawn at 42px, down from 49; the large size (`--size-control-lg`) is 49px, down from 56, and is for hero buttons and calls to action only. The tap region stays at the 45px Bundu floor: the `hit-area` pseudo-element now also covers `[data-slot="button"]`, so a link drawn as a button keeps it, and `buttonVariants` and `appButtonVariants` carry `hit-area`. Native fields and selects have no pseudo-element, so their box is their tap region and they draw at 45px. Desktop sizes are unchanged (36 / 33 / 41). **Visible:** buttons, tabs, inputs and selects on phones are 4 to 7px shorter; the site hero and the "Open in Mukoko" link stay at 49px.

- **Changed, the size roles:** `spacing-control`, `-sm` and `-icon` are no longer clamped to the 45px floor (the `hit-area` rule carries it); `spacing-control-lg`, `spacing-field`, `spacing-field-sm` and `spacing-touch` still are.
- **Changed, component specs** (`/v1/brand` `componentSpecs`, `lib/tokens`): button heights 42 / 42 / 42 / 49 (default, sm, icon, lg), input 45, tabs 42.
- **Changed, the contract evaluators** (`contracts/runner.ts`, `mzizi-rs/contract-eval`): the role table follows, and `min_height` judges the tap region where an element carries `hit-area`. Density rows for buttons and links read 42 on touch, fields and selects 45, the hero and open-in-app calls to action 49.

### Changed — icons drawn inside components now come from Mzizi's own set (2026-12-22, #839)

Step 2 of #839. 34 components carried their own inline 24px icons, copied from other sets; they now draw Mzizi's.

- **Changed:** the N4 gates, the N5 resilience banners, the page templates and the N7 shell import their icons from `@/lib/icons`, at the size and colour each had; lines are 1.75 wide. `native-select.astro` and `address-private-row.astro` read the paths from `site-icons`. The components declare `mzizi-icons`, so installing one brings its icons.
- **Fixed:** five of the old drawings were cut off or incomplete: "sensitive content" in `mzizi-content-gate`, "revoked" in `mzizi-did-gate`, "sync error" and "offline" in `mzizi-sync-status`, and "offline" in `offline-banner`. The verified badge in `org-profile-page` had an unreadable tick.
- **Added:** `__tests__/icons.test.tsx` fails if a component draws an icon by hand. Other companies' marks (X, LinkedIn, GitHub, Google) stay as they are.

### Changed — tokens on the Bundu Order: spacing ladder, smallest radius 5px, page margins 17 / 28 / 35 / 42 (#829)

Refs #829. The owner (2026-12-22): "The Bundu order and mzizi need to align", "all of mzizi needs to adopt it". The number rule in `lib/tokens/roles.source.ts` (every spacing or size value a multiple of 3, a multiple of 7 or a prime, page layout in 7s) now holds for the token sources, and `__tests__/bundu-order.test.ts` fails when one breaks it. Stage one of the Order audit; the components, type sizes, page widths and shadows follow in their own pull requests. **Visible:** spacing on every site that reads these tokens moves by 1 to 5px.

- **Changed, the spacing ladder** (`--space-*`, `/v1/brand` `spacing`, every platform file): `xs` 4 → 5, `sm` 8 → 9, `sm-plus` 10 → 11, `base` 16 → 17, `base-plus` 20 → 21; the page rungs to multiples of 7: `xl` 32 → 35, `xl-plus` 40 → 42, `2xl` 48 → 49, `3xl` 64 → 70, `4xl` 80 → 84, `5xl` 96 → 98, `6xl` 128 → 133. `xxs` 2, `xs-plus` 6, `md` 12, `lg` 24 and `2xl-plus` 56 were already on the Order.
- **Changed, the smallest radius:** `--radius-xs` 4 → 5px (owner: "Make it 5"); the radii are 5 / 7 / 12 / 14 / 17 and a pill. `brandMeta.radii`, `Radius::XS` in Rust and the Swift, Kotlin, ArkTS, Python and React Native files follow; `styles/globals.css` derives it as `calc(var(--radius-unit) - 2px)`.
- **Added, the page-margin scale:** `--space-page-x-lg` 35px and `--space-page-x-xl` 42px beside `--space-page-x` 17 and `--space-page-x-wide` 28 (owner: "Use from 17-42 all option are variables"). The existing two keep their meaning.
- **Changed, the containers:** `.container-custom` is 17 / 28 / 35 / 42px at 0 / 40 / 64 / 80rem (was 24 / 32 / 40), and `.container-narrow` and `.container-prose` 17 / 28 / 35. The `docs-shell` header, main column and footer step up the same scale.
- **Changed, `lib/tokens` component tokens:** page margin 20 → 17 (`--space-page-x`), card padding 16 → 21 (the cards layer), badge padding 8 → 9 (`--space-pill-x`).
- **Not changed:** the `data-mzizi-sizes="legacy"` block, which restores pre-2026-11-01 sizes on purpose; the agent skills text, which is authored in mzizi-dev/agent-tools and still says 4px for `xs`.

### Changed — the Claude Code and Codex plugins live in mzizi-dev/mzizi-plugin (2026-12-22, #843)

Owner request, 2026-12-22. The `mzizi` and `mzizi-dev` plugins have a repository of their own, [`mzizi-dev/mzizi-plugin`](https://github.com/mzizi-dev/mzizi-plugin), which takes each `@nyuchi/mzizi-skills` release by itself.

- **Changed:** install with `/plugin marketplace add mzizi-dev/mzizi-plugin`, or `codex plugin marketplace add mzizi-dev/mzizi-plugin`. The plugin names are the same.
- **Changed, existing installs:** `.claude-plugin/marketplace.json` and `.agents/plugins/marketplace.json` point at the new repository, so a plugin installed from here updates to `mzizi` 1.12.0 and `mzizi-dev` 0.3.0 with nothing to do. Checked in Claude Code 2.1.354 and Codex 0.179.0.
- **Changed:** the README and the two AI instruction documents give the new address.
- **Not changed yet:** `plugin/` and `plugin-dev/` stay, though nothing installs them, because the Claude plugin directory's submission reads `plugin/`.
- **Site/docs/skills impact:** docs.mzizi.dev (toolchain/skills, toolchain/connect), mzizi.dev (skills page, llms.txt) and the next `@nyuchi/mzizi-skills` follow.

### Changed — `@/lib/icons` draws Mzizi's own icons, not Lucide's (2026-12-22, #839)

Owner, 2026-12-22: "We need to use our own when ever we can and add any that are missing atm". Every icon a registry component imports is now Mzizi's own drawing: soft, rounded, on a 24px grid at 1.75 weight (Lucide draws at 2, so icons read slightly lighter).

- **Added:** 136 glyphs in `site-icons`, 205 in all, for the Astro and React `Icon` and for `@/lib/icons`.
- **Changed, `mzizi-icons`:** exports the set under the names Lucide uses, aliases and `…Icon` forms included, so `import { Bell } from "@/lib/icons"` needs no edit. The props are the same. A name Mzizi has not drawn still answers with Lucide's icon, and a `Lucide`-prefixed name (`LucideBell`) is always Lucide's. Each icon carries `data-icon="<glyph>"`; it no longer carries Lucide's `lucide lucide-<name>` classes, so a stylesheet that selected those must select `data-icon`.
- **Changed, twelve existing glyphs redrawn:** `search`, `external`, `code`, `workflow`, `trending-up` and `history` matched an open-source set too closely to call our own; `more` has larger dots; `wallet` was a payment card, which is now `credit-card`, and is drawn as a wallet. `heart` and `sparkle` now fill the box like their neighbours, `sparkle` and `layers` sit on centre, and `log-out` points out to the right instead of back to the left.
- **Added, Rust:** `mzizi_roots::components::site_icon` renders one glyph and `site_icons` holds the set. The `site/icon` contract is 1.1.0: it names the Rust build, and its class clauses say `contains`.
- **Added:** `pnpm icons:sync` (and `:check`) writes the React and Rust builds from `site-icons.ts`, with the React names in `lib/icon-names.source.ts`. `__tests__/icons.test.tsx` fails if a component imports `lucide-react` or an icon Mzizi has not drawn.
- **Fixed:** `mzizi-event-card` imported from `lucide-react` directly; it now installs `mzizi-icons`. `mzizi-icons` declares the `lucide-react` it falls back to.

## [4.52.0] - 2026-12-22

Releases the changes merged since 4.51.0 as the next minor (nyuchi/.github#80). The headline fixes: desktop controls are drawn at their size roles instead of the hit-region floor (#829, #806); `BrandMark` and `nyuchi-logo` write Nyuchi, Mukoko and Kweli with an initial capital, and the agent skills say the same (`@nyuchi/mzizi-skills` 0.26.0, plugin 1.11.0); `site-icons` box glyphs get rounded corners; and `docs-shell`, `site-head-meta`, `site-seo`, `reading-time`, `server-problem` and `server-m2m` are added. Nothing is breaking.

### Changed — agent skills regenerated from `@nyuchi/mzizi-skills` 0.26.0: wordmarks take an initial capital (2026-12-22, #832)

Closes #832. `@nyuchi/mzizi-skills` 0.26.0 carries the owner's 2026-11-23 ruling into the agent instructions.

- **Changed:** the dependency is `^0.26.0`; `lib/skills.generated.ts`, `plugin/skills/*` (`mzizi-design`, `mukoko-design`) and `plugin-dev/skills/digital-hygiene` follow. `mzizi-design` now says every wordmark takes an initial capital (Nyuchi, Mukoko, Shamwari, Bundu, Kweli), and `mukoko-design` says the wordmark is Mukoko while its lockup files stay byte for byte from mukoko-news. The plugin descriptions name 0.26.0.
- **Changed, plugin versions:** `mzizi` 1.11.0 (was 1.10.0) and `mzizi-dev` 0.2.0 (was 0.1.0), so installed copies update. The plugins carry no token files: their components and tokens come live from the Mzizi MCP, which is still pinned to registry commit `5a9c960` (2026-11-28), so the 2026-12-22 desktop control-height fix reaches plugin users only when that pin moves (mzizi-dev/agent-tools `mzizi-mcp/registry.pin.json`).
- **Not changed:** the skills text itself (authored in mzizi-dev/agent-tools).

### Security — `parse5` 8.1.1 so Security Audit passes (2026-12-22)

A `pnpm.overrides` entry holds `parse5` at `>=8.1.1`, clearing GHSA-wp8c-jm64-5g84 (high, denial of service). It comes in through `jsdom`, a test dependency; the patched release stays on major 8.

### Fixed — desktop layouts: drawn sizes off the hit-region floor, button and docs-shell spacing on the layer tokens (2026-12-22, #829, #806)

- `docs-shell.css`: the header height, menu trigger and the brand, header, sidebar, footer and skip links drew at `--target-floor`, which the desktop density block lowers to 24px (a hit region, not a size). They now read `--size-control`, `--size-control-icon` and `max(var(--target-floor), var(--control-floor))`, so nothing is drawn under 28px on a desktop and the header holds its pill action group.
- `mzizi-theme.css`: the button's padding and icon gap read `--space-control-x`, `--space-control-gap` and their dense steps instead of raw rem; resets carry `mzizi-spacing-exempt` comments. `docs-shell.css`: the `padding: 0 var(--space-*)` shorthands are `padding-inline`, and the list and screen-reader resets carry exemptions. Clears the 14 `mz floor` findings of #806.
- `discover-shell` (astro, tsx): the keyboard-help keys inset with the pill layer (`px-pill-x`), not the 17px page edge.

### Changed — Nyuchi site link is the www host (2026-12-04, #772)

Closes #772. Public links to the bare nyuchi.com host (the README, the sample data and the brand source url) now point at <https://www.nyuchi.com>, the primary site. Documentation and link metadata only: no change to any API response, token value or published package behaviour.

### Changed — December Dependabot batch: Radix UI, Base UI, Tailwind, Wrangler and tooling (2026-12-21)

The twelve open Dependabot updates land together. All are minor or patch; the lockfile keeps the repository's seven-day cooldown, so it takes the versions Dependabot proposed. No component API changes.

- **Components:** the `radix-ui` group (28 packages, `radix-ui` 1.6.7 to 1.8.4, was #818), `@base-ui/react` 1.7.0 to 1.9.0 (was #822), `recharts` 3.10.1 to 3.11.3 (was #827), `@hookform/resolvers` 5.9.1 to 5.9.2 (was #825), and the tailwind group (`tailwindcss` 4.3.5, `tailwind-merge` 3.7.3, was #820).
- **Tooling:** `wrangler` 4.143.0 to 4.173.1 (was #823), `typescript-eslint` 8.75.0 (was #824), the testing group (`vitest` 5.1.2, `jsdom` 30.1.3, was #819), the types group (`@types/node` 26.6.12, `@types/react-dom` 19.3.0, was #821) and `domutils` 4.1.2 (was #826).
- **CI:** `nyuchi/.github` `next-version` action and `reusable-auto-tag.yml` workflow 0.54.0 to 0.55.0 (was #816 and #817).

### Changed — `react` 19.3.1 and `sanitize-html` 2.18.2 (2026-12-21)

The two open Dependabot updates land together. `react` and `react-dom` move from 19.2.8 to 19.3.1 and `@types/react` from 19.2.18 to 19.3.3 (was #781). `sanitize-html` moves from 2.18.1 to 2.18.2, in the dependency floor and in `pnpm.overrides`, and `@types/sanitize-html` from 2.16.1 to 2.16.2 (was #784). All minor or patch; the lockfile keeps the repository's seven-day cooldown, so it takes the versions Dependabot proposed rather than newer ones published this week. No component API changes.

### Security — `vite` 8.3.7 and patched `semver` so Security Audit passes (2026-12-21)

`pnpm audit` on `main` now fails on three findings that were published after the last green run: critical GHSA-p4f5-76q4-ffq7 (`vite` >=8.3.0 <8.3.7, network-exposed dev server RCE) and moderate GHSA-rfgr-cjwv-66j6 (`semver` 7.8.5 via `next>sharp` and 6.3.1 via `@vitejs/plugin-react>@babel/core`, ReDoS in range parsing). The `vite` floor and override move to >=8.3.7, the same patch Dependabot opened in #807, and the lockfile takes 8.3.7. Two `pnpm.overrides` entries hold each `semver` major at its patched release (`semver@>=7.0.0 <7.8.6` to `^7.8.6`, `semver@>=6.0.0 <6.3.2` to `^6.3.2`), so Babel keeps semver 6. Build tooling only: no change to any shipped component. Refs #810.

### Changed — `site-icons`: box-shaped glyphs get soft, rounded corners (2026-12-15, #795)

Eighteen glyphs in the shared Icon set drew frames and containers with square corners, so they looked harder than the rest of the set (`external`, `building`, `newspaper`) and than the Lucide icons `mzizi-icons` re-exports. Each frame now turns its corners with a 2px arc, 1.5px on the 7px `grid` tiles and 1px on small details (the clipboard clip, the trash lid handle). Same 24px grid, 1.75 weight and footprint, so nothing that places an icon moves:

- **Rounded:** `home`, `calendar`, `truck`, `bag`, `panel-left`, `log-out`, `book`, `inbox`, `wallet`, `file`, `message`, `clipboard`, `server`, `trash`, `image`, `mail`, `grid`, `copy`. `mail`'s flap now starts at the end of the corner arc (y 8, was 7).
- **Left sharp on purpose:** points that are the shape itself (`star`, `shield`, `shield-check`, `warning`, `badge-check`, `sparkle`), arrows, chevrons and the file's folded corner.
- **The rule is written down** in the `site-icons.ts` header, so a new glyph follows it.
- **Builds:** the Astro and React `Icon` (`site-icon`) both draw from `ICON_PATHS`, so both change; `@bundu/ui` picks it up when mzizi-dev/packages-npm bumps its registry pin. There is no Rust build of the Icon set yet (`contracts/site/icon.contract.json` has `rs: null`).

### Added — `docs-shell`: the Bundu technical sites' frame on Mzizi Roots (#803)

The Rust sibling of the `@bundu/ui` Starlight shell, built on the `mzizi-roots` element tree with no Dioxus (#802). It renders a skip link, the one vertical mineral strip, a header (menu button, brand, section links, one action group), a sidebar of labelled groups (a popover below 50rem, in place from it), `<main>` and a footer. Unstyled per #708; `styles/pattern/docs-shell.css` (built to `dist/docs-shell.min.css`) is the look, reading tokens only, with the Bundu floor's layer tokens for spacing (`--space-control-between` between controls, `--space-control-x` inside them, `--space-page-x` at the page edge, `--leading-floor` for body). Links pass through `safe_link`; the header takes at most 6 links and the footer 4 columns of 8. The unstyled gate (`__tests__/unstyled/styling-scan.ts`) no longer reads the `mineral-strip` slot or the `data-mineral` attribute as a brand reference: the owner ruled on 2026-12-14 that the mineral strip is a branding choice, and `data-mineral` was already a sanctioned attribute (docs/unstyled/decisions.md).

### Changed — `BrandMark` and `nyuchi-logo` write the wordmark with an initial capital (2026-12-13)

The owner's ruling of 2026-11-23 (#752) now reaches the rendered components, as the owner asked on 2026-12-13 (#792). Closes the "Not changed here" note of #752 for the components.

- **`app-brand-mark`** (Astro and React): the wordmark reads Nyuchi, Mukoko and Kweli, without the `lowercase` class, and the mark's alt text is the capitalised name. The `brand` values stay `nyuchi`, `mukoko` and `kweli`.
- **`nyuchi-logo`**: the wordmark and alt text read Nyuchi; a suffix shows as written.
- **Contract `app/brand-mark` 1.4.0**: the summary, the alt and text checks and the Kweli tagline example (`Mukoko · Africa`) follow.
- **Not changed here:** `plugin/skills/mzizi-design` and `plugin/skills/mukoko-design` still say lowercase; they follow `@nyuchi/mzizi-skills` in mzizi-dev/agent-tools. `@bundu/ui` follows with a registry pin bump (mzizi-dev/packages-npm#168).

### Added — `site-head-meta`, the `<head>` metadata of a marketing page, contract `site/head-meta` (2026-12-12)

The shared `HeadMeta` the Bundu marketing sites kept in a workspace package (`layout-meta` in bundu-labs/marketing, which is being split into one repo per site, bundu-labs/marketing#322), now upstream with a contract, an Astro build and a React build:

- **`site-head-meta`** (`n6-pages`): the canonical link, feed links, title, description, robots, Open Graph, Twitter card and article metadata, and the site's Organization and WebSite JSON-LD plus per-page blocks. Site-wide values come in a `brand` prop, so nothing in it names a brand.
- **Changed from the workspace copy:** `ogType` defaults to `website` and `noIndex` to `false`; JSON-LD escapes `<` as `\u003c`, so a string in it cannot close the script element.
- **Contract:** `contracts/site/head-meta.contract.json` (1.0.0), with three states. The site family now has 9 contracts. `<title>` carries `data-slot="head-meta"`, since the runners skip `link` and `meta` when finding the root.
- **Counts:** `registry.json` 697 to 698 items (505 `registry:ui`).

### Added — `site-seo` and `reading-time`, the page helpers the Bundu marketing sites shared (2026-12-11)

Two brand-free `registry:lib` items, so `@bundu/ui` can ship what bundu.org, nyuchi.com and mukoko.com kept as workspace packages in bundu-labs/marketing, which is being split into one repo per site (bundu-labs/marketing#322):

- **`site-seo`** (`n6-pages`): Schema.org JSON-LD builders, `breadcrumb`, `faqPage` and `articleLd` (Article, NewsArticle or BlogPosting). The publisher is an argument. The breadcrumb item type is named `SeoBreadcrumbItem`, so it does not clash with `site-breadcrumbs`.
- **`reading-time`** (`n2-primitives`): `countWords` and `readingTimeMinutes` for Markdown bodies.
- **Counts:** `registry.json` 695 to 697 items.

### Security — `mongodb` and `css-what` raised past new advisories (2026-12-11)

`pnpm audit` failed on `main` again, which blocks every commit through the pre-commit hook. The `mongodb` dev dependency (used only by `scripts/push-samples.ts`) now requires >=7.9.1, and a new `pnpm.overrides` entry requires `css-what` >=8.1.0 (astro's svgo). Build tooling only: no change to any shipped component.

### Security — dependency overrides raised past new advisories (2026-12-08)

`pnpm audit` failed on `main` on advisories published since its last green run. The `pnpm.overrides` now require `cross-spawn` >=7.1.2 (eslint's, Windows command and argument injection), `minimatch` >=11.0.8, `ws` >=8.23.1 (miniflare's, pong flood), `dompurify` >=3.5.0 (`SAFE_FOR_TEMPLATES` bypass) and `terser` >=5.51.3 (sourcemap leak). Build tooling and the sanitizer only: no change to any shipped component.

### Added — `server-problem` and `server-m2m`, the TypeScript server helpers for problem responses and machine tokens (2026-12-08)

Two `registry:lib` items in `n4-safety`, so `@bundu/server` 0.2.0 (mzizi-dev/packages-npm#164) builds them from here like the other `server-*` helpers:

- **`server-problem`:** RFC 9457 `application/problem+json` responses. A status outside 400–599 throws, extensions cannot overwrite the standard members, and a `__proto__` key is kept as data.
- **`server-m2m`:** WorkOS machine-to-machine bearer-token checks on Web Crypto alone: RS256 only, issuer, audience, expiry with leeway and an optional organization allowlist. The JWKS is cached, an unknown key refetches at most once per cooldown, cached keys keep working through a failed refresh for up to 24 hours, and a key or configuration failure answers 503 rather than 401.
- **Counts:** `registry.json` 693 to 695 items.
- **Not changed:** `mzizi-roots-server`. The Nyuchi Servers API already verifies these tokens in Rust; a shared crate waits for a second Rust caller.

### Changed — TypeScript is capped at v6 and Dependabot ignores TypeScript 7 (2026-11-28, #759)

The registry's TypeScript is capped at `^6.0.3`. Dependabot ignores TypeScript major version 7 until the org adopts it by hand. Build tooling only: no change to any shipped content or API response.

### Changed — agent skills regenerated from `@nyuchi/mzizi-skills` 0.25.0: `mz add` and `mz floor` (2026-11-28, #762)

Closes #762. `@nyuchi/mzizi-skills` 0.25.0 teaches the one Rust binary, `mz`.

- **Changed:** the dependency is `^0.25.0`; `lib/skills.generated.ts` and `plugin/skills/*` (`mzizi-roots`, `mzizi-design`, `mzizi-architecture`) say `mz add`, `mz floor` and `pnpm exec mz explore` where they said `mzizi add`, `mzizi check` and `fundi`.
- **Not changed:** the skills text itself (authored in mzizi-dev/agent-tools). The api.mzizi.dev skills pin follows in its own change.

### Changed — staging wording removed (2026-11-28)

The release workflow comments, AGENTS.md and CONTRIBUTING.md no longer describe a `staging` branch; the repo is trunk-based. No behaviour changes.

## [4.51.0] - 2026-11-28

Releases the two changes merged since 4.50.0 as the next minor (nyuchi/.github#80): the `app-nav` trailing-slash trim runs in linear time (#766), and the Rust crates move to 0.12.0 so APCA in `mzizi-tokens` reaches crates.io (#764). Nothing is breaking.

### Fixed — `isCurrentHref` in `app-nav` trims trailing slashes in linear time (2026-11-28, #766)

Closes #766. `components/registry/n7-shell/app-nav.ts` trimmed trailing slashes with `/\/+$/`, which CodeQL flags (js/polynomial-redos) because it backtracks quadratically on a long run of slashes that does not end the string. It is now a scan from the end; the result is unchanged. `lib/registry-source.generated.json` is regenerated, and `__tests__/lib/app-nav.test.ts` covers the behaviour and a 200,000-slash path. The generated copy in `mzizi-dev/packages-npm` (`packages/bundu-ui/src/app/nav.ts`) follows its own sync from the next registry release.

### Changed — the Rust crates move to 0.12.0 so APCA in `mzizi-tokens` reaches crates.io (2026-11-28, #764)

Closes #764. `mzizi-tokens` gained its `apca` module in #746 (2026-11-22), but the workspace stayed at 0.11.0, which is already on crates.io, so the publish run uploaded nothing. The workspace version and the path-dependency versions in `mzizi-rs` move from 0.11.0 to **0.12.0**, the next minor the crate policy allows, and the `mzizi-roots` and `mzizi-ui` READMEs name `0.12`. Only `mzizi-tokens` changed in code; the other crates are re-released at the shared version. `mzizi-rs/Cargo.lock` also moves `url` 2.5.8 to 2.5.9 (RUSTSEC-2026-0592, stack overflow in `Url::origin()`) and `rustix` to 1.1.6 or later (RUSTSEC-2026-0486), so the audit job passes without an ignore.

## [4.50.0] - 2026-11-28

Releases the four changes merged since 4.49.0 as the next minor (nyuchi/.github#80): keyboard help and title rules join the Bundu floor with APCA in `mzizi-tokens` (#746), wordmarks take an initial capital (#752), and the plugin commands, agent notes and MCP system prompt say `mz add` (mzizi-cli 0.14.1 and 0.15.0). Nothing is breaking.

### Changed — the MCP system prompt, the Astro notes and RFC-roots say `mz add` (mzizi-cli 0.15.0, 2026-11-24)

Closes #756. The CLI is one binary, `mz` (mzizi-dev/mzizi-cli 0.15.0). `content/doctrine/ai-instructions/nyuchi-mcp-system-prompt.mdx` (and `lib/doctrine.generated.ts`, regenerated), the comments in `lib/astro.ts`, `scripts/validate-registry.mjs` and `vitest.astro.config.ts`, and `docs/roots/RFC-roots.md` say `mz add --target astro` where they said `mzizi add --target astro`. Not changed: `plugin/skills/*` and `lib/skills.generated.ts`, which are generated from the published `@nyuchi/mzizi-skills` and follow its next release (agent-tools#449).

### Changed — the plugin's commands and the agent notes say `mz add` (mzizi-cli 0.14.1, 2026-11-23)

The Mzizi CLI is one Rust binary, `mz` (npm `@nyuchi/mzizi-cli`, crates.io `mzizi-cli`). `plugin/commands/component.md`, `plugin/commands/scaffold.md`, `plugin/agents/fundi.md` and `AGENTS.md` now say `mz add <name> --target astro` where they said `mzizi add`. Not changed on purpose: the plugin skills copies (`plugin/skills/*`), `lib/*.generated.ts` and `openapi.yaml` still say `mzizi add`; they follow the `@nyuchi/mzizi-skills` release and the API's own generation, so they move with those. `mzizi` still works as a deprecated name of `mz`.

### Changed — wordmarks take an initial capital; no "sister brands"; Shamwari is open-weight AI (2026-11-23, #752)

Three owner decisions, 2026-11-23: brand wordmarks take an initial capital (Mukoko, Nyuchi, Shamwari, Bundu, Mzizi, Kweli), as Mzizi's `foundations/typography` already says; there are no "sister brands" (the Bundu ecosystem has pillars, and under them initiatives, projects and the Mukoko apps); and Shamwari is "open-weight AI", not "sovereign AI". Code identifiers keep their own spelling: item `name`s, package names, domains, slugs, CSS classes and JSON keys are unchanged.

- **`/v1/brand` (`lib/tokens/brand.source.ts`).** `voiceAndTone.doList` now says to write every wordmark with an initial capital and to keep code identifiers in their own spelling; `dontList` says not to write wordmarks in lowercase or in capitals. The `bundu` row says "open-weight AI" for Shamwari and no longer calls anything a sister brand. The `shamwari` row's `role` is "AI companion with open weights" (was "Sovereign AI companion"). The `nyuchi`, `shamwari`, `bushtrade`, `lingo` and `kweli` descriptions write Mukoko, Nyuchi and Kweli with a capital. Text only: no field, key, mineral or URL changes.
- **Registry item titles.** `scripts/generate-item-metadata.mjs` capitalises the wordmark in a title, so `mzizi-listing-card` titles as "Mzizi Listing Card" (was "mzizi Listing Card"). 170 titles in `registry.json` change; no `name` changes.
- **Doctrine.** `documentation/brand-guidelines` drops the rule that lowercase is reserved for the lockup and that Mukoko is always lowercase, and no longer calls sodalite "a sovereign machine mind". `genetic-code-conventions/seven-minerals` says Shamwari is the AI with open weights. Several doctrine pages write the wordmarks with a capital. `lib/doctrine.generated.ts` is regenerated.
- **Contributor rules.** `AGENTS.md`, `CONTRIBUTING.md`, the pull request template, `design-system/README.md` and the design-system asset READMEs say wordmarks take an initial capital. `AGENTS.md` records the no-"sister brands" and open-weight-AI rulings. `README.md` drops "sister brands" and "Sovereign AI companion".
- **Not changed here.** `plugin/skills/mukoko-design` and `plugin/skills/mzizi-design` still say the wordmarks are lowercase: they are generated from `@nyuchi/mzizi-skills` and follow when those skills are fixed in `mzizi-dev/agent-tools`. `BrandMark` (`app-brand-mark`, `.astro` and `.tsx`) and `nyuchi-logo` still render the wordmark in lowercase; a rendered lockup change is a component release and waits for the owner. The `wallet` row's "MUKOKO tokens" is unchanged, pending a ruling.

### Added — keyboard help and title rules join the Bundu floor; APCA in `mzizi-tokens` (2026-11-22, #746)

- **Keyboard help is a floor clause** (owner, 2026-11-22; from bundu-labs/bundu-standards#151). `BUNDU_FLOOR.keyboardHelp`: every page of every Mzizi site and app exposes keyboard help, visible in the page, reached with Tab, naming Tab, Shift+Tab and Enter (and every shortcut the page defines), linking to the accessibility statement, after a skip link that is the first focusable element; no `accesskey`, no single-key shortcut; where the help is a panel, `?` opens it. `DiscoverShell` 1.1.0 (contract, `.astro`, `.tsx`) renders it in the footer and cannot omit it (new optional prop `accessibilityHref`, default `/accessibility/`); a shell contract that lacks the check fails `__tests__/bundu-floor.test.ts`. **Not breaking:** the footer gains a paragraph.
- **Titles repeat nothing.** `BUNDU_FLOOR.titles`: a page's title is `<page> — <site>` (an em dash) (the site name alone on the home page) with no word in both halves, the organisation name aside; the `h1` does not repeat the site name; a heading does not restate its parent. Held on every title in the contract fixtures.
- **Nine chrome tokens** (`--border-width`, `--border-width-strong`, `--ring-width`, `--ring-offset`, `--measure`, `--column-min`, `--label-column`, `--tracking-eyebrow`, `--offscreen`) in the generated `globals.css` and `styles/pattern/tokens.css`, from `CHROME` in `scripts/render-globals-css.ts`: the page chrome a public site needs that no other ladder held (a rule's width, the 3px focus ring and its offset, the 52rem reading column and its relatives, the eyebrow's tracking, where a skip link waits). Requested by bundu-labs/bundu-standards#158, whose page CSS holds no literal value. Additive.
- **`apca` and `wcag_contrast` in `mzizi-tokens`** (Rust), with `APCA_BODY`, `APCA_NON_BODY` and `APCA_UI`: the same APCA-W3 0.1.9 the token build uses, so a Rust site can check its own colours. Generated by `scripts/sync-tokens.ts`; tested against the reference values (black on white Lc 106.04).

## [4.49.0] - 2026-11-21

Releases staging to main for the last time, as the next minor above 4.48.x. The wallet gate says "Web3" again and the doctrine no longer names mzizi_db (#741); staging is retired.

### Changed — staging is retired; pull requests target main (2026-11-21)

Staging is retired (owner, 2026-11-21): every pull request targets `main`, and the org release-version check treats this repo as a trunk repo once the `staging` branch is gone. Dependabot now targets `main`. This release lands staging's last commits on main.

### Fixed — the wallet gate says "Web3" again, and the doctrine no longer names mzizi_db (2026-11-21)

- **Wallet gate.** The sign-in prompt reads "Connect your wallet to access Web3 features." again. #733 had dropped "Web3" under a term rule that does not apply to Mzizi: Mzizi components and the Mzizi language support Web3 for the projects that use them (owner, 2026-11-21).
- **Doctrine.** The transcription strand said doctrine is stored in `mzizi_db`. Nothing in Mzizi reads that database; doctrine is versioned files under `content/doctrine`, served by api.mzizi.dev and the Mzizi MCP. The page now says so.

## [4.48.0] - 2026-11-20

Releases staging to main as the next minor above 4.47.0. The last floor sweep lands: every interactive element meets the 45px touch and 24px desktop hit floor, the `HIT_AREA_GAPS` excuses are gone, and controls drawn 40px move to the 41px control size (#735). The Rust crates publish at 0.11.0 so that sweep reaches crates.io (#738). Nothing is breaking.

### Changed — the Rust crates move to 0.11.0 so the floor sweep reaches crates.io (2026-11-20, #738)

Ships in the next minor. The workspace version and the path-dependency versions in `mzizi-rs` move from 0.10.0 to **0.11.0**, the next minor the crate policy allows, and the `mzizi-roots` and `mzizi-ui` READMEs name `0.11`. 0.10.0 is already on crates.io and a published version cannot be re-uploaded, so without this the Rust changes in #735 (the empty `HIT_AREA_GAPS` list in the contract evaluator, and the regenerated `mzizi-ai-context`, `mzizi-docs-engine`, `mzizi-success-screen` and `mzizi-connectivity-bar` copies that state the 45px touch and 24px desktop floor) would not publish. No API changes.

### Fixed — the last floor sweep: every interactive element meets the 45px touch and 24px desktop hit floor, and nothing states a lower floor (2026-11-20, #735)

Ships in the next minor. Nothing here is breaking: class names, tokens and props are unchanged, and the only moves are to sizes the floor already requires.

- **The `HIT_AREA_GAPS` excuses are gone.** The list in `contracts/runner.ts` and `mzizi-rs/contract-eval/contract_eval.rs` is empty. The 36 entries were stale for 31 rows, which already pass; the five that did not now meet the floor: the app info tip draws 28px on a desktop (was 20), the app page header's docs pill draws 28px with a 45px touch region (was 24), the Discover breadcrumb and meta-list links draw 28px on a desktop (were 24), and the site social icon link keeps a 45px touch region (was 36). The contracts and their Astro and React builds say the same.
- **Drawn heights below the floor on other controls are raised.** Native fields and selects drawn at 32, 36 or 40px get `pointer-coarse:h-touch-min` (45px on touch). Range tracks and the thin text fields drawn at 4 and 24px draw 28px with the same touch region. Native checkboxes and radios drawn at 16 or 20px draw 28px, with `pointer-coarse:size-touch-min` on touch. Icon buttons drawn at 16, 20 or 24px draw 28px; their 45px touch region already comes from the hit-area rule. The page header's link, the persistent player's overflow-clipped button and the react switch's track follow the same rules.
- **Stale floor wording is corrected.** About 114 registry descriptions read "48px minimum touch target" and now read "45px minimum touch target" (`registry.json`, and the generated copies). The `mzizi-ai-context` rule 8 text (TypeScript, Rust and the fixtures) states the current floor: a 45px hit region on touch, 24px on a desktop, and desktop controls drawn at least 28px. The design system README, CONTRIBUTING, the doctrine pages, the agents file, the Rust doc comments and the tests' titles say 45px and 24px. The app button's description reads "33 / 36 / 40px fine, 48 / 49px on touch" (it said 32 and 44).
- **Controls drawn 40px move to the 41px control size.** The interactive `h-10` controls (the app button's `lg`, the segmented control's `sm`, the tabs, the toggle's `lg` and the card and picker buttons) draw `h-control-lg` (41px, `--size-control-lg`) and keep a 45px touch region (`pointer-coarse:h-touch-min`). 40 is not a Mzizi number. Skeletons, placeholders, avatars and table rows keep their own sizes.
- **Consumer note.** Drawn sizes of links and fields move on touch to 45px and on a desktop to 28px. A screen built on the old values gets slightly larger controls and nothing else changes.

## [4.47.0] - 2026-11-20

Releases staging to main as the next minor above 4.46.0. The Bundu floor reaches every remaining 44px hit area, the 32px controls and the Kweli links (#733), and the Rust crates publish at 0.10.0 (#734).

### Fixed — the 45px and 24px floor reaches the 44px hit areas, the 32px controls, the Kweli links and the stale floor wording (2026-11-20, #733)

Ships in the next minor. Nothing here is breaking: class names and tokens are unchanged, and the only moves are to sizes the floor already requires.

- **Hit areas under 45px on touch are gone from the components.** The `min-h-[44px]`, `min-h-11`, `h-11`, `size-11` and `min-w-11` hit areas on about 75 components (Astro, React and the Rust twins) now use `pointer-coarse:min-h-touch-min`, `pointer-coarse:h-touch-min` or `size-touch-min`, so a touch target is 45px. A bare literal row or icon box draws at `*-control-sm` (33px on a desktop, 49px on touch) with the 45px touch hit region on top.
- **The 32px controls draw 33px.** `app-account-menu`, `app-top-bar-action`, `app-quick-search`, `app-workspace-switcher`, the app shell's drawer and collapse controls, and the `fine: 32` rows in `contracts/app/*` move to the `h-control-sm` size role (33px). `app-info-tip` now has a 45px touch hit region (it was 32px).
- **The Kweli `address-code` and `address-private-row` links draw 28px on a desktop.** They keep the 45px touch and 24px desktop hit floor (`min-h-control-dense`, `pointer-coarse:min-h-touch-min`, `max-lg:min-h-touch-min`). Their contracts are updated, and they are no longer excused in `HIT_AREA_GAPS` (TypeScript and the Rust copy).
- **Stale wording.** The "TOUCH 48px+" checklist headers in about 27 component sources now read "TOUCH 45px+", and the 44px and 48px floor comments and descriptions (registry descriptions, contract prose, the README) state 45px on touch and 24px on a desktop, with 28px as the desktop drawn minimum.
- **Typo.** "both" is "Both" in the preset picker's description.
- **The alert banner's details button is 45px on touch.** It was `h-10` (40px) and now draws `h-control` with `pointer-coarse:h-touch-min`.
- **Wording.** The wallet gate's sign-in prompt reads "Connect your wallet to continue." No behaviour changes.
- **Plugin skills.** `@nyuchi/mzizi-skills` is `^0.24.0` (was `>=0.20.0`), and the plugin manifests and marketplace entry name 0.24.0, and the public plugin's skills (`plugin/skills/`) and the dev plugin's (`plugin-dev/skills/`) are regenerated from it. They state the 45px touch and 24px desktop floors and the spacing layers.
- **Tests.** The Rust divergence tests pin the new touch floor (`pointer-coarse:min-h-touch-min`) instead of `min-h-[44px]`, and the trust-meter and spacing-floor tests pin the new classes.

### Fixed — the Rust crates publish at 0.10.0, and main's release state is restored (2026-11-20, #734)

The 4.46.0 release took staging's tree, which lacked the 4.45.0 release's main-only edits: the crates fell from 0.9.0 to 0.8.0 on main (the crate publish refused it, so nothing wrong was published), the `mzizi-roots` and `mzizi-ui` READMEs lost their Roots text, and `docs/sizes-and-density.md` lost three wording fixes. These are restored, and the crates move to **0.10.0** (the next minor the crate policy allows), carrying #731's and #733's Rust changes.

## [4.46.0] - 2026-11-20

Releases staging to main as the next minor above 4.45.0. Nothing a consumer installs changes shape: the unstyled plan and its structure gate land (#730), and the Bundu floor reaches the remaining 32px controls and the Kweli address links (#731).

### Fixed — the 45px and 24px floor reaches the 32px controls, the Kweli links and the spacing wording (2026-11-20, #731)

- **Button `sm`, the side-nav rows and the toolbar-menu draw 33px** (was 32px), from the 33px size role (`h-control-sm`). Their touch hit region is 45px (was 44px), through `pointer-coarse:h-touch-min`. The app button `sm` is 49px on touch, the size role's touch value. The contracts `app/button`, `app/side-nav`, `app/toolbar-menu`, `app/confirm-action`, `app/data-table` and `app/tier-status` follow.
- **The Kweli `address-code` and `address-private-row` links are 45px on touch** (was 44px), from `min-h-touch-min` (the `--target-floor` token). On a desktop the link's hit region is 24px. Their contracts follow.
- **"Pending" is gone from the label-gap descriptions.** The owner confirmed the label gap (7px default, 5px dense) and that list items use the card gap (14px default, 7px dense) on 2026-11-20. The token descriptions, `docs/sizes-and-density.md`, the brand-guidelines page and the `spacing-geometry` contract now say so.
- **The AI-context guidance states the floor as 45px on touch and a 24px desktop hit region** (was 44px and 36px).

### Added — unstyled components: decisions, hook vocabulary and the structure gate (2026-11-20, #730)

Nothing a consumer installs changes in this release. It adds the plan for moving component styling into a pack, and a gate that stops new styling entering components.

- **`docs/unstyled/decisions.md`** records the owner's decisions for the unstyled work. Batches ship as minors and are additive: hooks, the mzizi pack and aliases, with the look unchanged. Removing classes from components is held for a major release the owner coordinates across products. It also names the hook vocabulary components will use instead of classes (`data-slot`, `data-variant`, `data-size`, `data-state`, `data-orientation`, `data-mineral` and `data-own-after`), the pack layout, and where the Bundu floor is enforced.
- **The structure gate** (`__tests__/unstyled/structure.test.ts`) fails when a component source under `components/registry/` carries styling (a class, an inline style, a colour or length literal, or a brand reference) and is not listed in `contracts/unstyled-baseline.json`. The list may only shrink: a file leaves it when it is unstyled, and a listed file that no longer styles fails the test until it is removed.
- The floor figures in `docs/unstyled/decisions.md` are checked against `BUNDU_FLOOR` (`__tests__/unstyled/decisions.test.ts`). They are not copied into tests.

## [4.45.0] - 2026-11-19

### Changed — Bundu floor 45/24 and per-layer spacing tokens (2026-11-19, #726)

Ships in **4.45.0** (the next minor above the highest tag). For a consumer of the tokens, what changes and what it is called now:

- **The hit-area floor is 45px on touch and 24px on a desktop** (was 49px and 28px). The desktop drawn minimum is 28px, and every interactive element is checked against it. The values that move from 49 to 45 are `--target-floor` (touch), `--touch-target`, `--touch-target-lg`, `--size-touch`, the `h-touch`, `min-h-touch` and `size-touch` utilities, `spacingTouch` in the React Native build, `SPACING_TOUCH` in the Rust build, and the `minTouchTarget` canon value. A consumer that uses one of them as a height sees it 4px shorter. The desktop `--target-floor` is `1.5rem` (24px).
- **Spacing has one floor per layer, each with a dense step.** The new tokens are `--space-page-x` (17), `--space-page-x-wide` (28, dense 21), `--space-section` (49, dense 28), `--space-container` (28, dense 21), `--space-container-gap` (21, dense 14), `--space-card` (21, dense 14), `--space-card-gap` (14, dense 7), `--space-card-stack` (7), `--space-control-x` (17, dense 12), `--space-field-x` (17, dense 12), `--space-control-gap` (9, dense 7), `--space-control-between` (9), `--space-label-gap` (7, dense 5), `--space-chip-x` (12, dense 9), `--space-pill-x` (9, dense 5) and `--space-pill-gap` (5, dense 3). Each is also a Tailwind utility under its own name, for example `p-control-x` or `gap-card-gap`. The dense tokens are named `<token>-dense`.
- **The 14px inset and 7px gap are the fallback now.** `--inset-floor` (14px) and `--gap-floor` (7px) stay, for a component with no known layer. Use the layer's own token where you know the layer.
- **The label-to-field floor stays 7px** (`labelGapPx`, `minLabelGap`, and the `spacing-geometry` contract), so layer-blind guards keep reading 7. The dense step of `--space-label-gap` (5px) is derived from the number rule and is pending the owner's confirmation.
- **Base-layer defaults change:** a bare control's inline padding is 12px (was 14px), and a bare native dialog or popover's padding is 21px (was 14px).
- **Gaps between adjacent controls are 9px** (was 7px): `minControlGap` and `controlGapPx` go from 7 to 9, and `spacingFloor.controlGap.cssVar` is now `--space-control-between`. The 9px rule applies to a component with a layer. A component with no known layer keeps 7 between its children, because a 9px rule there flags a form's label-to-field gap. That limit is stated here on purpose.
- **Control heights round up to the number rule:** `--size-control-sm` 33px on a desktop (was 32), `--size-control-dense` 33px by default and 28px under desktop density (was 32 and 28), `--size-control-lg` 41px on a desktop (was 40), `--size-field-sm` 33px on a desktop (was 32), and `--touch-target-sm` 41px (was 40). Component touch heights (49px buttons and inputs) are unchanged.
- **The page edge on a phone is 17px.**
- **Pills and badges keep their current padding.** The `--space-pill-x` token (9px, dense 5px) is available for a consumer, and `badge.tsx` does not use it.
- **Chips** use `--space-chip-x` (12px, dense 9px) as a token; no shipped component is changed to it.
- **The checker.** The contract runner and the Rust evaluator check each interactive element against the 28px desktop drawn minimum, and each component against its own layer's dense floor. A component with no known layer keeps today's 14px and 7px. Container and layout gap floors (14 and 28) and the label gap are not enforced at class level yet.
- **Consumer note.** Updated components use `gap-control-between` and `p-container-dense`, so ship the token stylesheet with them. A component built against the old stylesheet will not find those classes.
- `mzizi-a11y-audit` now flags touch targets under 45×45 (was 44×44).

Not breaking for the token names: no token is removed, and the legacy opt-out (`data-mzizi-sizes="legacy"`) restores the pinned 2026-10 values. The values above do change what a consumer draws.

### Fixed — the markdown-renderer registry entry names `mzizi-roots`, not `mzizi-ui` (2026-11-17, Refs [#710](https://github.com/mzizi-dev/mzizi-registry/issues/710))

- **The `markdown-renderer` item in `registry.json` now says its Rust build is in `mzizi-roots`** (`mzizi_roots::components::markdown_renderer`: `RenderProps`, `render`, `MarkdownLinks`, `parse_markdown`, `safe_href`, `safe_link` and the `Block` tree). Its description, docs and feature line still named `mzizi-ui` and the `MarkdownRenderer` and `MarkdownRendererProps` items that #710 moved out of it. The other seven components moved in #710 carried no such reference in the manifest.
- **The `mzizi-ui` README lists only what that crate exports** (`Avatar`, `Button`, `DeviceCode`, `Input`, `Label`, `Skeleton`, `StatusBadge`) and points readers to `mzizi-roots` for `Alert`, `Badge`, `Card`, `Chart`, `MarkdownRenderer`, `Progress`, `SafeAreaFrame` and `Separator`. The `mzizi-roots` README's install pin moves to 0.9.
- **The shared markdown test cases and the Roots renderer RFC point at `mzizi-roots`.** The fixture's comment names `mzizi-roots` `tests/markdown_parity.rs` as the Rust consumer, and the RFC carries a note that #710 moved the eight components out of `mzizi-ui`.

The Rust crates move to 0.9.0 (shared workspace version); all publishable crates publish at 0.9.0.

## [4.44.0] - 2026-11-17

### Added — the seven engineering constraints join the Ubuntu doctrine (2026-11-17, Refs [#722](https://github.com/mzizi-dev/mzizi-registry/issues/722))

- **New doctrine collection `genetic-code-engineering-constraints`**, beside the Ubuntu pillars and principles: outdoor-readability, connectivity-gradient-design, multilingual-parity, shared-device-awareness, personal-data-sovereignty, no-surveillance-business-model and bundu-floor, in that order. Each record names the Ubuntu principles it serves, what it looks like in a build (`expression`) and the `check` that fails a surface which does not meet it. The ids and order match the canonical ecosystem record (bundu-labs/bundu-standards#105).
- **Connectivity-gradient design makes offline-first its enforced minimum** (owner, 2026-11-17): a surface whose core tasks do not work offline fails; better connectivity adds to that baseline.
- `getEngineeringConstraints()` in `lib/db` and `DOCTRINE.engineeringConstraints` read them. A test holds the seven ids and their order, and checks that every principle named is a real one.
- Not changed yet: the `get_doctrine` MCP topic and an `/api/v1` route that serve them, and the `bundu-design` skill's move to four pillars. Both are tracked on #722.

## [4.43.0] - 2026-11-17

### Fixed — the crate publish skips crates marked `publish = false` (2026-11-17, No issue: 4.42.0 publish run failed)

- **`publish-crates.yml` compares the publish order with the publishable workspace members only.** The 4.42.0 run stopped before uploading anything, because `mzizi-css` (the Lightning CSS build tool from #716, `publish = false`) is a workspace member that the publish order rightly leaves out. Members whose `cargo metadata` `publish` is `[]` are now excluded from that check and from the release notes' crate list. No crate was published, so the 0.8.0 crates go out with the next release to `main`.

## [4.42.0] - 2026-11-17

### Changed — Mzizi Roots is the Dioxus-free core, and eight components render unstyled (2026-11-17, Refs [#710](https://github.com/mzizi-dev/mzizi-registry/issues/710))

- **`mzizi-roots` holds the runtime core** (`mzizi-rs/crates/mzizi-roots`): `node` is the element tree (`Node`: an element with a tag, ordered attributes and children; text; a fragment) and `render_to_string`, which escapes every text node and attribute value with the language renderer's five decimal references. Its one dependency is `url`, for the link hosts `markdown-renderer` shows, and it has no Dioxus.
- **Eight components move onto the core, unstyled** (`components/registry/n2-primitives`: alert, badge, card, chart, progress, separator, safe-area-frame, markdown-renderer). Their Dioxus code paths are removed. Each renders `data-slot`, `data-variant`, `data-size`, `data-state` and ARIA, and no `class` attribute unless a caller passes one. Their `render(props) -> String` and the new `node(props) -> Node` keep their names; the children of alert, card, chart and markdown-renderer are now nodes, not HTML strings.
- **Breaking (pre-release):** `mzizi-ui` no longer exports `Alert`, `AlertTitle`, `AlertDescription`, `AlertAction`, `AlertProps`, `AlertPartProps`, `AlertVariant`, `alert_variants`, `Badge`, `BadgeProps`, `BadgeVariant`, `badge_variants`, `Card`, `CardHeader`, `CardTitle`, `CardDescription`, `CardAction`, `CardContent`, `CardFooter`, `CardSize`, `Chart`, `ChartProps`, `chart_variants`, `chart_loading_variants`, `Progress`, `ProgressProps`, `progress_variants`, `Separator`, `SeparatorProps`, `SeparatorOrientation`, `separator_variants`, `SafeAreaFrame`, `SafeAreaFrameProps`, `safe_area_bands`, `MarkdownRenderer`, `MarkdownRendererProps`, `parse_markdown` and the other markdown items. They are at `mzizi_roots::components::*`. The `children` of alert, card, chart and markdown-renderer are now `Node`s, not HTML strings, and the parts' `render_*` functions return a `Node`. `/v1/rs/<name>` reports `mzizi-roots` for these eight.
- The goldens for the eight are regenerated from the new output. A test fails if any of them writes a `class` attribute by default, and the Markdown parser stays held to `__tests__/fixtures/markdown-renderer.cases.json`.
- **Hardened (same pull request):** `render_to_string` no longer trusts a caller-built `Node`, which is public. It skips an attribute whose name is not a plain HTML name and drops an element whose tag is not one, refuses `script` and `style` elements with their children (entity escaping is the wrong context there), and drops any subtree nested past 256 levels. URL attributes are still the caller's to check: they pass `markdown-renderer`'s `safe_link`. `progress` now computes its fill from `value / max` (it ignored `max`, so 25 of 50 drew three quarters), with a zero `max` treated as complete.
- Not changed: the other 32 components, `button` (#708's pattern PR), the React and Astro builds, and the shared contract files. The class clauses in those contracts still hold for the styled builds.

### Security — next >= 16.4.5 for GHSA-mfr8-8qww-v76h (2026-11-17, No issue: audit gate red on staging)

- **Dev dependency.** The `next` floor moves from `>=16.4.1` to `>=16.4.5` (the lockfile resolves 16.4.6), which clears a moderate advisory (GHSA-mfr8-8qww-v76h) in 16.4.4. `pnpm audit --audit-level=moderate` passes again; it had failed on `staging`, so the pre-commit audit gate refused every commit. The registry serves no Next.js app; `next` is a build and test dependency only, and nothing the registry or the API serves changes.

### Added — `mzizi-tokens` exports the full per-family record (2026-11-17, [#709](https://github.com/mzizi-dev/mzizi-registry/issues/709))

- **`mzizi_tokens::Family` and `mzizi_tokens::FAMILIES`** (`[Family; 21]`, minerals then heritage then experimental, in palette order): every field the registry serves per family. `name`, `role`, `family`, `css_var`, `hex_dark` / `hex_light`, `container_dark` / `container_light`, `on_container_dark` / `on_container_light`, `text_dark` / `text_light`, `origin`, `symbolism`, `usage`, and `ui_dark` / `ui_light` for the experimental seven. A field the palette does not define for a family is `None`: heritage tones have no role, family or container, and only the experimental seven carry `ui_*`.
- **Generated, not hand-written.** `scripts/sync-tokens.ts` emits the record from the same palette rows as the CSS and the other emitters. The text tones are `textOnBaseTier()`, the function that emits `--mineral-<name>-text` in the globals CSS, so a Rust consumer reads the text colour the CSS ships. The existing `*_DARK` / `*_LIGHT` constants are unchanged and the new hex fields refer to them.
- **`__tests__/tokens-surface-parity.test.ts`** checks the Rust record field by field: the struct declares every field, each of the 21 rows carries every field, and each value matches the palette (text tones match the globals CSS). Removing one emitted field fails the test by name.
- No crate version change in this release; the workspace version moves in the release step.

### Breaking — `mzizi-discovery` takes the site's identity from `SeoConfig`, not from Mukoko constants (2026-11-17, [#707](https://github.com/mzizi-dev/mzizi-registry/issues/707))

- **New `SeoConfig` fields:** `base_url`, `site_name`, `title_template` (`{title}` and `{site_name}`, filled in one pass), `default_image`, `default_image_width`, `default_image_height`, `default_image_alt`, `twitter_site`, `twitter_creator`, `alternates` (finished absolute URLs, `x-default` included; when set it replaces the list derived from `alternate_locales`) and `locale_alternates` (one `og:locale:alternate` each).
- **Breaking for struct-literal callers:** `SeoConfig` and `Metadata` have public fields, so a `SeoConfig { … }` literal that does not end in `..Default::default()` no longer compiles. Add `..Default::default()`. `Metadata` gains `site_name`, `twitter_site`, `twitter_creator` and `locale_alternates`, and `og:site_name` now comes from the config.
- **Defaults are the Mukoko values.** `SeoConfig` implements `Default` by hand, carrying `https://mukoko.com`, `Mukoko`, `{title} — {site_name}`, `/og-default.png` and 1200×630. A default caller gets the same bytes as before: `golden_tests` in `mzizi-seo.rs` checks five configs against the output captured before this change, byte for byte.
- **Added builders:** `id_ref(id)` (a `{"@id": …}` node reference), `person(id, name, url)` and `web_site(id, name, url)`, so a site can declare a linked `@graph` without hand-built objects. Follow-ups, not in this change: builders for `Organization` and `WebPage`, and the same `SeoConfig` fields in the `.ts` sibling.
- **Not changed:** the `.ts` sibling in `components/registry/n11-discovery/` keeps its own constants. The crate version does not move in this change; the release step handles it.

### Changed — the button is unstyled: structure and state only, and its look moves to a stylesheet (2026-11-17, [#716](https://github.com/mzizi-dev/mzizi-registry/pull/716))

- **`button` (n2-primitives) sets no styling class.** `button.tsx`, `button.astro` and the Dioxus `button.rs` emit `data-slot`, `data-portal`, `data-variant`, `data-size` and `data-state` (`enabled` or `disabled`), plus whatever ARIA the adopter passes. `className` / `class` stays a pass-through. The Rust `Button` gains a `disabled` prop, mirrored to `data-state`.
- **Three stylesheets under `styles/pattern/`.** `tokens.css` holds the values only (generated from the N1 token stylesheet by `scripts/generate-pattern-tokens.mjs`; `pnpm pattern:generate:check` gates it). `floor.css` holds the identity-neutral minimums for the button: the Bundu hit region (49px on touch, 28px on a desktop with a fine pointer), a visible focus ring, and no motion under reduced motion. `mzizi-theme.css` is the Mzizi look, keyed on `[data-slot="button"]` attributes, and is opt-in. The look is derived from the button's former Tailwind classes; a before/after render matched pixel for pixel in light, dark and touch-width captures.
- **Lightning CSS build.** `mzizi-rs/crates/mzizi-css` (a bin in the Rust workspace, on the `lightningcss` crate) minifies the three sheets into `styles/pattern/dist/`. `pnpm pattern:build:check` and the CI Rust job run `--check`.
- **Tests.** The button's source and rendered output (React, Astro and Dioxus) are held to carry no class attribute; the stylesheets are held to their rules (tokens are values only, the floor reads only tokens and sets no colour, the sizes resolve to the contract's heights).
- **Still Tailwind.** `tailwindcss`, `tailwind-merge` and `prettier-plugin-tailwindcss` stay for every other component. `buttonVariants` is re-exported from `button.tsx` for `calendar.tsx`, which still uses the Tailwind recipe in `ui-variants.ts`; it leaves when that component moves.

## [4.41.0] - 2026-11-14

### Changed — the chat and prompt boxes grow by CSS, and an IME's confirming Enter no longer submits (2026-11-14, [#693](https://github.com/mzizi-dev/mzizi-registry/issues/693))

- **`field-sizing: content` replaces the auto-grow JavaScript** in `chat-input` and `prompt-input` (n2-primitives): the textarea grows with its content, stops at the same 160px / 200px caps (`max-h-40` / `max-h-50`), and the resize effect, the textarea ref and the reset-on-send all go. Browsers without `field-sizing` fall back to a single-line box with internal scrolling, the same as an empty box today.
- **Every custom Enter handling now checks `isComposing`** before it acts — `chat-input`, `prompt-input`, `inline-edit`, `note-editor`, `search-bar`, `tag-input` (n2-primitives) and `app-command-palette` (n7-shell). A reader composing with an IME uses Enter to confirm a conversion candidate; that keystroke must confirm the candidate, not send the message, add the tag or open the first link.

## [4.40.0] - 2026-11-14

### Fixed — a sync-back no longer has to race the next staging tag (2026-11-14, No issue: release tooling)

- **`scripts/generate-changelog.mjs`:** `changelog:generate --check` now fails only when `package.json` is newer than the newest record in `content/changelog/releases.json` (a version bump with no release record), not whenever the two differ. After a release, the sync-back into `staging` carries `main`'s new record, but the org's required release version check lets a pull request into `staging` write only the next patch, so `package.json` cannot follow it there once `staging` has a patch tag. Requiring equality made the two required checks contradict each other, and a sync-back passed only if it merged before the next staging merge was tagged. The next release branch still sets `package.json` and its record together, and nothing the registry or the API serves changes. `__tests__/changelog-version-gate.test.ts` runs the script on each case (equal, record ahead, `package.json` ahead, a two-digit patch, an invalid version).

## [4.39.0] - 2026-11-14

### Changed — CI action pins move (2026-11-14, #682, #683, #684, #685, #686)

- **`.github/workflows/`:** Dependabot raises the pinned actions: the nyuchi/.github `next-version` action and the `reusable-staging-release` and `reusable-auto-tag` workflows from 0.9.0 to 0.11.1, `actions/setup-python` from 7.0.0 to 7.1.0, and `pypa/gh-action-pypi-publish` from 1.14.2 to 1.14.3. CI and release tooling only: nothing the registry or the API ships changes.

## [4.38.0] - 2026-11-14

### Changed — Dependabot opens no major version bumps (2026-11-13, No issue: repository maintenance)

- **`.github/dependabot.yml`:** the npm and GitHub Actions ecosystems ignore `version-update:semver-major`, so a major bump arrives only when someone chooses it (owner, 2026-11-12). Security updates are not blocked by an `ignore` rule. Nothing the registry or the API ships changes.

### Security — astro 7.4.12 clears GHSA-r3h5-4585-7x3w (2026-11-14, #679)

- **Dev dependency.** The `astro` floor moves from `>=7.3.5` to `>=7.4.12` (locked 7.3.5 to 7.4.12), which fixes a moderate advisory: the `@astrojs/node` image endpoint could read files from a case-variant sibling of the output directory on case-sensitive filesystems (GHSA-r3h5-4585-7x3w, affects 5.14.3 to 7.4.6). The registry builds and tests its Astro components with `astro`; it serves no Astro site, and the `.astro` component sources are unchanged. The lockfile moves only within astro's own dependency tree. `pnpm audit --audit-level=moderate` passes again (one low advisory remains below the gate).

## [4.37.0] - 2026-11-13

### Added

- **Canon carries the desktop tier.** `/v1/brand` `brand_meta.accessibility` gains `minTouchTargetPointerFine` 28 and `bodyPxPointerFine` 15, beside the unchanged `minTouchTarget` 49 and the 17px touch body. Until now only the token files and `/v1/architecture` stated the pointer-aware floor, so a tool that reads the brand data listed 49px as the only hit region. The build fails if canon disagrees with `BUNDU_FLOOR.pointerFine`. Touch, and any narrow viewport, are unchanged.

### Security

- **Dev dependency.** The `@hono/node-server` override moves from `>=2.1.3` to `>=2.1.6`, which fixes two moderate advisories (GHSA-qv5m-9pm6-hqp3, GHSA-jpvv-r467-5p4w) reached through `shadcn`. Dev tooling only: nothing the registry or the API ships changes. The low `deepmerge` advisory has no patched release and stays below the audit gate.
- **Dev dependency.** The `hono` override moves from `>=4.13.13` to `>=4.13.16`, which fixes two moderate advisories (GHSA-4m76-xfj5-7975, GHSA-h7mg-cq63-vhpq) reached through `shadcn`. Dev tooling only: nothing the registry or the API ships changes.

## [4.36.0] - 2026-11-12

Releases `staging` to `main` as the next minor above v4.35.0 ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` (and `lib/changelog.generated.ts`) are bumped to 4.36.0.

### Added — the public `mzizi` plugin for Codex and ChatGPT; plugin 1.10.0 (2026-11-12, #520)

The public plugin in `plugin/` is now installable from Codex and ChatGPT as well as Claude Code, in OpenAI's portable Agent Plugins layout (Package your plugin, developers.openai.com/codex/plugins/build). `#520` was written against skills 0.11.0 and plugin 1.3.0; it is rebased on the plugin split (#652) and keeps only the Codex and ChatGPT packaging, with the skills it needs already vendored from `@nyuchi/mzizi-skills` 0.20.0.

- **Added, `plugin/plugin.json`:** the portable manifest (`$schema` `agent-plugins.org/schemas/1.0.0/plugin.schema.json`), with the Claude manifest's name, version and description and an `extensions["com.openai"].interface` listing.
- **Added, `plugin/mcp.json`:** the `mzizi` server at `https://mcp.mzizi.dev/mcp` over `streamable-http`. Claude Code reads neither new file (it loads `.claude-plugin/plugin.json` and a dotted `.mcp.json`), so the public plugin still ships no `.mcp.json` and runs nothing.
- **Added, `.agents/plugins/marketplace.json`:** the repo marketplace for Codex (`codex plugin marketplace add mzizi-dev/mzizi-registry`), listing `./plugin` only. The `mzizi-dev` dev plugin stays Claude Code only.
- **Changed, `plugin/.claude-plugin/plugin.json`:** 1.10.0 (was 1.9.0), so installed copies update. The skills version is unchanged (0.20.0).
- **Changed, `__tests__/plugin-manifest.test.ts`:** four specs keep the portable manifest's schema, name, version, description and MCP URL equal to the Claude manifest's, and the `.agents` marketplace pointing at `./plugin`.
- **Changed, `README.md`:** the MCP section now matches the live server (free; sign-in only for `mzizi_fundi` and `mzizi_report_issue`; `tools/list` and `catalogue.json` instead of a tool list) and documents the plugin for Claude Code, Codex and ChatGPT.
- **Not done:** the Codex CLI was not run against it; the manifests are checked against the published Agent Plugins schemas and OpenAI's packaging guide. Per-server sign-in is not declared in `mcp.json` (the schema allows no extensions on a server), so it connects the anonymous `/mcp`.
- **Site/docs impact:** pages that say the plugin is for Claude Code only (`toolchain/skills`, `toolchain/connect`) can add the Codex and ChatGPT install path; no component or count change.

## [4.35.0] - 2026-11-12

Releases `staging` to `main` as the next minor above v4.34.0 ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` (and `lib/changelog.generated.ts`) are bumped to 4.35.0.

### Added — `mzizi-ui` render path with no Dioxus for `alert`, `card` and `markdown-renderer`, byte-identical to `dioxus-ssr` (2026-10-20, #511)

- `alert` (with its title, description and action parts), `card` (with its seven slots and the loading skeleton) and `markdown-renderer` gain `RenderProps` and `render(&RenderProps) -> String`, beside their Dioxus components, which are unchanged. The second batch of `docs/roots/RFC-roots-renderer.md` §5; button, input, label and avatar wait for PR 2 and the RFC's `attach` path.
- Their children are HTML the caller has already rendered, written as they are. A caller passes escaped text; `render` does not escape children.
- Checked by `mzizi-ui/tests/render_parity.rs`, which now has 71 cases, each compared byte-for-byte with `dioxus-ssr`. The alert, card and markdown contract states are read from `contracts/ui/`; the rest are undeclared cases. 31 goldens are committed under `mzizi-ui/tests/goldens/`, captured from `dioxus-ssr`.
- Follows `markdown-renderer` 1.2.x from staging: `render` writes each link's `title` (the address shown on hover) in the same attribute order as the Dioxus component, and an item's children may be lines after a nested list (`ListChild`), both byte-identical to `dioxus-ssr`; the contract's new `titles` state is a parity case.
- Public API: the new `RenderProps` and `render` items, plus the part and slot functions, in `alert` and `card`. Additive, unreleased; nothing is published or version-bumped.

### Changed — the agent guide states the owner's release rule (2026-11-12, [mzizi-dev/mzizi-registry#661](https://github.com/mzizi-dev/mzizi-registry/issues/661))

- `AGENTS.md` state the owner's release rule: the owner approves major releases only; minor and patch releases (the `staging` → `main` release PR, its tag and the sync-back into `staging`) and merges of green PRs that have passed review are done by agents following the repo's playbook, without asking the owner (owner, 2026-11-02). The "Releases" bullet and the progress-report line (report ticks never publish, release, merge or deploy without the owner's approval) now state it. Merge method, the merge gate, auto-merge and the changelog rules are unchanged. Nothing served or published changes.

### Changed — the Bundu floor has two pointer tiers: 28px hit region and 15px body on a desktop, touch unchanged (2026-11-12, #660)

Owner ruling, 2026-11-12: "yes do the device-based floor, desktop body 15px". A 49px hit region and 17px body on every desktop screen caused a great deal of scrolling, and Apple's own defaults drop to a 28 pt control and 13 pt body on macOS. The floor is now `BUNDU_FLOOR` with an explicit `pointerFine` tier. Touch (a coarse pointer, and every device that is not a desktop) is unchanged. The desktop tier is the existing density query: `(min-width: 64rem) and (pointer: fine) and (hover: hover) and (not (any-pointer: coarse))`.

- **Surfaces that change for consumers.** The registry CSS token artifacts (`components/registry/n1-tokens/mzizi-tokens-globals.css`, and `mzizi-tokens.cssVars`), the Rust token copies (`mzizi-tokens-rust.rs` in the registry and in `mzizi-rs/crates/mzizi-tokens`) and, through them, the `@bundu/ui` token CSS built from the registry, when they next take this release: only the desktop media block moves, so a touch device renders exactly as before. `/v1/brand` (`scale.density`), `/v1/tokens` (`lib/tokens/index.ts`) and the doctrine pages served by the API and the MCP server state both tiers.
- **Hit region.** On a desktop it is 28px (was 49px): `--target-floor` is lowered to `1.75rem` by the desktop density layer only (nothing else lowers it), a desktop control's drawn box is its hit region, and menu and listbox rows take `min-height: 28px`. Touch stays 49px. The `spacing-touch-min` role description now states both tiers. `/v1/brand` `scale.density.floorPx` carries `hitAreaFine: 28`. **Warning: the deprecated `floorPx.fine` alias silently changes from 49 to 28.** A consumer still reading it as a 49px minimum will now see 28; read `hitArea` (49, touch) and `hitAreaFine` (28, desktop) instead.
- **Body text.** On a desktop `--fs-body` is 15px (was 17px) and `--fs-body-lg` 17px (was 18px); captions, small and code stay 14px, and touch keeps 17px. `floorPx.bodyFine` is 15 (was 17), and `bunduFloor` now includes `pointerFine: { hitAreaPx: 28, bodyPx: 15 }`.
- **Native fields.** `--size-field` is 36px and `--size-field-sm` 32px on a desktop (were 49px), and **`--h-input` goes from 49px to 36px on a desktop**; touch stays 49px. The three contract density rows that said `fine: 49` (`input`, `native-select`, `discover-search` field) now say 36.
- **Contract runner and Rust evaluator.** `hitRegion` and `hit_region` take the tier's floor (`HIT_AREA_FINE_PX` 28 on a fine pointer, `HIT_AREA_PX` 49 on a coarse one); a hit region under 28px on a fine pointer, or under 49px on a coarse one, fails. The role table's desktop column is `touch-min` 28, `field` 36, `field-sm` 32. `contracts/hit-region-cases.json` is updated to the two tiers and gains three cases.
- **Docs.** `docs/sizes-and-density.md` and the brand-guidelines doctrine page state both tiers. The `mzizi-design` and `mzizi-roots` skills quote the old numbers; they are generated from `@nyuchi/mzizi-skills`, so they change with a follow-up in agent-tools, not here.

## [4.34.0] - 2026-11-12

Releases `staging` to `main` as the next minor above v4.33.0 ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` (and `lib/changelog.generated.ts`) are bumped to 4.34.0.

### Added — the Python distribution path: `mzizi-py/`, `pnpm py:generate`, `lib/python-packages.ts` and `publish-pypi.yml` (2026-10-07, #473)

Phase 2 of #472 starts with the infrastructure the Python build of the resilience node ships through, before its modules land.

- **`.py` siblings are packaged.** A component's `.py` beside its `.ts` and `.rs` (`components/registry/n5-resilience/<name>.py`, `n8-assurance/{chaos,observability}.py`) is copied into `mzizi-py/src/mzizi_resilience/<module>.py` (dashes become underscores) by `scripts/generate-python-package.mjs`, the Python twin of `rust:generate`: `pnpm py:generate` writes the copies, `pnpm py:generate:check` fails on drift, an orphan, or a hand-written module in the package, and both run in `pnpm generate`, `pnpm check` and CI's `Registry Snapshot` job.
- **`mzizi-py/`** is the `mzizi-resilience` distribution (import `mzizi_resilience`): hatchling, `requires-python >=3.11`, no runtime dependencies, typed (`py.typed`), version 0.1.0 (the first release under the versioning policy, tag prefix `mzizi-py-v`).
- **`mzizi-py/package-for-node.json`** says which package a node's Python ships in (`null`: not packaged, such as N1's single-file `mzizi-tokens-python.py`). **`lib/python-packages.ts`** (`pythonPackageFor`, `PYTHON_GIT`) reads it, the mirror of `lib/rust-crates.ts`, so the coming `/v1/py/{name}` route on api.mzizi.dev names the package, the `pip install` line and the module.
- **CI** gains a `Python` job (3.11, 3.12, 3.13): it builds the sdist and wheel, installs the wheel, and runs pytest and `mypy --strict` against it. `Build` needs it.
- **`.github/workflows/publish-pypi.yml`** publishes a version not yet on PyPI on merge to `main` (or by dispatch, dry run by default) with **PyPI trusted publishing**: OIDC in a `pypi` environment, no API token anywhere. It re-runs the generated-copy check, the tests and mypy on the exact wheel it uploads, refuses a version the org next-version action does not allow, never publishes an empty package, then tags `mzizi-py-vX.Y.Z` and creates a release with `RELEASE_BUMP_TOKEN`.

## [4.33.0] - 2026-11-12

Releases `staging` to `main` as the next minor above v4.32.0 ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` (and `lib/changelog.generated.ts`) are bumped to 4.33.0.

### Added — `device-code`: RFC 8628 device pairing, with a QR code drawn on the device, in Astro, React and Rust under one contract (2026-10-07, #475)

For pairing a TV, display or desktop app from a phone (OAuth 2.0 Device Authorization, RFC 8628 §3.3), first for Mukoko Home ([mukoko-dev/mukoko-home#24](https://github.com/mukoko-dev/mukoko-home/issues/24)).

- **`device-code`** (N2, `contracts/ui/device-code` 1.0.0): the user code large and monospace in groups of four (`KTQB-4RMX`), the verification address without its scheme, a QR code of `verificationUriComplete`, "Expires in m:ss", and a status line for `pending`, `approved`, `expired`, `denied` and `error`. A pending code past `expiresAt` shows as expired with a "Get a new code" control (a button, or a link with `refreshHref`). `size` is `phone` or `tv` (a 10-foot UI: 7xl code, 320px QR code, 64px control). Colour comes from tokens only: `--primary` borders the code and fills the control, so Mukoko's overlay makes it tanzanite; the QR code is black on white in every theme.
- **Accessible:** the root is a named group; the visible code is `aria-hidden` and a screen-reader line reads it one character at a time ("Code: K T Q B, 4 R M X"); the QR code is `role=img` named with the full address; status changes and the last minute are announced through `role=status`, while the countdown is a `timer` that is not live; the only motion (the pending dot) is `motion-safe:`.
- **Builds:** `device-code.astro` (pure Astro; one enhancement script ticks the countdown, lapses the code and dispatches a bubbling `device-code:refresh` event), `device-code.tsx` (ticks once mounted; `onRefresh`), and `device-code.rs` in `mzizi-ui` (renders one frame from `now`; `on_refresh`; `rfc3339_to_unix_ms`). Server renders work with no script.
- **QR codes, no network:** the new `qr-code` (registry:lib, no dependencies) encodes byte mode, versions 1 to 40, levels L/M/Q/H, and writes one SVG path. The Rust build uses the `qrcode` crate (0.14, default features off: no image renderers, no transitive dependencies), and `qr-code.ts` scores masks the way that crate does, so all three builds draw the same matrix. `device-code-format` (registry:lib) holds the shared words and classes.
- **Tests:** the contract's ten states run in all three runners; `__tests__/fixtures/device-code.cases.json` (every version at every level, whole matrices, codes, countdowns, statuses, RFC 3339 times) runs in the TypeScript suite and in `mzizi-ui`'s `tests/contract.rs`; `__tests__/components/device-code.test.tsx` adds accessibility checks for every status and size and the live countdown in React.
- **Crate:** `mzizi-ui` gains the `qrcode` dependency, and `js-sys` on `wasm32-unknown-unknown` only (to read the clock where `SystemTime` panics).
- **Counts:** `registry.json` 690 to 693 items (`device-code`, `device-code-format`, `qr-code`); `contracts/ui` 18 to 19. `qr-matrix` (the `uqr`-backed helper already on `main`) stays; `qr-code` is the dependency-free encoder `device-code` draws with.
- **Site/docs/skills impact:** `/v1/ui` gains 3 components, so the component total on mzizi.dev and docs.mzizi.dev moves by 3 after the API's pin moves; a `/v1/rs/device-code` Rust sibling appears (`mzizi-ui`).

## [4.32.0] - 2026-11-12

Releases `staging` to `main` as the next minor above v4.31.0 ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` (and `lib/changelog.generated.ts`) are bumped to 4.32.0.

### Changed — the Claude plugin is two plugins: `mzizi` (public) and `mzizi-dev`; skills 0.20.0, plugin 1.9.0 (2026-11-12)

Owner direction (2026-11-12): split the plugin and ship the plugin directory's fixes at once. The directory's review held the single plugin for scripts that read the installer's environment, a hook module, a binary it cannot inspect, a missing icon and privacy policy, and unquoted skill descriptions. It will later accept scripts and mods only from verified organizations, which this organization is not and cannot ask to be. No issue: owner-directed fix.

- **Changed, `plugin/` (the public `mzizi` plugin, 1.9.0, was 1.8.0):** seven skills (`mzizi-language`, `mzizi-roots`, `mzizi-design`, `mukoko-design`, `mzizi-backend`, `mzizi-architecture`, `discoverability`), `/mzizi:component`, `/mzizi:scaffold`, the fundi agent and the Mzizi MCP. Markdown, CSS, PNG and SVG and an MCP connection only: no script and no hook module. `favicon.ico` is left out of the public `mukoko-design` copy (the PNG and SVG forms stay).
- **Added, `plugin/.claude-plugin/`:** `icon.png` (the light Mzizi mark, 1024 by 1024) and `privacyPolicyUrl` (`https://www.bundu.org/legal/privacy`).
- **Added, `plugin-dev/` (the `mzizi-dev` plugin, 0.1.0):** the five dev skills (`digital-hygiene`, `progress-report`, `ship-release`, `registry-propagation`, `pr-gates`) with their shell scripts, and the house-rules hooks module (moved from `plugin/hooks/`). Install it with `/plugin install mzizi-dev@mzizi`. It is not submitted to the directory.
- **Changed, `.claude-plugin/marketplace.json`:** lists both plugins.
- **Changed, `scripts/generate-plugin-skills.mjs`:** writes both trees from `@nyuchi/mzizi-skills` (`plugin/skills/` and `plugin-dev/skills/`) and its `--check` covers both. `package.json`, `pnpm-lock.yaml` and `lib/skills.generated.ts` take skills 0.20.0, which quotes every skill description and drops the unpkg download rows.
- **Changed, `__tests__/plugin-manifest.test.ts`:** pins the split, that the public plugin runs nothing and ships no file the directory cannot read, the icon size and the privacy URL, and that every skill description is quoted.
- **Changed, `plugin/agents/fundi.md`:** says the dev skills are in `mzizi-dev`.
- **Breaking, for plugin users:** anyone who installed `mzizi@mzizi` for the dev skills, the house-rules hooks or the `/mzizi` rules command now needs `mzizi-dev@mzizi`. Nothing else moved.
- **Site/docs impact:** pages that say the plugin carries twelve skills or the house rules (`toolchain/skills`, `toolchain/mcp`, the site's llms.txt) need the two-plugin wording; `/v1/skills` and the MCP still serve all twelve skills.

## [4.31.0] - 2026-11-12

Releases `staging` to `main` as the next minor above v4.30.0 ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` (and `lib/changelog.generated.ts`) are bumped to 4.31.0.

### Added — `app/bar-chart` 1.2.0: nullable values for withheld counts (2026-10-06, #457)

BarChart drew every point as a number, so an app that withholds small counts (k-anonymity: a day with fewer than 5 is returned as `null`) had to draw it as 0 or drop the day, and the total then read as exact. Mukoko Events admin's Insights page needs both to be honest (nyuchi/api-gateway#268). The change is in the `.astro` and `.tsx` builds, with the same markup, and is backwards compatible.

- `data[].value` is now `number | null`. A new optional prop, `missingLabel` (default `"Not available"`), is what a null reads as, e.g. `"Fewer than 5"`.
- A null draws no bar. In `columns` it leaves a small muted baseline tick (`fill-muted-foreground`) on a column marked `data-missing`, whose title reads `<label>: <missingLabel>`. In `rows` the bar is empty and the value is the `missingLabel` in muted text.
- The figures table shows the `missingLabel` (muted) for a null. The total sums the known values and reads `At least <n>` when any value is null.
- Every value null: "No figure in this range can be shown: <missingLabel, lower-cased> for every point." No data, or every value 0 with none null, still reads "Nothing to chart in this range."
- The contract adds the `suppressed`, `suppressed-rows` and `suppressed-all` states and their checks, which both builds pass.

## [4.30.0] - 2026-11-12

Releases `staging` to `main` as the next minor above v4.29.0 ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` (and `lib/changelog.generated.ts`) are bumped to 4.30.0.

### Changed — the `markdown-renderer` linear-time tests measure scaling, not wall-clock (2026-10-20, #516)

Owner decision, 2026-10-20. The parser's "linear time" tests used fixed budgets: 3000 ms for reading huge rich text and deciding `auto`, 1000 to 1500 ms for the hostile-input cases, and 2 s in the Rust build. On a 4-core host the same staging commit took 2.2 to 4.0 s against the 3000 ms budget, so the tests failed on the host and not on the parser. They now assert how the time grows.

- **How.**
  - Each input is built once at n and 4n.
  - Each size is timed in rotating rounds, five by default and three for the largest inputs. A sample repeats the work until it lasts about 15 ms, and every result goes to a sink, so the optimiser cannot drop the work.
  - The median at 4n may cost at most 2.5 × 2.5 times the median at n: 2.5× per doubling. A quadratic path costs 16× and fails.
  - A busy host gets three attempts. A quadratic fails all three.
- **Sizes.** 4n is the size each test read before, or larger, with two exceptions.
  - At their old size or larger: 100,000 nested-mark lines, 160,000-character headings, the hostile inline and rich-text inputs, and a 1,000,000-closer K×L run. The `auto` inputs are larger than before.
  - The exceptions are `<br>` in a span and empty marks between letters. They are timed up to 100,000; their old 150,000 is still checked, untimed, for a stack overflow. At 150,000 the rendered output is large enough that garbage collection sets the curve: under the full parallel suite, `<br>` measured 3.1× per doubling on all three attempts.
- **The budget.** The only absolute number left is a 30 s budget for the whole check: every attempt, round and size. It is checked before each sample with that sample's expected cost, so a quadratic stops before the sample that would cross it. A budget trip is reported with every earlier attempt, in both TypeScript and Rust. Each test runs one check, under a Vitest timeout (`SCALING_TIMEOUT_MS`, 45 s) that sits above the budget.
- **Where.**
  - `__tests__/helpers/linear-scaling.ts` holds the check.
  - `__tests__/helpers/linear-scaling.test.ts` tests it. Linear work passes; quadratic work fails every attempt; the verdict and the budget trip are tested on synthetic measurements, with no timing; and options that would pass anything are refused (fewer than two sizes, sizes that do not double, no medians).
  - `__tests__/components/markdown-renderer.test.tsx` uses it for every case that had a budget, each input timed on its own.
  - In the Rust build, `pathological_input_stays_fast` becomes `hostile_inlines_parse_in_linear_time`, `hostile_rich_text_reads_in_linear_time`, `deciding_auto_is_linear` and `huge_and_deep_rich_text_has_no_stack_overflow`, with the same check in Rust (`mzizi-rs/crates/mzizi-ui/src/generated/markdown-renderer.rs`, regenerated with `pnpm rust:generate`).
- **Still checked at full size, untimed:** no stack overflow on 150,000 `<br>` or 5,000 nested `<b>`, the 100,000-line nested-mark split, and the output-size bound.
- **`auto` cases now read every candidate.**
  - A `>` first, then only tag openers.
  - Refused openers (`<px`) before a real tag.

  The old input had no `>`, so it was answered from one scan. A case that returned at its first candidate is gone.

- **Verified.** I removed the inline scan budget and made `looksLikeRichText` rescan for a `>` from every candidate.
  - Six TypeScript cases and two Rust tests fail: by ratio at small sizes, by the budget at test sizes.
  - Every TypeScript case stops inside its 30 s budget, and the Rust run fails in 49 s.
  - With those changes reverted, every test passes.
- **Cost.** The main Vitest suite takes about 7 to 10 s longer than on staging: 30 to 34 s there, 40 s here, on a 4-core host. No component, parser or API change.

## [4.29.0] - 2026-11-11

Releases `staging` to `main` as the next minor above v4.28.0 ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` (and `lib/changelog.generated.ts`) carry 4.29.0. The registry takes `@nyuchi/mzizi-skills` 0.19.0 and the Claude Code plugin is 1.8.0; `/v1/skills` and `mzizi_get_skills` serve 0.19.0 once the `mzizi-api` and `mzizi-mcp` pins move to this release ([#645](https://github.com/mzizi-dev/mzizi-registry/pull/645)).

### Changed — take @nyuchi/mzizi-skills 0.19.0 (12 skills), plugin 1.8.0 (2026-11-11)

No issue: freshness update; no new skill. `@nyuchi/mzizi-skills` 0.19.0 corrects facts in the release skills and in two language and component skills: `ship-release` and `pr-gates` give the CHANGELOG heading per repo, the real merge-queue methods (staging SQUASH, main MERGE) and `gh pr merge N --squash --auto` as the convention with the REST route as the fallback; `registry-propagation` says where mzizi-api's pin bot and parity change has and has not reached `main`; `verify-live.sh` reads past the first 100 releases and prints its whole `--help`; `mzizi-language`'s badge example keeps the spacing floor; `mzizi-roots` separates the 48px drawn height from the 49px hit-region floor.

- **Changed, `package.json` and `pnpm-lock.yaml`:** the floor is `>=0.19.0` and the lockfile resolves 0.19.0 (was 0.18.0).
- **Changed, generated:** `lib/skills.generated.ts` (12 skills, v0.19.0) from `pnpm skills:generate`, and `plugin/skills/` (12 skills, 37 files) from `pnpm plugin:skills`. No generated file is edited by hand.
- **Changed, plugin:** `plugin/.claude-plugin/plugin.json` is 1.8.0 (was 1.7.0); it and `.claude-plugin/marketplace.json` name 0.19.0.
- **Changed, release records:** this branch also brings staging's `package.json`, `README.md`, `content/changelog/releases.json`, `lib/changelog.generated.ts` and `CHANGELOG.md` up to `main` at 4.28.0 (as #637 and #639 did for 4.26.0 and 4.27.0), and moves the `react-*` entry from Unreleased into the 4.28.0 section.
- **Site/docs/skills impact:** `/v1/skills` and `mzizi_get_skills` on the API serve 0.19.0 (they serve 0.18.0 now) once a registry release reaches `main` and the `mzizi-api` pin moves; docs pages that say the API and the plugin carry 0.18.0 then go stale.

## [4.28.0] - 2026-11-11

Releases `staging` to `main` as the next minor above v4.27.0 ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` (and `lib/changelog.generated.ts`) carry 4.28.0. The fifteen `@bundu/ui` React primitives are now registry items, `react-*` ([#640](https://github.com/mzizi-dev/mzizi-registry/pull/640)); `registry.json` goes from 675 to 690 items. Workflow action pins are bumped.

### Added — fifteen `react-*` primitives: the React builds `@bundu/ui` ships as `@bundu/ui/ui/*` now come from the registry (2026-11-07, [#640](https://github.com/mzizi-dev/mzizi-registry/pull/640))

Owner decision, 2026-11-07 ("Yes go head with all the recommendations of the open decisions"; upstream first): the 15 hand-written React primitives in `@bundu/ui` (`mzizi-dev/packages-npm`, `packages/bundu-ui/src/ui/`) move into this registry, with the package's exports unchanged. The registry already had a shadcn item of every one of those names, and none of them is the same component (Radix `select` against a native `<select>`, `card` with `CardHeader` against a `Card` that becomes a link, `button` with `asChild` against `Button` with `href`, `arrow` and `external`). Replacing them would break every `npx shadcn add .../v1/ui/<name>` consumer and the `.rs` siblings checked against them, so the package's builds are **new items, `react-<name>`**; the existing items are untouched.

- **Added, `registry.json` (15 items, `registry:ui`, N2):** `react-alert` (`Alert`, `AlertTitle`, `AlertDescription`, `alertVariants`), `react-avatar`, `react-badge`, `react-button`, `react-card`, `react-checkbox`, `react-input`, `react-label`, `react-select`, `react-separator`, `react-skeleton`, `react-switch`, `react-tabs` (`Tabs`, `TabsList`, `TabsTrigger`, `TabsContent`), `react-textarea`, `react-tooltip`. Each is `components/registry/n2-primitives/react-<name>.tsx`, installs to `components/ui/react-<name>.tsx` and imports `@/lib/ui-utils` (and `@/lib/ui-variants` where the package imports `./variants`), as `app-button.tsx` does. Source is the package's, byte for byte, apart from those two import specifiers and the four changes below.
- **Changed from the package's source (each keeps the spacing floor):** `react-tabs` `TabsList` `gap-1` becomes `gap-2` (4px to 8px between triggers; the floor is 7px); `react-select` `h-12` becomes `h-field` (48px to the 49px hit-area floor, as `inputClasses` already is); `react-switch` carries a `spacing-floor: exception` comment on its `p-3 -m-3` hit-area expansion (the switch holds no text; layout is unchanged) and its doc comment no longer spells the classes; nothing else differs.
- **Not added:** a contract per item. A contract needs an Astro build or `astro: null`, and `@bundu/ui`'s contract test requires an `.astro` for every contract in the index; the contracts follow once the owner decides whether these become the `.tsx` of `ui/<name>`. They are held by the spacing-floor ratchet (`__tests__/spacing-floor.test.ts`) and `registry:validate` meanwhile.
- **Counts:** `registry.json` 675 to 690 items (`registry:ui` 488 to 503). `README.md`'s count is updated.
- **Site/docs/skills impact:** `/v1/ui` gains 15 components (`react-*`), so the component total on mzizi.dev and docs.mzizi.dev moves by 15 after the API's pin moves, and the rendered-content gate's expected totals with it.

## [4.27.0] - 2026-11-05

Releases `staging` to `main` as the next minor above v4.26.0 ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` (and `lib/changelog.generated.ts`) carry 4.27.0. Mineral accents are no longer painted as text ([#634](https://github.com/mzizi-dev/mzizi-registry/pull/634)); Dioxus leaves the live prose, the served doctrine and the plugin keywords ([#636](https://github.com/mzizi-dev/mzizi-registry/pull/636), **Breaking** for callers that match `"dioxus"` in `rust.descriptors`); seven controls take the 14px inline inset ([#631](https://github.com/mzizi-dev/mzizi-registry/pull/631)); the `bundu` row states four pillars ([#632](https://github.com/mzizi-dev/mzizi-registry/pull/632)); the `Mzizi components` job gates `Build` ([#630](https://github.com/mzizi-dev/mzizi-registry/pull/630)); and the README counts are current ([#633](https://github.com/mzizi-dev/mzizi-registry/pull/633)).

### Fixed — mineral accents are no longer painted as text; `lint:colors` rejects the idiom (2026-11-04, [#315](https://github.com/mzizi-dev/mzizi-registry/issues/315), [#312](https://github.com/mzizi-dev/mzizi-registry/issues/312))

Owner decision, 2026-10-07: text on the base surface uses the per-family `-text` token (APCA Lc 75 on `--base`, both themes), not the accent and not the container pair. `text-[var(--color-<name>)]` resolved to the family's accent/fill value (`darkHex` in dark mode), which fell below Lc 75 for most families (sodalite at Lc 26).

- **Components.** 134 text class occurrences in the component sources (React and Rust, `lib/harness` included) now read `text-<name>-text`, or `text-[var(--color-<name>-text,<fallback>)]` where the build kept a `var()` fallback for installs without the tokens. `fill-*` and `bg-*` tints are unchanged. No class names, props or contracts change; only the colour a text or icon takes in dark mode moves to the tuned value.
- **Lint.** `pnpm lint:colors` now also fails on `text-[var(--color-<mineral or heritage name>)]` (with or without a fallback) in `.ts`/`.tsx`, naming the `-text` replacement. The bare `text-<name>` utility is not flagged yet; that is a wider migration.
- **Site/docs/skills impact:** None to a stated fact. Components installed from the next release render text with the `-text` token.

### Removed — Dioxus leaves the live prose, the served doctrine and the plugin keywords; **Breaking** for callers that match `"dioxus"` in `rust.descriptors` (2026-11-04, [#635](https://github.com/mzizi-dev/mzizi-registry/issues/635))

Owner decision, 2026-11-04: "dioxus is out!!!". This change is the first part: wording and served metadata. The Rust crates still compile against the framework; converting them to Mzizi's own render path is the second part, tracked in #635.

- **Breaking, `/v1/architecture` (node documents for N2, N3, N6 and N7).** `rust.descriptors` no longer lists `"dioxus"` (N2: `["astro","react"]`; N3, N6 and N7 likewise). No replacement value was added: what the Rust side renders with is an open owner decision. A consumer that branched on the `"dioxus"` descriptor now sees none.
- **Changed, served prose.** The `rust.note`, `rust.today` and `rust.target` text and the descriptions of nodes N2, N3, N6, N7, N10 and N11, the framework strand and the documentation, installation and ownership conventions now say "Rust (Mzizi Roots)" where they said "Dioxus". N2's `rust.target` no longer argues for a Rust UI framework.
- **Changed, `registry.json`.** The `mzizi-tokens-rust` and `app-bar-chart` descriptions say "the Rust half" and "a Mzizi Roots (Rust) sibling". The generated `mzizi-tokens` crate header says the same.
- **Changed, docs and metadata.** `AGENTS.md` states the order (Mzizi first, then TypeScript, native Swift and Kotlin where they exist) and that no third-party Rust UI framework is allowed; `README.md`, `contracts/README.md`, `docs/pulling-in-primitives.md`, the contract schema and runner comments, and the Claude Code plugin keywords no longer name Dioxus. `mzizi add` serving every component type is owner direction, not built.
- **Not changed.** The Rust sources (`components/registry/**/*.rs` and the crate copies), the `dioxus` Cargo dependencies, `docs/roots/RFC-roots*.md` and earlier changelog entries (history), and `plugin/skills/*` (generated from `@nyuchi/mzizi-skills`; it follows when that skill is fixed in `mzizi-dev/agent-tools`).
- **Site/docs/skills impact:** mzizi-api serves the changed doctrine after the pin moves; mzizi-site and mzizi-docs pages that read `rust.descriptors` or quote the N2 `rust.target` text, and the `mzizi-roots` skill, still say Dioxus and need the same change.

### Fixed — seven shell and page controls take the 14px inline inset, in React and Astro (2026-11-04, [#625](https://github.com/mzizi-dev/mzizi-registry/issues/625), [#627](https://github.com/mzizi-dev/mzizi-registry/pull/627), [#617](https://github.com/mzizi-dev/mzizi-registry/issues/617))

Owner decision (#625, documented in #627): a one-line label chip or pill is held on its inline axis by the 14px inset, and the block axis is exempt. These controls still had less side padding; each is now `px-3.5`, in both its `.tsx` and its `.astro` (no `.rs` twin exists for any of them). Heights are unchanged (`h-8`, `pointer-coarse:h-11`), so hit regions are unchanged.

- **Changed (from `px-2.5` to `px-3.5`):** the `<summary>` of `app-toolbar-menu` (ToolbarMenu), the row-action `<summary>` of `app-data-table` (DataTable), the `app-quick-search` field (QuickSearch), and the `nav-group-label` of `app-side-nav` (SideNav group labels).
- **Changed (from `px-2` to `px-3.5`):** `app-top-bar-action` (TopBarAction) and the item links of `app-command-palette` (CommandPalette). The palette's group heading moved with its items (`px-2` to `px-3.5`) so the heading stays aligned with them; it is a label, not a control.
- **Not changed:** the AppShell search is the QuickSearch in the sidebar's search slot, so it takes the QuickSearch change; the slot wrapper's `px-2` is the sidebar's gutter, shared with its head, body and foot, and was left. SideNav's navigation rows (`px-2.5`) and tooltip, and the `px-2` of AppShell's top bar, were not on the list and are not changed, so a SideNav group label now sits 4px further in than the rows beneath it. Nothing else in the registry was audited or changed here.
- **Tests.** `__tests__/spacing-floor.test.ts` gains a source-level check that no bare `px-<n>` under 14px sits on those control lines in the `.astro` and `.tsx` files (it fails on the previous sources). The evaluator and `contracts/spacing-cases.json` are unchanged: the rendered contracts cannot see these classes because the label sits in a child element, so the source is pinned instead. `lib/registry-source.generated.json` is regenerated (`pnpm registry:source`).

### Fixed — the `bundu` ecosystem row states four pillars governed by the Bundu Foundation (2026-11-04, [#314](https://github.com/mzizi-dev/mzizi-registry/issues/314))

- **`/v1/brand` and `mzizi_get_tokens(ecosystem)`.** The `bundu` row said the ecosystem was "built by Nyuchi Africa" with "Three pillars". bundu.org (read 2026-11-04) says the Foundation governs four pillars: Bundu Labs (research), Mukoko (consumer), Nyuchi (commercial) and Shamwari AI (community). The description now says that, names Nyuchi as a sibling pillar and Shamwari's commercial operator, and keeps the sister brands as specialist verticals. Text only: no field, mineral or URL changes.
- **Not changed here.** `plugin/skills/mzizi-design` still says "three pillars"; it is generated from `@nyuchi/mzizi-skills` and follows when that skill is fixed in `mzizi-dev/agent-tools`.

### Changed — the `Mzizi components` job now gates `Build`, as the owner decided for Registry Snapshot and Rust (2026-11-04, [#267](https://github.com/mzizi-dev/mzizi-registry/issues/267))

Owner decision, 2026-10-07 (#267): all three of Registry Snapshot, Rust and Mzizi components gate merges. `Registry Snapshot` and `Rust` already did, through `build.needs`; `Mzizi components` (`mz check` and `mz contract` on every registry `.mz`) did not, so a red run could merge. `.github/workflows/ci.yml` `build.needs` now lists it. Nothing a consumer of the registry sees changes. The ruleset side (listing the three contexts directly in ruleset `repo-ci`, so a failure reads as a failing check and not as `Build` skipped) is owner-only and still open on #267.

### Fixed — the README's counts and API link are current, and a test reads them from the files (2026-11-04, [#583](https://github.com/mzizi-dev/mzizi-registry/issues/583))

From the 2026-10-29 audit (#583). `README.md` said **575 components**, a number no file gives; it now says **675 registry items** and splits them as `registry.json` does (488 `registry:ui`, 105 `registry:block`, 82 libraries, hooks and other items). It said 31 app contracts; `contracts/app/` holds 35. The API section linked `mzizi-dev/mzizi-api-gateway`; it links `mzizi-dev/mzizi-api` (formerly `mzizi-api-gateway`). `__tests__/readme-counts.test.ts` reads the item split and the app-contract count from `registry.json` and `contracts/app/`, so the README cannot drift again without a red test. Nothing a consumer of the API sees changes. The audit's other findings (the `.mz` rule in AGENTS.md, the manifest's `.rs`/`.mz`/`.astro` coverage, the duplicate issues) are not in this change.

## [4.26.0] - 2026-11-04

Releases `staging` to `main` as the next minor above v4.25.0 ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` (and `lib/changelog.generated.ts`) carry 4.26.0. The headline is `@nyuchi/mzizi-skills` 0.18.0 ([#628](https://github.com/mzizi-dev/mzizi-registry/pull/628), [#617](https://github.com/mzizi-dev/mzizi-registry/issues/617)): twelve skills (was nine), five of them dev skills, and the Claude Code plugin at 1.7.0. The spacing floor's inline-axis wording ([#627](https://github.com/mzizi-dev/mzizi-registry/pull/627)) rides along.

### Changed — the registry takes `@nyuchi/mzizi-skills` 0.18.0: twelve skills, five of them dev skills (2026-11-04, [#617](https://github.com/mzizi-dev/mzizi-registry/issues/617))

- **The Claude Code plugin moves to 1.7.0** (was 1.6.0), as every earlier skills bump did (#596, #601, #611): `plugin/.claude-plugin/plugin.json` `version`, so a client that updates by version picks up skills 0.18.0. The plugin and marketplace descriptions now say twelve skills at 0.18.0 and name the new ones.
- **Three new dev skills, and `progress-report` extended.** `ship-release`, `registry-propagation` and `pr-gates` join `digital-hygiene` and `progress-report` (dev skills: 2 to 5; all skills: 9 to 12). `package.json` now asks for `>=0.18.0` (a floor, was `>=0.16.0`) and the lockfile resolves 0.18.0. `lib/skills.generated.ts`, which `/v1/skills` and `mzizi_get_skills` serve, and `plugin/skills/`, the public plugin's copy, are regenerated (`pnpm skills:generate`, `pnpm plugin:skills`: 12 skills, 37 plugin files); the other eight skills' text moved with 0.17.0 and 0.18.0. The package also drops `user-invocable: true` from the frontmatter of the existing skills (no skill sets it now), so a Claude Code client that does not default it to true may stop listing them as `/mzizi:<skill>` commands; this is the package's change, not made here.
- **Docs in this repo.** `AGENTS.md` ("Dev skills, progress reports and the merge gate") and `plugin/agents/fundi.md` list all five dev skills.
- **Site/docs/skills impact:** `/v1/skills` and `mzizi_get_skills` serve 12 skills (was 9) once a registry release reaches `main` and the `mzizi-api` pin moves to it; mzizi.dev `/skills` follows from the API at its next build. Any page that says nine skills, or two dev skills, on mzizi-site or docs.mzizi.dev is stale from then.

### Changed — the spacing floor states that a label chip or pill is held on its inline axis (2026-11-04, [#625](https://github.com/mzizi-dev/mzizi-registry/issues/625), [#617](https://github.com/mzizi-dev/mzizi-registry/issues/617))

Owner decision, 2026-11-04, on mzizi-site's spacing guard finding: the floor stays as it is, and a one-line label chip or pill is held by its 14px inline inset, with its block axis being its line height or fixed height. This writes down what the contract runner and its Rust twin already enforce; no size, component or contract changed. The inline half of the finding (`Badge` at 8px, the hero's status pill at 12px) was fixed by #622 and shipped in 4.25.0.

- **Docs.** `BUNDU_FLOOR.spacing`'s comment in `lib/tokens/roles.source.ts` and `docs/sizes-and-density.md` state the rule. mzizi-site's `audit-ui.mjs --guard` should measure a pill on its inline axis only.
- **Tests.** `contracts/spacing-cases.json` gains four cases (27), shared with the Rust evaluator: a hero status pill and a fixed-height badge at 14px inline hold, and at 12px and 8px they fail. `__tests__/spacing-floor.test.ts` pins the rule's wording in the docs and the source comment.

## [4.25.0] - 2026-11-04

Releases `staging` to `main` as the next minor above v4.24.x ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` (and `lib/changelog.generated.ts`) carry 4.25.0. The headline is the second part of the spacing floor ([#617](https://github.com/mzizi-dev/mzizi-registry/issues/617), [#622](https://github.com/mzizi-dev/mzizi-registry/pull/622)): every contract held to the 14px inset, 7px gap and 1.5 body leading in React, Astro and Rust, about 570 gaps and 70 insets fixed, and a per-file ratchet. Release notes are now built from this changelog ([#621](https://github.com/mzizi-dev/mzizi-registry/pull/621)).

### Changed — the spacing floor, part 2: every contract is held to it, in React, Astro and Rust, and every component is ratcheted (2026-11-04, [#622](https://github.com/mzizi-dev/mzizi-registry/pull/622), [#617](https://github.com/mzizi-dev/mzizi-registry/issues/617))

Follows the core ([#618](https://github.com/mzizi-dev/mzizi-registry/pull/618): `BUNDU_FLOOR.spacing`, `--inset-floor`, `--gap-floor`, `--leading-floor`, the base-layer rules). The core made a bare element safe; this holds every explicit value to the floor.

- **Contract runner and Rust twin.** `evaluateSpacing` in `contracts/runner.ts` (run by the React and Astro contract suites) and `spacing_violations` in `mzizi-rs/contract-eval` (run by `contracts_json.rs` over every Rust build that has `identity: contract`) read every element of every rendered state and fail: a `gap-*` or `space-*` under 7px on an element with two or more children; padding under 14px on an element with text of its own that draws an edge (inline axis; block axis too, unless the element is a control, fixes its own height or is inline-level); a negative margin on a text container; a tight `leading-*` on body copy (`p`, `li`, `dd`, `blockquote`, `figcaption`, `td`, `th`). Variants count (`sm:gap-0`). `contracts/spacing-cases.json` (23 cases) is the shared table both answer identically.
- **Components fixed upstream.** About 570 `gap-0.5`, `gap-1`, `gap-1.5`, `space-y-1` (and `-x`/`-y`) in 315 component files (`.tsx`, `.astro`, `.rs`) are now `gap-2` (8px). The contract components' inline padding under 14px is now `px-3.5` (about 70 uses: buttons and inputs at `sm`, badges and status badges, chips, tier and plan pills, table cells, the address cards, the hero eyebrow), table cells and the markdown renderer's cells are `py-3.5`, markdown lists are `space-y-2`, and the alert title is `leading-normal` (was `leading-none`). **Visual change**: small controls, chips and table cells are wider and taller by a few pixels; an app that cannot take it yet sets `data-mzizi-sizes="legacy"` for the base layer and keeps its own classes.
- **Four pinned exceptions, each with a reason** (`SPACING_GAPS`, equal in the Rust evaluator; the stale check reads each exception's own contract components): a chart's 1px bars (`app/bar-chart`), the search field and submit button that join into one segmented control from `sm` (`app/toolbar`), a card that opens with an image bleeding to its edge (`ui/card`), and inline code in running text (`ui/markdown-renderer`). A fifth needs a reviewer to read its reason.
- **Every component, from source.** `__tests__/spacing-floor.test.ts` counts `gap-0`/`gap-px` gaps, `p-0`-style resets and negative margins per file against `__tests__/spacing-floor-baseline.json` (68 files: 22 gaps, 50 resets, 36 negative margins that predate the floor). A file may not exceed its baseline, a file that improved must lower it, and a line carrying `spacing-floor: exception <reason>` is not counted: the lint-style rule for `p-0`, `gap-0` and negative margins on text containers.
- **Rendered geometry guard, specified.** This registry has no browser harness (`scripts/kitesurf.ts` is a remote text probe), so `contracts/spacing-geometry.json` specifies the guard once for the repositories that render pages: control gap, label gap, item gap, text inset and body leading with their minimums, the WCAG 1.4.12 stress (line height 1.5, paragraph spacing 2x, letter spacing 0.12em, word spacing 0.16em, nothing clipped or overflowing) and breakpoints 360, 768 and 1280.
- **Base layer corrected.** The surface padding no longer applies to a bare `role="alert"` or `role="status"` (inline error and live-region text); the `size-*` exemption matches a whole class (`resize-none` no longer exempts a textarea); trailing `!` important utilities are read by both evaluators; the doctrine's exception wording matches the four pinned exceptions.
- **Docs.** `docs/sizes-and-density.md` gains "What fails the build, for spacing"; `contracts/README.md` notes that every contract is held to the floor with no field to write.
- **Not in this change.** Inline padding under 14px on components that no contract covers (about 700 uses) is not yet fixed or counted: the contract runner reads rendered text containers and cannot be pointed at them from source. They are the follow-up under #617.
- **Site/docs/skills impact:** `@bundu/ui` (`mzizi-dev/packages-npm`) takes the new `gap-2`/`px-3.5` classes and `evaluateSpacing` at the next registry pin (its contract tests can call it); mzizi-site's `audit-ui.mjs --guard` and the CLI check read `contracts/spacing-geometry.json`.

### Changed — every release carries notes built from the changelog (2026-11-04, (repository), [mzizi-registry#619](https://github.com/mzizi-dev/mzizi-registry/issues/619))

- The `release.yml` minor release builds its notes first (a new `notes` job fails, before anything is tagged, when `CHANGELOG.md` has no entry since the previous release), tags without the org workflow's auto-generated release, then creates the GitHub release as a draft carrying the notes (the `CHANGELOG.md` entries since the previous release plus a compare link) and publishes it once. The `notes` job that rewrote the release after it was published with `gh release edit` is gone (releases are immutable), and GitHub's list of merged pull requests is no longer appended. No API change.
- The Mzizi Roots crates release (`mzizi-rs-vX.Y.Z`, `publish-crates.yml`) now carries the `CHANGELOG.md` entries added since the previous crates tag and a compare link beside its crate list (it linked the changelog only), fails before anything is published to crates.io when there are none, and is created as a draft and published once.
- Staging patch tags (`v*`) no longer carry GitHub's auto text: `staging-version.yml` tags with the org workflow's `create-release: false` (it has no input for notes) and a new `release` job writes the pre-release with the `CHANGELOG.md` entries the merge added and a compare link. A merge the changelog gate exempts says so.
- The new `release notes` workflow tests the scripts and, on a `release/` pull request into `main`, fails when the release would have no changelog entries and prints the notes in the run summary. `AGENTS.md` gains "Release notes (hard rule)".

## [4.24.0] - 2026-11-04

Releases `staging` to `main` as the next minor above v4.23.x ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80); highest tag v4.23.2). `package.json`, `README.md` and `content/changelog/releases.json` (and `lib/changelog.generated.ts`, generated from it) carry 4.24.0. The headline is the spacing floor ([#617](https://github.com/mzizi-dev/mzizi-registry/issues/617), [#618](https://github.com/mzizi-dev/mzizi-registry/pull/618)): `BUNDU_FLOOR.spacing` (14px inset, 7px gaps, 1.5 body leading), `--inset-floor`, `--gap-floor`, `--leading-floor`, base-layer defaults, canon, `/v1/tokens` and doctrine. A minor under the standing policy: only a major needs the owner.

### Added — the spacing floor: 14px inset, 7px gaps, 1.5 body leading, that nothing can go under (2026-11-04, [#618](https://github.com/mzizi-dev/mzizi-registry/pull/618), [#617](https://github.com/mzizi-dev/mzizi-registry/issues/617))

Owner, 2026-11-04: "these are the minimums that you can't cross ... when you have padding, we have a minimum padding allowance between items ... even if we don't do anything or add any padding or anything, there's already a default padding that cannot go under a certain number ... update everything, release everything to main." The Bundu floor had minimums for text (17/14px), hit area (49px), the drawn control (28px) and contrast; it had none for space, and `roles.source.ts` listed "the numeric spacing scale" as not a role. This is the core: the numbers, the tokens and the base-layer rules. The component audit, contract and Rust parity, geometry guard and lint-style tests follow in their own pull request.

- **One definition.** `BUNDU_FLOOR.spacing` in `lib/tokens/roles.source.ts`: `insetPx` 14 (2 x 7; padding between text and its container edge), `controlGapPx` 7 (adjacent interactive controls, visible edge to visible edge; hit regions may touch, never overlap), `labelGapPx` 7 (a label and its field), `itemGapPx` 7 (sibling items of a list, grid, stack or toolbar) and `leadingBody` 1.5 (body line height, WCAG 1.4.12). The scale itself stays structural; its minimums are invariants.
- **Tokens.** `--inset-floor` (0.875rem), `--gap-floor` (0.4375rem) and `--leading-floor` (1.5) in `:root` of `mzizi-tokens-globals.css`, never lowered by a density layer. Two new fixed size roles, `spacing-inset-floor` and `spacing-gap-floor` (Tailwind `px-inset-floor`, `p-inset-floor`, `gap-gap-floor`), so every platform token file (Swift, Kotlin, ArkTS, React Native, Python, Rust and the TypeScript roles) carries 14 and 7 as it carries 49. `data-mzizi-sizes="legacy"` steps out of the floor (the three variables become 0, 0 and 1).
- **Base layer.** A component with no padding utilities cannot go under the floor: a bare control (`button`, `select`, `textarea`, a text `input`, button-like and menu roles) gets `padding-inline: var(--inset-floor)`; a bare text surface (a native `dialog`, `[popover]`, an alert, a status, a tooltip, a card with no structured children) gets `padding: var(--inset-floor)`; a list, group, toolbar, tablist, radiogroup or fieldset gets `gap: var(--gap-floor)`; `body` gets `line-height: max(var(--lh-body), var(--leading-floor))`. The rules step aside for an icon-only or empty button, a fixed square (`size-*`), a calendar day and the native checkbox, radio, range, colour and file inputs, and for a card whose padding lives on its slot children (padding both would pad twice). A control's block axis is held by its height floors, because 14px of block padding does not fit a control drawn at 28px. A utility on the element is the author's own value and wins, as for the hit-area rule; the following pull request holds every explicit value to the floor.
- **Canon, JSON and API.** `/v1/brand` `brand_meta.accessibility` gains `minInset` 14, `minControlGap` 7, `minLabelGap` 7, `minItemGap` 7 and `minBodyLeading` 1.5 (the build fails if they disagree with `BUNDU_FLOOR.spacing`). `/v1/tokens` gains `spacingFloor` (and `--inset-floor`, `--gap-floor`, `--leading-floor` in its CSS). The globals JSON twin's `scale.density.bunduFloor` carries `spacing`, and `floorPx` gains `inset`, `gap` and `leading`.
- **Doctrine and docs.** New "Spacing Floor" section in the `brand-guidelines` doctrine (what `mzizi_get_doctrine` and `/v1/doctrine` serve), the Bundu Order lists it, and `docs/sizes-and-density.md` gains "The spacing floor".
- **Tests.** New `__tests__/spacing-floor.test.ts`: the numbers, the canon, `/v1/tokens` and stylesheet agree; the two roles are fixed; no density layer lowers a variable; only the legacy block steps out; the base-layer rules exist and sit in the base layer; every platform file carries 14 and 7. `bundu-floor.test.ts` and `density.test.ts` pin the new constant and JSON keys.
- **Compatibility.** An app that takes this version sees bare controls and text surfaces padded, and bare lists and toolbars spaced, where it set nothing; an app that sets its own spacing sees no change from the base layer. Opt out with `data-mzizi-sizes="legacy"`.
- **Site/docs/skills impact:** mzizi.dev and docs.mzizi.dev need a spacing-floor page and token table; the agent skills (`mzizi-design` and any skill that mentions spacing or sizes), the CLI check, and the MCP `mzizi_get_tokens` / `mzizi_get_doctrine` / `mzizi_check_accessibility` should state it; `@bundu/ui` picks it up at the next registry pin (`--inset-floor`, `--gap-floor`, `--leading-floor`, `BUNDU_FLOOR.spacing`).

### Changed — AGENTS.md gains a "Merge convention" section for the new `staging` queue rules (2026-11-03, [#616](https://github.com/mzizi-dev/mzizi-registry/pull/616))

Documentation only; no shipped content, API response or package changes. The section records squash through the merge queue (`gh pr merge <n> --squash --auto`, never `--admin`); the `staging` queue's target config (`SQUASH` and no 5-minute wait, applied by the owner in the repository rulesets, and verified live on 2026-11-03 as still `REBASE` with the wait); the linear-branch rule until it lands, because a rebase queue drops a branch with a merge commit (`MERGE_CONFLICT`); enqueue as soon as the merge gate is met; the issue line every PR body needs; forward-porting `main`-only commits (the pin bots') to `staging` before a release, and comparing trees, not counts, after a squash release; and that minors and patches release automatically while only a major needs the owner's go-ahead.

## [4.23.0] - 2026-11-03

Releases `staging` to `main` as the next minor above v4.22.x ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80); highest tag v4.22.2). `package.json`, `README.md` and `content/changelog/releases.json` (and `lib/changelog.generated.ts`, generated from it) carry 4.23.0. The headline is the Bundu floor (#597, #614): body text 17px, captions 14px and a 49px hit region on every control, on every device, with the WCAG 7:1, 4.5:1 and 3:1 contrast floors (#610, carried by #614). It is **breaking for visual size** (an app that takes it without `data-mzizi-sizes="legacy"` gets larger text and controls) and a minor under the standing policy: only a major version bump needs the owner's approval, and v1 is far away.

### Changed — the Bundu floor: body text 17px, captions 14px, a 49px hit region on every control, on every device (2026-11-02, [#597](https://github.com/mzizi-dev/mzizi-registry/issues/597))

Owner rulings, 2026-11-02: the minimum must be as high as possible, because Bundu sets the standard for outdoor reading and for people who find technology hard (older users, African and emerging markets), and it is a standard Bundu will stand by. Text: "it's either 14px or 17". Hit area: 7 x 7 = 49px, above Apple's 44. The radii stay exactly 4/7/12/14/17 and a pill (the 7px unit). **Breaking for visual size:** an app that takes this version without `data-mzizi-sizes="legacy"` gets larger text and larger controls. The migration note is `docs/sizes-and-density.md`.

This branch also carries [#610](https://github.com/mzizi-dev/mzizi-registry/pull/610) (the WCAG 7:1, 4.5:1, 3:1 contrast floors, below), merged in so the two do not conflict; its button-label roles (now five, with `destructive-foreground`) stay at 4.5:1 pending the owner's ruling.

- **One definition.** `BUNDU_FLOOR` in `lib/tokens/roles.source.ts` holds the floors: `bodyPx` 17, `captionPx` 14, `hitAreaPx` 49, `visibleControlMinPx` 28, and the contrast ratios (7 / 4.5 / 3, with the APCA bars). The token generators, `contracts/runner.ts`, `mzizi-rs/contract-eval`, `lib/tokens/index.ts` and every test read or are held to it; `brandMeta` (`/v1/brand`) now says 49 and the build fails if it disagrees.
- **Text, before to after.** Body 17px on every device (was 17 phone, 16 tablet, 15 desktop). `--fs-small` (`text-body-sm`) 14px (was 15 phone). `--fs-caption` 14px (was 12). `--fs-h6` 17px (was 16; 15 on desktop). Desktop `--fs-h5`, `--fs-h6` and `--fs-body-lg` no longer step down below 17 and 18. Tailwind's own `text-xs` (12px) and `text-base` (16px) now resolve to 14px and 17px (`--text-xs`, `--text-base`), so a component that names them paints the floor. The badge `fontSize` token is 14px (was 10 and 11), 24px tall (was 20).
- **Hit area, before to after.** Every control keeps a 49px hit region on every pointer. Touch: `--size-touch`, `-control`, `-control-sm`, `-control-icon`, `-field`, `-field-sm` 49px (was 44); `-control-lg` 56px (was 48). `--target-floor` is 49px and is no longer lowered to 24px at desktop density. Desktop controls may be drawn at 28 to 40px (new `--control-floor`, 28px) and keep the 49px hit region through a transparent `::after` (`@layer base` `hit-area` rule on `button`, `summary`, button-like roles and `.hit-area`); native fields (`--size-field`, `-field-sm`) cannot carry a pseudo-element and are drawn at 49px on desktop (was 36 and 32). `FLOOR_FINE_PX` (24) and `BODY_FLOOR_FINE_PX` are removed; `FLOOR_COARSE_PX` is 49, and `FLOOR_VISIBLE_FINE_PX`, `BODY_FLOOR_PX`, `CAPTION_FLOOR_PX` are new.
- **Components.** All arbitrary `text-[8px]` to `text-[13px]` and `text-[0.Nrem]` (about 340 uses in 150 files, in the `.tsx`, `.astro` and `.rs` builds) are now `text-sm` (14px); chart axis and label sizes are 14px; the badge and status badge are `h-6` (was `h-5`) so 14px text fits; `native-select` takes `h-field` and `h-field-sm` (was `h-12` and `h-8`). The contracts' density rows and prose follow (button, input, native-select and the Discover rows that read the roles).
- **Contracts and the Rust evaluator.** `evaluateDensity` (TypeScript) and `run_density` (Rust) fail any interactive control whose hit region is under 49px on either pointer, or a button-like control drawn under 28px. `ROLE_HEIGHTS` is updated in both. Rows that predate the floor (links and controls on literal `h-11`/`h-12` classes, about 40 rows) are pinned in `HIT_AREA_GAPS` (TypeScript and Rust copies, held equal by a test), so a new row cannot join the list unseen.
- **Tests.** New `__tests__/bundu-floor.test.ts` fails when any default type step is under its floor (17px, or 14px for secondary text), in any layer; when a floored size role is under 49px; when `--target-floor` is lowered or the `hit-area` rule is gone; when a desktop control is drawn under 28px or a native field under 49px; when a copy of the floor disagrees with `BUNDU_FLOOR`; or when a registry component names an arbitrary text size under 14px. `__tests__/density.test.ts` follows the new rules.
- **Doctrine.** New section "The Bundu Order" in `brand-guidelines` (the 7px unit, radii 4/7/12/14/17 and a pill, the P7 and P17 steps, the 17-degree offset, and how 17, 14 and 49 derive), with the provenance sentence from the owner; Touch Targets, Typography, the mobile-first principle, the primitives node and the three AI-instruction prompts say 49px, 17px and 14px.
- **Compatibility.** `data-mzizi-sizes="legacy"` still restores the 2026-11-01 sizes (48px targets, 16px body, 12px captions) and now also `--control-floor`; it steps out of the floor and is documented as such.
- **Breaking (machine-readable twin).** `scale.density.floorPx` in `design-system/tokens.json` and the globals JSON has new keys `{ hitArea, visibleFine, body, caption }`. The 4.21.0 keys `{ coarse, fine, bodyFine }` stay for one release as deprecated aliases carrying the new values (`coarse` 49, `fine` 49 (was 24), `bodyFine` 17 (was 14)); read the new keys. A search of `mzizi-dev/packages-npm` (`scripts/`, sync tooling) found no reader of `floorPx`. `scale.density.bunduFloor` carries `BUNDU_FLOOR`.
- **The hit-area rule steps aside where it would collide.** It no longer applies to an element that carries its own `after:` utility (checkbox, switch, radio-group, the tabs line), to a calendar day (`[data-day]`), or to menu and listbox rows (`menuitem*`, `option`), which take `min-height: var(--target-floor)` instead of a 49px overlay. `contracts/runner.ts` and `mzizi-rs/contract-eval` count the hit region as 49px only where the rule provably applies (no own `after:`, no overflow clipping), and `contracts/hit-region-cases.json` holds both to the same answers. Rust `run_density` skips an unreadable row exactly as the runner does.
- **Text that fits.** Unread counts, initials and small badges that sat in `size-4`/`size-5`/`h-5` boxes (notification bell, chat list, conversation row, read receipts, dao proposal card, comment on paragraph, health dashboard, sidebar badge, kbd, permission badge, field separator) are now `h-6 min-w-6 leading-none`, so 14px text fits; a test fails if a 14px+ text size shares a class string or an element with a `size-3..5` or `h-3..5` box.
- **Canon and the installed token file.** `/v1/brand` typography Body is 17px (was 16), H6 17px (was 16), Caption 14px (was 12), and the build fails if a canon scale row is under its floor. The hand-kept `mzizi-tokens-typescript.ts` (type scale, touch targets and `componentTokens`: badge 24px/14px, input and button 49px) meets the floor; the other platform files already carry 49px, and a test reads them all.
- **Site/docs/skills impact:** the agent skills (`@nyuchi/mzizi-skills` 0.16.0) still teach 44px and 36px at desktop, and mzizi.dev and docs.mzizi.dev state the 44px and 24px floors; both need a follow-up. `/v1/brand` and `/v1/tokens` serve 49px, 17px and 14px once the gateway pin moves to this commit.

### Changed — body text meets WCAG 7:1; contrast minimums are enforced (2026-11-02, [#399](https://github.com/mzizi-dev/mzizi-registry/issues/399))

Owner, 2026-11-02: "adopt a WCAG 7:1 floor for body text. We should have minimums set". The token role gate now enforces three WCAG 2 minimums beside the APCA bars, and `pnpm tokens:sync` and `pnpm tokens:verify` fail when a default role is under its minimum.

- **The three minimums** are named exports next to `BODY`, `NON_BODY` and `UI` in `lib/tokens/roles.source.ts`: `WCAG_BODY = 7` (body text, on `base` and `surface`, both themes), `WCAG_NON_BODY = 4.5` (the `nonBody` rule: captions, timestamps, metadata) and `WCAG_UI = 3` (the `UI` rule, WCAG 1.4.11: focus rings, control edges). `wcagFloor()` and `wcagMin()` read them. A rule's own `wcag` can only raise its bar, and a rule that declares a lower one is a violation. `roleGate()` reports the minimum in every result.
- **Light secondary text got darker.** `--text-secondary`, and `--muted-foreground` with it, was `#575655` (6.59:1 on `base`, 6.30:1 on `surface`) and is now `#504F4E` (7.36:1 and 7.04:1). `textRamp()` in `scripts/render-globals-css.ts` walks it. Dark was already above 7:1 and does not move, nor does `--text-primary` or `--text-tertiary` (4.86:1 and 4.65:1 in light, over 4.5:1).
- **The `-text` tier is measured at 7:1 too.** `textOnBaseTier()` walks each family's text variant until it clears Lc 75 and 7:1 on `base` and `surface`. Fourteen light `-text` values moved, and six status and attestation text roles that were derived from them now alias them. Dark values did not move.
- **`--destructive`** stays canon `#B3261E` (the value of `--error`, and `--status-error` follows it). Its `destructive-foreground` joins the named exception below, so one semantic keeps one red. **Pending owner confirmation (2026-11-02);** the alternative is to darken the fill to `#AA241D` everywhere (7.05:1) and move canon `error` with it.
- **One named exception.** `primary-foreground`, `brand-accent-foreground`, `app-accent-foreground`, `sidebar-primary-foreground` and (pending owner confirmation) `destructive-foreground` hold 4.5:1 on their fill instead of 7:1 (APCA Lc 75 still applies; they measure 5.40:1; `destructive-foreground` measures 6.54:1, Lc 86). They are button labels, and the fill is each brand's `-aa` tier, which is 4.5:1 under white by definition, so 7:1 would darken every brand's action colour: an owner decision. The gate prints the exception and `__tests__/tokens-wcag-minimums.test.ts` pins the set.

Light values that moved (old to new; WCAG and APCA are measured on `base` / `surface`; the table lists text roles only):

| Token                                               | Old     | WCAG old    | APCA Lc old | New     | WCAG new    | APCA Lc new |
| --------------------------------------------------- | ------- | ----------- | ----------- | ------- | ----------- | ----------- |
| `--text-secondary / --muted-foreground`             | #575655 | 6.59 / 6.30 | 78.2 / 75.3 | #504F4E | 7.36 / 7.04 | 81.1 / 78.1 |
| `--mineral-terracotta-text`                         | #8E4928 | 6.03 / 5.77 | 75.4 / 72.5 | #7B3F23 | 7.33 / 7.01 | 80.6 / 77.6 |
| `--mineral-copper-text`                             | #93452A | 6.05 / 5.78 | 75.4 / 72.5 | #7E3B24 | 7.45 / 7.12 | 80.9 / 77.9 |
| `--heritage-savanna-text`                           | #725915 | 5.99 / 5.73 | 75.5 / 72.6 | #614C12 | 7.41 / 7.09 | 81.1 / 78.2 |
| `--heritage-sunset-text`                            | #A43310 | 6.18 / 5.91 | 75.4 / 72.4 | #8F2C0E | 7.46 / 7.13 | 80.3 / 77.4 |
| `--heritage-river-text`                             | #006064 | 6.62 / 6.33 | 77.8 / 74.8 | #00585C | 7.41 / 7.09 | 80.7 / 77.8 |
| `--heritage-hematite-text`                          | #4A616B | 5.88 / 5.63 | 75.1 / 72.2 | #3E515A | 7.47 / 7.15 | 81.4 / 78.5 |
| `--heritage-kalahari-text`                          | #675C46 | 5.91 / 5.66 | 75.3 / 72.4 | #564E3B | 7.42 / 7.09 | 81.2 / 78.3 |
| `--exp-ember-text`                                  | #843D20 | 7.08 / 6.77 | 79.6 / 76.6 | #803B1F | 7.37 / 7.05 | 80.6 / 77.7 |
| `--exp-acacia-text`                                 | #4D5615 | 7.11 / 6.80 | 80.1 / 77.1 | #4B5415 | 7.33 / 7.01 | 80.9 / 77.9 |
| `--exp-fern-text`                                   | #175E17 | 7.13 / 6.82 | 79.8 / 76.9 | #175C17 | 7.33 / 7.01 | 80.5 / 77.6 |
| `--exp-lagoon-text`                                 | #165B51 | 7.13 / 6.82 | 80.0 / 77.0 | #16594F | 7.34 / 7.02 | 80.7 / 77.7 |
| `--exp-storm-text`                                  | #284CA6 | 7.07 / 6.76 | 79.6 / 76.6 | #274AA1 | 7.32 / 7.01 | 80.5 / 77.5 |
| `--exp-dusk-text`                                   | #742AAD | 7.06 / 6.75 | 79.0 / 76.1 | #6F28A6 | 7.47 / 7.14 | 80.5 / 77.5 |
| `--exp-protea-text`                                 | #932464 | 7.06 / 6.75 | 78.9 / 75.9 | #8F2361 | 7.32 / 7.00 | 79.8 / 76.9 |
| `--status-danger-text / attestation-community-text` | #844425 | 6.67 / 6.38 | 78.1 / 75.2 | #7B3F23 | 7.33 / 7.01 | 80.6 / 77.6 |
| `--attestation-domain-text`                         | #894027 | 6.69 / 6.40 | 78.1 / 75.2 | #7E3B24 | 7.45 / 7.12 | 80.9 / 77.9 |
| `--destructive-text`                                | #9F221B | 6.95 / 6.65 | 78.1 / 75.2 | #98201A | 7.39 / 7.07 | 79.7 / 76.8 |

`--status-danger-text`, `--attestation-community-text` and `--attestation-domain-text` now alias `--mineral-terracotta-text` and `--mineral-copper-text` in both themes (the same dark values as before). The doctrine text (`brand-guidelines.mdx`, `semantic-tokens.mdx`, `CONTRIBUTING.md`, `design-system/README.md`, `mzizi-tokens` README) and `accessibility.standard` in `brand.source.ts` state the minimums. The platform token files regenerate.

## [4.22.0] - 2026-11-02

Releases `staging` to `main` as the next minor above v4.21.x ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` (and `lib/changelog.generated.ts`, generated from it) carry 4.22.0. The headline is `@nyuchi/mzizi-skills` 0.16.0 in the Claude Code plugin (1.6.0), which brings six skill descriptions inside claude.ai's 1024-character limit.

### Changed — the registry takes `@nyuchi/mzizi-skills` 0.16.0 (2026-11-02)

- **The Claude Code plugin moves to 1.6.0** (was 1.5.0), as 1.4.0 and 1.5.0 did with their skills bumps (#596, #601): `plugin/.claude-plugin/plugin.json` `version`, so a client that updates by version picks up skills 0.16.0.
- **Skills 0.16.0 is on npm** (agent-tools #320). `package.json` now asks for `>=0.16.0` (a floor, as before; was `>=0.15.0`) and the lockfile resolves 0.16.0. `lib/skills.generated.ts`, which `/v1/skills` and `mzizi_get_skills` serve, and `plugin/skills/`, the public Claude Code plugin's copy, are regenerated (`pnpm skills:generate`, `pnpm plugin:skills`; both `:check` variants pass: 9 skills, 33 plugin files). The two plugin descriptions that named 0.15.0 now name 0.16.0.
- **What changed in the skills:** they teach Apple-aligned sizes (44px touch, 36px at desktop density) and the size roles (owner, 2026-11-01); six skill descriptions fit claude.ai's 1024-character limit; `mzizi-language` says four pilots have run, not two.
- **Order matters:** the skills teach the new sizes before this registry's tokens carry them. The tokens change is #598 (not merged here), so until it lands an agent that follows the skills asks for 44px while `--size-touch` still reads 56px. The owner's ruling that Apple's guidance wins is in agent-tools #316.
- **Site/docs/skills impact:** mzizi.dev `/skills` and `/v1/skills` serve 0.16.0 once the gateway pin moves to this commit; `mzizi-site`'s rendered gate stops refusing "Two pilots have run" on the `mzizi-language` page. docs.mzizi.dev brand-guidelines and touch-target pages still say 48px/56px until #598.

### Changed — `domutils` 3.2.2 to 4.0.2 for the contract runner (2026-11-02, [#494](https://github.com/mzizi-dev/mzizi-registry/pull/494))

`domutils` 4 no longer exports `isTag`, so `contracts/runner.ts` imports it from `domhandler`, where it lives. `css-select` 6 keeps its own `domutils` 3.2.2, so selector evaluation is unchanged. Dev-only; no component, contract or published package changes.

## [4.21.0] - 2026-11-02

Releases `staging` to `main` as the next minor above v4.20.x ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` carry 4.21.0. The headline is the Apple-aligned sizes and the desktop density layer (#597); the entry below was filed under 4.19.0 by mistake and is moved here.

### Changed — `@bundu/ui` takes a minor bump for the Apple-aligned sizes (2026-11-02, [#597](https://github.com/mzizi-dev/mzizi-registry/issues/597))

Owner, 2026-11-02: `@bundu/ui` gets a minor bump, not a major. `docs/sizes-and-density.md` and the entry under 4.18.0 no longer recommend a major. Because a minor can reach apps on a caret range, an app that is not ready sets `data-mzizi-sizes="legacy"` before it takes the version. Documentation only; nothing is published here.

### Fixed — the public plugin manifest drops the unrecognised `$schema` key (2026-11-02)

The Claude plugin sync warned that `plugin/.claude-plugin/plugin.json` has an unrecognised top-level key `$schema` and stripped it. The key is removed so the manifest is exactly what the sync keeps. Nothing else in the plugin changes.

### Changed — **Breaking for pinned consumers**: touch sizes follow Apple's HIG and sizes step down on desktop (2026-11-01, [#597](https://github.com/mzizi-dev/mzizi-registry/issues/597))

- **Touch (coarse pointer):** the touch floor is **44px** (was 48px) and the default control, field and touch target is **44px** (was 56px; small 48 to 44, large 56 to 48, icon 48 to 44). Source: Apple HIG Buttons ("a hit region of at least 44x44 pt") and Accessibility (iOS default control 44x44 pt). Body text on a phone is **17px** (was 16px, Apple's iOS default), small 15px, h1 34px (was 48px). The 10px badge text is 11px (Apple's iOS minimum).
- **Density layer, defined once in the token layer:** tablet (`min-width: 48rem`) steps type down (body 16px); desktop (`min-width: 64rem`, `pointer: fine`, `hover: hover`, and no coarse pointer anywhere, so a touchscreen laptop keeps 44px) steps targets to 28 to 40px (default 36px) and body to 15px. Floors that never move: targets 24px (WCAG 2.2 SC 2.5.8), desktop body 14px. Density is about size only; it is not a network-quality signal.
- **New token `--target-floor`** (44px; 24px under desktop density). `--spacing-touch-min` now resolves to it instead of the literal `3rem`, and every floored size role is `max(var(--size-*), var(--target-floor))`. A brand pack that moves a `--size-*` variable still cannot lower it; `--target-floor` is set only in the token layer's `:root` and density blocks.
- **Compatibility alias:** `<html data-mzizi-sizes="legacy">` restores every pre-2026-11-01 size, including the 48px floor. Migration table: `docs/sizes-and-density.md`.
- **Components:** `button`, `input` and `ui-variants` (`buttonVariants`, `inputClasses`) take their heights from the size roles (`h-control`, `h-control-sm`, `h-control-lg`, `h-field`) in `.tsx`, `.astro` and `.rs`, instead of `h-12`/`h-14`. The contract runner and `mzizi-rs/contract-eval` read the roles; `min_height` is judged on a coarse pointer (44). Contracts `ui/button`, `ui/input` and eight Discover and site contracts carry the new density rows.
- **Platform files** (Swift, Kotlin, ArkTS, React Native, Python, Rust, TypeScript) and `/v1/tokens` carry the new values. **Not changed here:** `.mz` files, the app-density components (already 44 to 48px on touch), and the 130-odd marketing components that hard-code `h-12`/`h-14`.
- **Semver:** the registry release is a minor under the org policy. Owner decision 2026-11-02: `@bundu/ui` takes a **minor** bump, not a major; apps that are not ready use `data-mzizi-sizes="legacy"`. (The first draft of this entry recommended a major.) Publishing is not part of this change.
- **Site/docs/skills impact:** mzizi.dev token and doctrine pages, docs.mzizi.dev brand-guidelines and touch-target pages, and the `mzizi-design`, `mzizi-architecture`, `mzizi-roots` and `mzizi-language` skills that say 48px/56px.

## [4.20.0] - 2026-11-01

Releases `staging` to `main` as the next minor above v4.19.x ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` (and `lib/changelog.generated.ts`, generated from it) move to 4.20.0. It carries the Claude Code plugin at **1.5.0** with `@nyuchi/mzizi-skills` 0.15.0, which brings back `mukoko-design` (nine skills, #601). The Mzizi Roots crates are unchanged at 0.7.0. Nothing breaks.

### Changed — the Claude Code plugin is 1.5.0: `@nyuchi/mzizi-skills` 0.15.0 brings back `mukoko-design` (2026-11-01, [#589](https://github.com/mzizi-dev/mzizi-registry/issues/589))

- **`@nyuchi/mzizi-skills` is required at `>=0.15.0`** (it was `>=0.14.0`). `pnpm skills:generate` regenerates `lib/skills.generated.ts`, which `/v1/skills` serves once the API pin moves, and `pnpm plugin:skills` regenerates `plugin/skills/`, now 9 skills in 33 files.
- **`mukoko-design` is back** (agent-tools#297), restored from the bundle 0.8.0 dropped and updated to today's sources.
  - The mark, lockup, app icon and favicon files are copied byte for byte from `mukoko-dev/mukoko-news` `public/`, and `SOURCES.md` records each file's source and SHA-256.
  - It follows the current mark doctrine: the full-palette Seed of Life at every size, with no mono reduction; the app icon on deep tanzanite `#1A0033`; and a lowercase `mukoko` wordmark.
  - Its mineral values and meanings come from `mzizi_get_tokens`.
- **`mzizi-design`** now points to `mukoko-design` for Mukoko's brand files.
- `plugin/.claude-plugin/plugin.json` is 1.5.0, and its description and the marketplace's name nine skills.

## [4.19.0] - 2026-11-01

Releases `staging` to `main` as the next minor above v4.18.x ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` (and `lib/changelog.generated.ts`, generated from it) move to 4.19.0. It carries the Claude Code plugin at **1.4.0** with `@nyuchi/mzizi-skills` 0.14.0 (eight skills, including the new `mzizi-architecture`), the `/mzizi:component` and `/mzizi:scaffold` commands, the `fundi` agent and the house-rules hooks (#596); attestation provenance in `ui/mzizi-verified-badge` and `app/tier-status` 1.2.0 (#593); and GitHub release notes from this file on every `main` release (#594, #595). The Mzizi Roots crates are unchanged at 0.7.0. Nothing breaks.

### Changed — the Claude Code plugin is 1.4.0: `@nyuchi/mzizi-skills` 0.14.0 and the house-rules hooks (2026-11-01, [#589](https://github.com/mzizi-dev/mzizi-registry/issues/589))

- **`@nyuchi/mzizi-skills` is required at `>=0.14.0`** (it was `>=0.13.0`). `pnpm skills:generate` regenerates `lib/skills.generated.ts`, which `/v1/skills` serves, and `pnpm plugin:skills` regenerates `plugin/skills/`, now 8 skills in 15 files.
  - **New skill: `mzizi-architecture`.** The helix, read live; the shell installed first (AppShell or DiscoverShell from `@bundu/ui`), with a check that every page uses it; and the system architecture.
  - **`mzizi-design`** adds Apple's HIG as the baseline, with where Mzizi overrides it, and attestation provenance (#593).
  - **`mzizi-language`** now says that programs exist (C1–C10).
  - **`mzizi-roots`** names the 0.7.0 crates and the contract counts.
  - **`digital-hygiene`** carries the hardened `hygiene.sh` (agent-tools#279).
- **`plugin/hooks/`, the Mzizi house rules, as a Claude Code hooks module (`hooks.json` → `register.ts`).**
  - It attaches the rules as `prompt.submit` context on each typed prompt.
  - It refuses a raw hex colour that a `Write` or `Edit` introduces into a styled file. Token, palette, brand, minerals, generated and fixture paths, SVG, JSON and Markdown are exempt, and so is a file marked `mzizi-allow-hex`.
  - It adds a `/mzizi` command.
  - `prompt.submit` was chosen because a plugin that answers `prompt.compose` and `prompt.context` first, and never calls `next`, skipped both live. `plugin/README.md` says why.
  - `claude plugin validate plugin/` passes, and `claude plugin test plugin/` passes 5 of 5 (`hooks/register.test.ts`).
  - The root `tsconfig.json` and ESLint config leave `plugin/hooks/` out, because the module is typed against Claude Code's own API.
- **`plugin.json` 1.4.0** (minor: a skill, two commands, an agent and the hooks are added). Its description and the marketplace entry now name the eight skills, the commands, the agent and the hooks. `plugin/README.md` is new and lists every part.

### Added — the Claude Code plugin's `/mzizi:component` and `/mzizi:scaffold` commands and the `fundi` agent, restored and brought current (2026-11-01, [#589](https://github.com/mzizi-dev/mzizi-registry/issues/589))

- **`plugin/commands/component.md` (`/mzizi:component <name>`)** fetches a component through `mzizi_get_component`, Rust first. It shows the crate, the `cargo add` line and the contract, then `mzizi add <name> --target astro`, then the React build by its full `https://api.mzizi.dev/v1/ui/<name>` URL.
- **`plugin/commands/scaffold.md` (`/mzizi:scaffold <goal>`)** explores the project, **checks that the app shell is installed** (AppShell or DiscoverShell from `@bundu/ui`, in one layout every page uses), and proposes the smallest set of edits for review. The shell comes first when it is missing.
- **`plugin/agents/fundi.md`**, the architecture agent: it loads the skills, uses only the MCP tools that exist today (`mzizi_search`, `mzizi_get_component`, `mzizi_get_architecture`, `mzizi_get_tokens`, `mzizi_get_doctrine`, `mzizi_get_skills`, `mzizi_check_accessibility` and the docs tools), and puts the shell first and the upstream change ahead of any local fork.
- These lived in the private plugin that was retired on 2026-09-30 (agent-tools `6ea5799`), whose copies named tools that no longer exist (`mzizi_read_documents`, `get_brand_tokens`) and a model by name. `__tests__/plugin-manifest.test.ts` now checks the commands and the agent: each has a description, none names a retired tool, a retired host or a model, and every `npx shadcn add` uses the full API URL.
- `plugin/.claude-plugin/plugin.json` names its JSON Schema (`$schema`).

### Changed — GitHub releases carry the CHANGELOG entries they ship (2026-11-01)

- Owner, 2026-11-01: a release is not done until its tag and its GitHub release, with notes from `CHANGELOG.md`, exist on the merge commit on `main`. `release.yml` gains a `notes` job that, after the tag job, rewrites the release body: every `CHANGELOG.md` entry added since the previous `vX.Y.0` tag (`.github/scripts/release_notes.py`, the same script as `mzizi-dev/mzizi-site` and `mzizi-dev/mzizi-benchmarks`, adapted from `mzizi-dev/mzizi`), then GitHub's list of merged pull requests. Before, the notes were the pull-request list alone (v4.18.0's are). The tag job is `nyuchi/.github`'s reusable workflow, so the notes are a separate job here rather than a change there.
- **The job checks out trusted `main`, never the triggering run's commit**, and reads that commit only as data, by SHA (`git show <sha>:package.json` and `:CHANGELOG.md`); it runs only after CI passed on a push to `main`, or by hand. Semgrep's `scan` flagged the first version, which checked out `workflow_run.head_sha`.
- It acts only when `v<package.json version>` points at the commit, so a doc-only merge leaves the release alone. A manual run on a released commit rewrites that release's notes, so v4.18.0 can be corrected once this is on `main`.
- Checked: `actionlint` and `yamllint` pass, and the script over `v4.17.0..v4.18.0` prints the four 4.18.0 entries.

### Added — attestation provenance: "via OpenStreetMap · checked 14 Mar 2026" (2026-11-01, [#577](https://github.com/mzizi-dev/mzizi-registry/issues/577))

- **An attestation can say where it came from and when it was checked.** A stored record now takes optional `source` (a short id, `"osm"`), `sourceRef` (the source's own reference, kept, never shown) and `checkedAt` (an ISO date or date-time). Kweli imports OpenStreetMap verifications (`check_date`, survey tags) this way, as `community` attestations: the chip is still "Community Vouched", never a level, and the vocabulary is still the closed set of three.
- **`mzizi-trust-tier-data`**: `AttestationRecord`, `normalizeAttestationRecords` (keeps the provenance; first seen wins), `ATTESTATION_SOURCES` (`osm` → "OpenStreetMap"), `attestationSourceName`, `parseCheckedAt`, `formatCheckedAt` and `attestationProvenance`. A date is never invented: no `checkedAt`, or one that does not parse or names a day that does not exist, gives "via OpenStreetMap" with no date. An unknown source id is shown as the id, escaped like any text. The date comes from the locale (default `en-GB`), in UTC so the day never shifts. `normalizeAttestations` is unchanged for every input it accepted, except that an inherited property name (`"toString"`) is no longer taken for an attestation type.
- **`ui/mzizi-verified-badge` 1.2.0** (Astro and React): an attestation badge with provenance keeps its canonical name as its `aria-label`; the line is its `aria-description` and the second line of its `title`, with `data-source` and `data-checked-at`. New props `locale`, `sourceNames`, `provenanceWords`.
- **`app/tier-status` 1.2.0** (Astro and React): the chip adds a second line (`data-slot="tier-attested-provenance"`) read with its name, the date as a `<time datetime>`. New props `locale`, `sourceNames`; `copy` takes `via` and `checked`.
- **Contrast**: the line uses the chip's own APCA-gated on-container pair. Measured |Lc|: community 82.9 / 88.4, business 90.3 / 94.8, domain 84.0 / 82.8 (light / dark), all over the body bar (75) the caption needs only 60 of.
- **No provenance, no change**: snapshots taken from the builds before this change hold the markup byte for byte. `ui/mzizi-trust-meter` renders no attestation chips and is unchanged (2.2.0). No Rust build exists for these components.

## [4.18.0] - 2026-11-01

Releases `staging` to `main` as the next minor above v4.17.x ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` (and `lib/changelog.generated.ts`, generated from it) move to 4.18.0, and the Mzizi Roots crates move to **0.7.0** (`[workspace.package] version` and the path-dependency versions; `mzizi-mongodb` now requires `mzizi-data` and `mzizi-harness` `>=0.7.0`), because two new crates join the workspace. It carries the first two Rust builds of [#472](https://github.com/mzizi-dev/mzizi-registry/issues/472): `mzizi-resilience`, the N5 core, with a `contracts/lib/` contract for each of its six primitives (#584, #585), and `mzizi-chaos-engine`, the N8 seeded chaos engine (#586); the dependency-advisory fixes that make `pnpm audit` clean at moderate and above (#587); and the Claude Code plugin at 1.3.0 carrying `@nyuchi/mzizi-skills` 0.13.0, seven skills (#582). `publish-crates.yml`'s publish order now names `mzizi-resilience` and `mzizi-chaos-engine`; without that its member check fails and nothing is published. Nothing breaks.

### Added — `mzizi-chaos-engine`, the N8 seeded chaos engine (2026-10-31, [#472](https://github.com/mzizi-dev/mzizi-registry/issues/472))

- **New crate `mzizi-rs/crates/mzizi-chaos-engine`**: a seeded, deterministic fault schedule (nothing, latency, a 5xx, a timeout, unreachable) for chaos tests. Sans-IO, no dependencies: it decides, the host injects. Same plan and seed give the same faults in every build (SplitMix64, a draw is the top 53 bits over 2^53); `Engine::new` refuses production and any environment that is not plainly a test one, with no override; rates, the latency range and the status list are validated at construction.
- **Shared vectors** `__tests__/fixtures/chaos/seeded.json`, produced by an independent Python implementation of the same rule, which the Rust build matches to the last fault. TypeScript and Python builds are held to the same file.
- **A contract** `contracts/lib/chaos-engine.contract.json` (N8; eight invariants, each naming its test, checked by the crate's `tests/contract.rs`). The `mzizi-resilience` contract suite now checks only its own crate's contracts.
- Both new crates compile for `wasm32-unknown-unknown`.
- **Not in this change**: the TypeScript and Python builds, the registry entry, and `mzizi chaos run` in the CLI ([mzizi-dev/agent-tools#285](https://github.com/mzizi-dev/agent-tools/issues/285)). `mzizi-assurance`'s `mzizi-chaos` (blast-radius diagnostics) is a different thing and is untouched.

### Fixed — dependency advisories: `pnpm audit` is clean at moderate and above (2026-10-31)

- **Overrides raised** (all transitive, through `shadcn`, `@modelcontextprotocol/sdk` and `eslint`): `systeminformation` `>=5.33.16` (a high Windows command injection and a prototype pollution, GHSA-3f7j-7jwc-fxfj and GHSA-7648-jmwf-vw7j), `@hono/node-server` `>=2.1.3` (GHSA-rmxm-3fg6-px4f), `qs` `>=6.16.1` (GHSA-6pq8-jhm2-2vcw), `minimatch` `>=11.0.1` (GHSA-g3hv-75wg-m249) and `katex` `>=0.18.2`. The `Security Audit` job had been red on every PR since these were published, and it fails the build, so a green dependency PR could not be told from a broken one.
- **Left**: one low advisory in `deepmerge` that has no patched version. The audit gate is at moderate.
- Checked: the full vitest run (1413 and 551 tests), eslint (with minimatch 11), both typechecks and prettier pass.

### Added — `mzizi-resilience`, the N5 Rust core, phase 1 (2026-10-31, [#472](https://github.com/mzizi-dev/mzizi-registry/issues/472))

- **New crate `mzizi-rs/crates/mzizi-resilience`**: circuit breaker, retry backoff, bulkhead, token-bucket rate limiter, fallback chain and deadline, each a sans-IO state machine (the host passes the time in milliseconds and a random draw in `[0, 1)`), so it runs unchanged on Workers (`wasm32`), in containers and on bare metal. No dependencies; `#![forbid(unsafe_code)]` through the workspace lints.
- **Fixes the defects #472 audited in the TypeScript primitives, each with a test**: half-open admits exactly one probe; the circuit opens on the failing call; a late outcome from before opening is ignored; the host decides what counts as a failure (`failure` or `release`); jitter never exceeds the cap; zero attempts and zero capacity are refused at construction; the rate limiter's sustained rate is exactly `limit` per window whatever the burst, and `retry_after` counts the part of a token already refilled; a bulkhead wait that gives up is not a rejection; a fallback chain's total failure carries counts, never error text.
- **Shared vectors** in `__tests__/fixtures/resilience/` (`breaker.json`, `rate-limit.json`, `backoff.json`), run by the crate's `tests/fixtures.rs` and meant to be run by the TypeScript and Python builds too.
- **A contract for each of the six** in the new `contracts/lib/` family (`schema/lib-contract.schema.json`): config, operations and 30 named invariants, each naming the test that holds it; `tests/contract.rs` fails on a contract that names a test or fixture that does not exist. Every new build starts from its contract (owner, 2026-10-31).
- **Not in this change**: the TypeScript rewrite, the Astro shells for the 14 N5 UI components, the Python build, the registry entries and contracts, and the `crate-for-node.json` mapping (`n5-resilience` still names `mzizi-data`). They follow in their own changes under #472.

### Changed — the Claude Code plugin carries `@nyuchi/mzizi-skills` 0.13.0 (2026-10-25)

- **`@nyuchi/mzizi-skills` is required at `>=0.13.0`** (from `>=0.8.5`), `pnpm skills:generate` regenerates `lib/skills.generated.ts` (what `/v1/skills` and the MCP serve from) from it, and `pnpm plugin:skills` regenerates `plugin/skills/`: 7 skills, 14 files. The copy had stayed at 0.8.5, so the plugin still taught verification as one five-rung `--tier-*` ladder. Now `mzizi-design` teaches assurance levels (`--assurance-*`) plus attestations (`--attestation-*`), matching the 4.17.0 roles (agent-tools #274). `mzizi-roots` names the Roots crates at 0.6.0 (`version = "0.6"`). The `dev` skills `digital-hygiene` and `progress-report` are added to the plugin, and `mzizi-language`, `mzizi-backend` and `discoverability` move to their 0.13.0 text.
- **The public Claude Code plugin is 1.3.0** (`plugin/.claude-plugin/plugin.json`, minor, because it adds two skills). Its description and the marketplace entry now name seven skills and skills 0.13.0.

## [4.17.0] - 2026-10-25

Releases `staging` to `main` as the next minor above v4.16.x ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` (and `lib/changelog.generated.ts`, generated from it) move to 4.17.0, and the Mzizi Roots crates move to **0.6.0** (`[workspace.package] version` and the path-dependency versions; `mzizi-mongodb` now requires `mzizi-data` and `mzizi-harness` `>=0.6.0`), because the generated Rust token pack in `mzizi-tokens` carries the new roles. It carries the Bundu trust model ([#577](https://github.com/mzizi-dev/mzizi-registry/issues/577), from nyuchi-api `gateway/lib/assurance.py`): the `--assurance-*` levels and `--attestation-*` roles in N1, with `--tier-*` kept as aliases (#578), and the trust components on that model: `mzizi-trust-tier-data`, `app/tier-status` 1.1.0, `ui/mzizi-verified-badge` 1.1.0 and `ui/mzizi-trust-meter` 2.2.0 (#579).

**Breaking (defaults change):** `app/tier-status` with `tier="community"` now renders level Unverified plus a "Community Vouched" attestation chip instead of a Community rung, because community is an attestation held beside the level, not a rung below otp; the ladder's classes move from `--tier-*` to `--assurance-*` (#579). Every `--tier-*` token still paints what it did, and `ui/mzizi-verified-badge` renders `tier` exactly as before. Released as a minor by owner policy (majors are owner-only, by manual dispatch); the release record carries `breaking: true`.

### Added — the trust model in the components: assurance levels, attestation chips, `legacyTierToAssurance` (2026-10-25, #579)

The components side of [#577](https://github.com/mzizi-dev/mzizi-registry/issues/577), on the roles from #578. Community is shown as an attestation beside the level, never as a rung below otp.

- **`mzizi-trust-tier-data`** gains the model from nyuchi-api `assurance.py`: `ASSURANCE_ORDER` / `ASSURANCE_DATA` (none "Unverified", otp "Contact Verified", documented "Documents Checked", government "Government Verified", licensed "Licensed Professional") and `ATTESTATION_ORDER` / `ATTESTATION_DATA` ("Community Vouched", "Registered Business", "Domain Verified"), each with its mineral, a `site-icons` glyph (phone, file, shield-check, award; users, building, globe), its token names and complete literal classes; and `assuranceAt`, `nextAssurance`, `normalizeAttestations` (revoked and unknown dropped, as `normalize_attestations` does), `legacyTierToAssurance` (community becomes level none plus a community attestation, as `assurance_from_document` reads it) and `legacyTier` (the `legacy_tier()` projection). `TIER_ORDER`, `TIER_DATA` and every other export are unchanged.
- **`mzizi-trust-tiers`** adds `ASSURANCE_CONFIG` and `ATTESTATION_CONFIG` (Lucide icons, `fg`/`bg` in `TIER_CONFIG`'s shape) and re-exports the helpers. `TIER_CONFIG` is unchanged.
- **`app/tier-status` 1.1.0** (Astro and React): new `assurance`, `attestationTypes`, `levelLabels` and `attestationLabels` props, and `copy.attested`. The ladder is the five assurance levels (`li[data-level]`), with the attestations as a named list of chips in their `--attestation-*` pairs under the current level. `tier` is still accepted and read into the model, so **`tier="community"` now shows level Unverified plus a "Community Vouched" chip instead of a Community rung**, and the ladder's classes move from `--tier-*` to `--assurance-*`. 4 new states (community, tuckshop, firm, documented): 8 states, 15 clauses, 34 checks.
- **`ui/mzizi-verified-badge` 1.1.0** (Astro and React): new `assurance`, `attestations` and `groupLabel` props. The level is one badge in its `--assurance-*` pair and each attestation its own badge; more than one sit in a named `role="group"` (`data-slot="mzizi-verified-badge-group"`). `tier` renders exactly as before. 5 new states.
- **`ui/mzizi-trust-meter` 2.2.0**: `assurance` colours the Verification signal with its `--assurance-*` role, ahead of `tier`.

### Added — assurance levels and attestations as N1 roles; `--tier-*` become aliases (2026-10-25, #578)

The Bundu trust model from `nyuchi/nyuchi-api` `gateway/lib/assurance.py` ([#577](https://github.com/mzizi-dev/mzizi-registry/issues/577)): assurance levels are ordered (0 none, 1 otp, 2 documented, 3 government, 4 licensed), and attestations are unordered and held beside the level (community, business, domain). Community is an attestation, not a rung below otp.

- **New roles** in `lib/tokens/roles.source.ts`, emitted by `pnpm tokens:sync` to the stylesheet and every platform pack, each with the four parts a status tone has (`--<name>`, `-container`, `-on-container`, `-text`), all passing the APCA gate in both themes: `--assurance-none` (the neutral grey), `--assurance-otp` (cobalt), `--assurance-documented` (**sodalite**, new), `--assurance-government` (gold), `--assurance-licensed` (tanzanite), `--attestation-community` (terracotta), `--attestation-business` (**malachite**, new) and `--attestation-domain` (**copper**, new). Sodalite's dark base measures Lc 26.9 on the dark page, so `--assurance-documented` carries a walked value there (`#4B66FE`), as the `-aa` tier is made.
- **`--tier-*` stay, as aliases**: `tier-unverified` → `assurance-none`, `tier-community` → `attestation-community`, `tier-otp` → `assurance-otp`, `tier-government` → `assurance-government`, `tier-licensed` → `assurance-licensed`. Every tier paints exactly what it painted before.
- **`assuranceTokens` and `attestationTokens`** in `lib/tokens` and the N1 TypeScript tokens, beside `verificationTokens` (kept, now marked legacy); `generateStatusCSS()` emits the new roles and the tier aliases.
- **Doctrine:** `semantic-tokens.mdx` gains "Verification: assurance levels and attestations", with why community is not a rung and why each mineral.

## [4.16.0] - 2026-10-24

Releases `staging` to `main` as the next minor above v4.15.x ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` (and `lib/changelog.generated.ts`, generated from it) move to 4.16.0, and the Mzizi Roots crates move to **0.5.0** (`[workspace.package] version` and the path-dependency versions; `mzizi-mongodb` now requires `mzizi-data` and `mzizi-harness` `>=0.5.0`), so `publish-crates.yml` publishes the `mzizi-mongodb` security fixes to crates.io instead of leaving 0.4.0 as the only version there. It carries the Kweli business-dashboard gaps ([packages-npm#79](https://github.com/mzizi-dev/packages-npm/issues/79)): the `ui/mzizi-verified-badge` contract with an Astro build and the framework-free `mzizi-trust-tier-data` lib (#568), `app/form-field` 1.2 (#570), `app/data-table` 1.2 (#571), `app/confirm-action` (#572) and `app/tier-status` (#573); the provider-neutral `money` lib with `app/money` and `app/plan-summary` (#574, phase 1 of #569); and the `mzizi-mongodb` security fixes (#567).

**Breaking:** `mzizi-mongodb` (server contract 2.0.0, crate 0.5.0) refuses cross-collection `$lookup` / `$graphLookup` / `$unionWith` in `aggregate` (use `aggregate_joining`), and `Uri::password` / `scram::salted_password` return `Zeroizing` wrappers (#567). The React `mzizi-verified-badge` no longer dims suspended or ancestral badges; the glyph and accessible name carry the status (#568). Released as a minor by owner policy (majors are owner-only, by manual dispatch); the release record carries `breaking: true`.

### Added — provider-neutral money: the `money` module, `app/money` and `app/plan-summary` (2026-10-24, #574)

Phase 1 of the payment framework ([#569](https://github.com/mzizi-dev/mzizi-registry/issues/569), tracked in nyuchi/nyuchi-api#375); Kweli's first paid plan is the first consumer. Owner rule: "mzizi is not an internal architecture it's also public so mzizi should never limit to our providers."

- **`money`** (new `registry:lib`, installs to `lib/money.ts`, framework-free): `Money` (`{ amountMinor, currency }`), `isCurrencyCode`, `currencyDigits`, `moneyValue` (the exact decimal built from the integer, never through a float; `bigint` amounts too) and `formatMoney(money, locale, display)`. **No default currency and no default locale.** A code that is not three capital letters, or a non-integer amount, throws `RangeError`.
- **New contract `app/money` 1.0.0** (N2) with Astro (default) and React builds: `<data data-slot="money" value="<exact decimal>" data-currency="<code>">` with the amount formatted for `locale`. 5 states (USD, JPY, KWD, a negative ZAR refund, ZWG), 6 checks.
- **New contract `app/plan-summary` 1.0.0** (N6) with Astro (default) and React builds: the plan's name, its price as Money per interval ("per month"), a status pill in words (Active, Payment due, Cancelled, Expired, No plan), the renewal or end date in a `<time>` in the locale, its features and a primary and an outline action. It names no provider and no payment method and computes nothing about billing; pair a cancel action with ConfirmAction. 5 states (USD, ZAR, none, ZWG yearly, French for Senegal in XOF), 9 clauses, 19 checks. Every word can be replaced (`copy`).
- **Doctrine:** `genetic-code-conventions/provider-neutral-money`, the rule in five points.
- **Guard:** `__tests__/components/provider-neutral-billing.test.ts` fails if these files name a payment provider, a platform token (MXT, MIT, NST, NHC) or a brand, or default a currency or a locale.
- The Dashboard Standard now has 35 app contracts. The older payment components keep their USD and MXT defaults for now: removing them is phase 2.

### Added — `app/tier-status`: the verification ladder, what is held, and what the next rung needs (2026-10-24, #573)

Gap 6 of the Kweli business-dashboard inventory ([packages-npm#79](https://github.com/mzizi-dev/packages-npm/issues/79)).

- **New contract `app/tier-status` 1.0.0** with Astro (`app-tier-status.astro`, the default build) and React builds held to it: 4 states, 8 clauses, 21 checks, 2 density rows. The Dashboard Standard now has 33 app contracts.
- The current rung beside the heading (its glyph on its `--tier-*` container pair, "Current level: <name>" in the tier's text colour), then the ladder as an `<ol>` of the five rungs (Unverified, Community Verified, Contact Verified, Government Verified, Licensed Professional) with each state in words ("Done", "Current" with `aria-current="step"`, "Next"), never colour alone.
- "What you hold" lists `attestations` as facts; "Next: <name>" lists `requirements` with an optional evidence link; the top rung says "This is the highest level."
- It takes data and computes no access decision or score: the server decides (api-gateway `assurance.py`). The ladder comes from `mzizi-trust-tier-data` (#568). Every word can be replaced (`tierLabels`, `copy`, `title`).

### Added — `app/confirm-action`: a destructive action that asks first, with no script (2026-10-24, #572)

Gap 4 of the Kweli business-dashboard inventory ([packages-npm#79](https://github.com/mzizi-dev/packages-npm/issues/79)). The app family had no confirmation; `alert-dialog` is a legacy Radix component.

- **New contract `app/confirm-action` 1.0.0** with Astro (`app-confirm-action.astro`, the default build) and React builds held to it: 4 states, 9 clauses, 19 checks, 5 density rows. The Dashboard Standard now has 32 app contracts.
- A trigger (`popovertarget`, `aria-haspopup="dialog"`) opens a `role="dialog"` popover panel labelled by its heading and described by the description and the warning. Escape, a click outside and Cancel (`popovertargetaction="hide"`) close it. No script.
- The panel is a `<form>` (POST unless `method: "get"`) to `action` with hidden `fields` and a required confirm step: a checkbox posting `confirm=yes`, or, with `confirmText`, a box whose `pattern` is exactly that text. The server must check `confirm` too.
- The danger is written: "Warning: This cannot be undone." with a warning glyph, and the submit button names the action. Every word can be replaced for another language (`warningLabel`, `acknowledge`, `confirmPrompt`, `cancelLabel`).
- **`ui-utils`** gains `exactPattern(text)`; **`site-icons`** gains `warning`.

### Added — `app/data-table` 1.2: person cells and per-row actions that work without script (2026-10-24, #571)

Gap 3 of the Kweli business-dashboard inventory ([packages-npm#79](https://github.com/mzizi-dev/packages-npm/issues/79)): a team list could show members but not act on one.

- **`person` cells**: `{ text, sub, person: true, avatar? }` draws an avatar (the image with `alt=""`, or the person's initials, `aria-hidden`) beside the name (a link with `href`) and the secondary line (an email or a role).
- **`actions`**, keyed by each row's `rowKey` text. An action is a link (`href`) or a small `<form>` (POST unless `method: "get"`, posting its hidden `fields`). One action is an outline button in the row whose accessible name ends with the row's name; several are a `<details>` menu named "Actions for <row>". `destructive` actions are drawn in the destructive colour and listed last. A visually hidden "Actions" column header is added only when some row has actions.
- **`ui-utils`** gains `initialsOf(name)`; **`site-icons`** gains `more`.
- Contract 1.1.0 → 1.2.0 (minor: a new prop and new cell fields, nothing removed): a `team` state, 2 new clauses, 15 new checks and 3 density rows (32px fine, 44px coarse). Both builds keep it with no script.

### Added — `app/form-field` 1.2: checkbox, switch and radio-group controls (2026-10-24, #570)

Gap 13 of the Kweli business-dashboard inventory ([packages-npm#79](https://github.com/mzizi-dev/packages-npm/issues/79)): settings had no way to build an on/off preference.

- **`as="checkbox"`** and **`as="switch"`**: a native `<input type="checkbox">` inside its `<label>`, so the whole row is the hit area (36px, 48px on touch). A switch adds `role="switch"` and is a pill track whose thumb moves to the end when on, so the state is never colour alone. New `checked` prop; `value` is what is posted when checked (default `"on"`).
- **`as="radio-group"`**: a `<fieldset>` whose `<legend>` is the label, one native radio per `options` entry; the option whose value is `value` is checked.
- Same wiring as the other controls: id, name, `required`, `aria-describedby` (hint, then error) and `aria-invalid`; `readonly` disables a choice control (it has no read-only state), as it does a select. Checked controls take the shell's accent (`--app-accent`, else `--primary`).
- **`ui-variants`** gains `appChoiceRowClasses`, `appCheckClasses` and `appSwitchClasses`, shared by the Astro and React builds.
- Contract 1.1.0 → 1.2.0 (minor: new values for `as`, a new prop, nothing removed): 4 new states, 5 new clauses, 11 new checks, 3 new density rows. Both builds keep it with no script.

### Added — `ui/mzizi-verified-badge` contract with an Astro build, and the tier ladder as framework-free data (2026-10-24, #568)

Gaps 5 and 7 of the Kweli business-dashboard inventory ([packages-npm#79](https://github.com/mzizi-dev/packages-npm/issues/79)).

- **`contracts/ui/mzizi-verified-badge.contract.json` 1.0.0**: 12 states (each tier, score, label, ariaLabel, no title, suspended, ancestral, unverified, loading), 9 clauses, 15 checks. The Astro build is new (`mzizi-verified-badge.astro`, the default build) and the React build keeps the whole contract (`identity: "contract"`).
- **`mzizi-trust-tier-data`** (new, `registry:lib`, installs to `lib/mzizi-trust-tier-data.ts`): `TIER_ORDER`, `TIER_DATA` (label, level, mineral, trust increments, the site-icons glyph, the `--tier-*` token names and complete literal classes per tier), `STATUS_OVERLAY`, `tierAt`, `nextTier` and `computeTrustScore`. No framework, no icon library and no `@/` import, so an Astro component imports it flat and `@bundu/ui` can ship it as a plain module.
- **`mzizi-trust-tiers`** is now built from that module and adds only the Lucide icons and the `fg`/`bg` CSS values. `TIER_CONFIG`, `STATUS_OVERLAY`, `computeTrustScore` and the types keep their names and values, and `mzizi-verified-badge` still re-exports them.
- **`site-icons`** gains `phone`, `award`, `ban` and `flower`.

**Changed (visible):** the React badge is a server component with no `"use client"`, no `class-variance-authority` and no inline `style`. Each tier draws its fill and glyph from its own APCA-gated pair (`bg-tier-<tier>-container`, `text-tier-<tier>-on-container`) instead of the tier at 15% behind the tier colour, the glyphs are the design system's (`site-icon`) instead of Lucide, and a suspended or ancestral badge is no longer dimmed with opacity: the ban and flower glyphs and the name carry the status. The loading placeholder is `aria-hidden`. Names, titles, `data-*` attributes and props are unchanged; `size` gains nothing and loses nothing (`sm`, `md`, `lg`, `xl`).

### Security — `mzizi-mongodb`: server error text dropped, cross-collection reads refused, a 64 KiB reply cap before login, secrets zeroised, a neutral driver name (2026-10-24, #567)

The six items left open by the security review on #502. Each fix has a regression test that fails without it (checked by reverting each fix with the tests in place). Server contract `mzizi-mongodb` 1.0.0 → 2.0.0.

- **Server error messages.** `Error::Server` keeps the server's `code` and a fixed text for it, written by the client (`conn::server_message`). MongoDB's own `errmsg`, which can echo part of the query or describe the cluster, is no longer kept in the error, its `Display` or its `Debug`. Test: `a_server_error_keeps_its_code_and_never_the_servers_text`.
- **Cross-collection reads (Breaking).** `aggregate` now refuses any `$lookup`, `$graphLookup` or `$unionWith`, at any depth (sub-pipelines and `$facet` included), that reads a collection other than its own, and any `from` naming another database. The new `aggregate_joining(db, coll, pipeline, joins)` (on `Connection` and `workers::Mongo`) allows the collections in `joins`. A pipeline that joined another collection through `aggregate` must move to `aggregate_joining` and name it. The refusal is reported to the harness with reason `cross_collection`. `$out` and `$merge` are now refused at any depth too. Tests: `a_stage_that_reads_another_collection_is_refused_unless_the_caller_allows_it`, `a_nested_write_stage_is_refused`.
- **Reply size before login.** Until `authenticate` succeeds, a reply over `wire::MAX_PRE_AUTH_MESSAGE` (64 KiB) is refused from its header, before the body is read or allocated; after it, the limit stays 48 MB. New `wire::message_length_within`. Tests: `a_large_reply_before_the_login_is_refused_without_being_read`, `after_the_login_a_large_reply_is_read`.
- **Secrets in memory (Breaking).** The password in `Uri`, the salted password, the SCRAM client and server keys, and both the password and the key held in each `SaltCache` entry are wiped when dropped, with the `zeroize` crate (new dependency, 1.8). `Uri::password` is now `Zeroizing<String>` and `scram::salted_password` returns `Zeroizing<[u8; 32]>`; both dereference to the old types. `Uri`'s `Debug` still redacts the password. Tests: `the_password_is_wiped_from_memory_when_dropped`, `the_salted_password_is_wiped_from_memory_when_dropped`, `the_salt_cache_wipes_the_password_and_the_key_it_holds` (each compiles only when the value wipes itself on drop).
- **Driver name.** The `hello` handshake names the driver `mzizi-mongodb` at the crate's version, not `mukoko-weather-edge` 0.1. `with_app_name` (on `Connection` and `workers::Mongo`) adds `client.application.name`, cut to 128 bytes. Test: `hello_names_this_driver_and_the_app_and_nothing_else`.
- **Test messages (CodeQL alert 43).** The harness test and the login-equality test no longer format the checked values (an e-mail address, connection strings with passwords) into their assertion messages; they name the case by index.

## [4.15.0] - 2026-10-24

Releases `staging` to `main` as the next minor above v4.14.x ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` (and `lib/changelog.generated.ts`, generated from it) move to 4.15.0. It carries the owner's tier-colour decision on #543: verification tiers as `--tier-*` roles defined once in N1 and read by every tier component, light-mode `--color-<mineral>-light` tokens, and a `tier` prop on `mzizi-trust-meter` (contract 2.1.0) (#563); shamwari as the third pillar on `/v1/brand`, and 78 stale `#D4A574` terracotta fallbacks removed (#564); and three new Mzizi Roots crates, `mzizi-harness`, `mzizi-data` and `mzizi-mongodb`, with the data layer and the client write path in `mzizi-data` (#502, #509, #512). The new crates publish with the others at the workspace version (`publish-crates.yml`) and are wired into no app.

**Breaking (defaults change):** the tier colours move. `--tier-community` was malachite and is now terracotta; `--tier-unverified` was the off-palette `#6B7280` and is now `--status-neutral` (`#55514B` light, `#A09C93` dark). The verified badge's community colour moves from the off-palette `#D4A574` / `#8B4513` to canonical terracotta. `verificationTokens` labels change to "Community Verified", "Contact Verified", "Government Verified" and "Licensed Professional". `mzizi-trust-gate`'s upgrade button is the primary pair instead of black on gold (all #563). This is released as a minor, not a major: under the org versioning policy a major is only made by hand by the owner, and the release record marks the change `breaking: true`.

### Added — the client write path in `mzizi-data`: outbox, request-id mutations, status polling, read-your-own-writes (2026-10-24, #512)

- **`MziziData`**: `get` reads through the cascade with this client's unconfirmed writes applied on top (`QueryResult` with data, source, version, `as_of` in UTC, and pending count). `set`, `update` (requires `base_version`) and `delete` (requires `base_version`) write to the outbox first and return a `MutationHandle` (`status`, `on_settled`, `request_id`).
- **Outbox.** `Outbox` is a trait the host implements (IndexedDB in the browser, SQLite natively). `MemoryOutbox` ships. Mutations flush in creation order and the flush stops at the first failure to reach the server. An entry leaves only on `applied` or a permanent refusal.
- **Lifecycle.** QueuedLocal, Accepted, Applied (with the server version), Failed (`conflict`, `invalid` or `forbidden`, with the optimistic change reverted), Unknown.
- **Status.** `track` polls one write on a backoff of 1 s, 2 s, 4 s, then every 8 s, and at 60 s marks it Unknown. Unknown is checked again on `resume` (start-up) and is never sent again. `sync` checks accepted writes in batches of up to 50.
- **Request ids.** UUIDv7, generated in the crate from an injected `RandomSource`. The `uuid` crate is not a dependency; the size measurement below is the reason.
- **Clock.** `Clock` gains `sleep`. `ManualClock` advances on a sleep.
- **Measured (gzip -9, wasm32 release, probe cdylib outside the repo that calls the public read and write path):** in-crate UUIDv7 with a generic payload, 30,145 bytes (83,142 raw); size-tuned, 23,268 bytes (53,904 raw). With `uuid` and `serde_json::Value` added, 41,575 bytes (120,166 raw); size-tuned, 31,705 bytes (76,755 raw). The generic-payload build is smaller and costs no API clarity, so it is the one chosen. No budget is claimed: owner decision 6.2 is open.
- **Tests:** 15 write-path tests (`tests/writes.rs`): each cascade step; the same request id sent twice applies once; offline writes flush in order on reconnect; a stale `base_version` reverts and reports a conflict; an Unknown write is re-checked on restart and never re-sent; read-your-own-writes; a malformed id is refused.
- **Consistency contract (draft).** Documented in `src/client.rs`. The 5-second apply figure is a TARGET TO BE CONFIRMED, not a measured fact. No speed claim is made.
- **Server contract** moves to 1.2.0 (`mzizi-rs/contracts/server/mzizi-data.contract.json`).

### Added — the data layer in `mzizi-data`: fetch cascade, sync reconciliation, tombstones, staleness, local-first writes with rollback, not wired into any app (2026-10-24, #509)

- **The data layer, in the crate the transport already lives in.** `mzizi-data` keeps its `io::Io` transport, `Error` and `Result`, and adds the data layer above them: `Cascade::fetch`, `reconcile`, `apply_optimistic`, `delete`, `Record`, `Layer`, `Clock`, `MemoryLayer`. It has no UI, no storage client and no dependencies beyond the transport's optional Worker features.
- **`Cascade::fetch`** reads local first. A fresh local record answers alone within its time-to-live. A stale or missing one keeps the read going to edge and cloud, and returns the newest fresh record found, written back to the faster tiers. A stale local value is returned with `stale = true` when nothing fresher exists. A cloud miss is `Ok(None)`.
- **Tombstones.** `delete` writes a versioned tombstone through every tier. Tombstones are kept; there is no garbage collection yet.
- **`reconcile`** brings every reachable tier to the winning record. A confirmed record beats a pending one; then the higher version; then the more authoritative tier. A tier is in sync only when the whole record matches.
- **Local-first writes.** `apply_optimistic` and `delete` write pending copies local, then edge, then cloud, then confirm them. A failure restores every attempted tier to its own previous record, exactly. A rejected write that cannot be restored stays pending, and reconcile does not choose it while a confirmed record exists.
- **Publishable, not wired into any app.** `mzizi-data`, `mzizi-harness` and `mzizi-mongodb` publish with the next registry release to main (owner, 2026-10-20). The WASM payload budget (owner decision 6.2) is still open and gates any app that uses this crate. Decisions 6.3 (production) and 6.4 (node N5) are recorded in `crate-for-node.json`.
- **Tested on the host target** by 50 integration tests and one doctest, in `tests/cascade.rs`. The server contract (`mzizi-rs/contracts/server/mzizi-data.contract.json`) names the tests that prove each guarantee.
- **Designed, not built:** storage adapters, a background timer (the host schedules `reconcile`), key enumeration for a full sync.
- **First-party crates at a minimum version** (org rule, 2026-10-21). `mzizi-mongodb` depends on `mzizi-data` and `mzizi-harness` as `version = ">=0.4.0"` beside the path, with no upper bound, and the crates' READMEs show `>=0.4.0` install lines.

### Fixed — `/v1/brand` names shamwari as the third pillar; stale terracotta `#D4A574` fallbacks removed (2026-10-24, #564)

Two of the no-decision fixes on #543.

- **Pillars.** The `bundu` ecosystem row said the three pillars were mukoko, nyuchi and "sister brands (specialist verticals)". That disagreed with the registry itself (shamwari has its own ecosystem row in its own pillar colour, sodalite) and with the `mzizi-design` skill's ecosystem section ("shamwari ai — the intelligence pillar"). It now names mukoko (tanzanite), nyuchi (gold) and shamwari (sodalite), with the sister brands as specialist verticals. This matches `nyuchi/workspace-tools`' brand registry, which follows Mzizi (nyuchi/workspace-tools#114 aligned shamwari's role to "intelligence"). `/v1/brand` serves the new text once `mzizi-api` moves its pin.
- **Terracotta fallbacks.** 78 `var(--color-terracotta, #D4A574)` fallbacks in 62 components (alert banner, place card, calendar, timeline, charts, the Rust siblings and others) become `var(--color-terracotta)`. `#D4A574` is not terracotta (canon is `#A0522D` / `#E1B07E`); a page with the tokens never saw it, and one without them now gets no stale colour either.
- **`mzizi-profile-block`.** Its tier map reads the `--tier-*` roles (#563), with `color-mix` backgrounds instead of five fixed `rgba()` values, as `mzizi-verified-badge` does.
- **`mzizi-create-listing`.** The terracotta gradient reads `--color-terracotta-light` (defined since #563) without the `#8B4513` fallback. **`mzizi-footer`** drops a `#D4A574` fallback on `--status-error`.
- **Not changed:** `color-picker` and `caption-editor` (colour data, exempt by `lint:colors`) and the contrast table in N1 `mzizi-a11y`, whose ratios would need re-measuring.

### Changed — Verification tiers are `--tier-*` roles defined once in N1, and every tier component reads them; light-mode `--color-<mineral>-light` tokens (2026-10-24, #563)

The owner's tier-colour decision on #543 (2026-10-24): **Q1** keep the minerals, **Q2** community is terracotta, **Q3** the `mzizi-design` skill's swap is fixed (government gold, licensed tanzanite; a separate `mzizi-dev/agent-tools` change, since the skill is authored there), **Q4** tier 0 is a neutral grey token that already exists, **Q5** tier 2 is "Contact Verified". Heritage tones stay neutral and editorial, as `seven-minerals.mdx` says.

**Breaking (defaults change):** `--tier-community` was malachite in `verificationTokens` and `generateStatusCSS` and is now terracotta; `--tier-unverified` was the off-palette `#6B7280` and is now `--status-neutral` (#55514B light, #A09C93 dark). The badge's community colour moves from the off-palette `#D4A574` / `#8B4513` to canonical terracotta. `verificationTokens` labels change to "Community Verified", "Contact Verified", "Government Verified" and "Licensed Professional". `mzizi-trust-gate`'s upgrade button is the primary pair instead of black on gold.

- **Tier roles** (`lib/tokens/roles.source.ts`, new `tier` group, `TIERS` and `TIER_FAMILIES`). Each tier carries the four roles a status tone does: `--tier-<id>`, `--tier-<id>-container`, `--tier-<id>-on-container`, `--tier-<id>-text`, for `unverified` (`status-neutral`), `community` (terracotta), `otp` (cobalt), `government` (gold) and `licensed` (tanzanite). `pnpm tokens:sync` emits them, with light and dark values, to `mzizi-tokens-globals.css` and the Swift, Kotlin, ArkTS, Python, React Native, Rust and TypeScript packs, and registers `bg-tier-*` / `text-tier-*` / `fill-tier-*` utilities. The contrast gate measures them: 0 violations; `--tier-community-text` is walked to `#844425` in light to clear Lc 75 on base and surface.
- **`--color-<mineral>-light`** (new, all seven minerals): each mineral's light-mode value in every theme, for a surface that stays light in a dark app. `mzizi-listing-card` and `mzizi-create-listing` already read these names, which were defined nowhere.
- **`mzizi-trust-tiers` / `mzizi-verified-badge`.** `TIER_CONFIG` reads `var(--tier-<id>, var(--color-<family>))` with no hex; backgrounds are `color-mix(in oklab, <tier> 15%, transparent)` instead of fixed `rgba()`. `fgLight` / `bgLight` stay for existing callers and carry the same themed values (they named four undefined `--color-*-light` vars). The suspended overlay drops `#6B6B66` and `rgba(107,107,102,…)` for `--status-neutral`.
- **`mzizi-trust-meter`** (contract `ui/mzizi-trust-meter` 2.1.0). New optional `tier` prop: the Verification signal takes that tier's role (`fill-tier-<id>`, `text-tier-<id>-text`). Without it the signal is `--status-warning`, as before.
- **`mzizi-trust-gate`.** The suggested steps use `--tier-otp`, `--tier-government` and `--tier-community`; the shield and progress bar `--tier-government`; no hex fallbacks. The upgrade button is `bg-primary text-primary-foreground` (black on light-mode gold was unreadable), and its focus outline is `outline-ring`.
- **`mzizi-permission-gate`.** Tier colours drop their hex fallbacks (`#6B6B66`, `#D4A574`, …); unverified falls back to `--status-neutral`. Labels: "Contact Verified", "Government Verified".
- **`permission-badge`.** `editor` reads `--tier-otp`, `owner` `--tier-government`, with text on each `-text` role, instead of raw hex fallbacks.
- **`individual-profile-page`.** The tier chip used community malachite with black text for every tier; it now uses each tier's container pair.
- **Doctrine.** `semantic-tokens.mdx` gains a "Verification tiers" section with the ladder.
- **Tests.** `kweli-place-embed.test.tsx` asserts the new `TIER_CONFIG` values.

### Added — `mzizi-harness`, `mzizi-data` and `mzizi-mongodb`: a MongoDB client for Cloudflare Workers (2026-10-24, #502)

- **Three new Mzizi Roots crates.** `mzizi-harness` is the shared harness (below). `mzizi-data` holds what every database client shares: the `io::Io` transport trait, the `Error` and `Result` types, and (feature `workers`, wasm32 only) `workers::SocketIo`, a Worker's outbound TLS socket. `mzizi-mongodb` is the first client on it. The official `mongodb` crate cannot be built for a Worker: its tokio `net` dependency pulls in `mio`, which refuses `wasm32-unknown-unknown`. `mzizi-mongodb` speaks the wire protocol itself: `OP_MSG`, SCRAM-SHA-256, a small BSON codec, and read-only `find`, `find_one` and `aggregate` (`$out` and `$merge` are refused). Its `workers` feature adds a pooled `workers::Mongo`.
- **Sans-IO.** The protocol core is generic over `io::Io` and never opens a socket, so the handshake, the authentication and the cursor handling are covered by native tests (39 unit tests in `mzizi-mongodb`).
- **Naming.** Plain `mzizi-<thing>` names, like `mzizi-activitypub`; the `mzizi-roots-*` names stay for the umbrellas that only re-export. Postgres and SQLite are not included; they would be `mzizi-postgres` and `mzizi-sqlite` on `mzizi-data`, and nothing is stubbed. There is deliberately no query API shared between a document store and a SQL database.
- **Server contracts and a server harness.** The registry's contract format describes rendered markup, which a server component does not have, so this adds a server-contract format (`mzizi-rs/contracts/schema/server-contract.schema.json`) and a contract for each crate (`mzizi-rs/contracts/server/`): the public surface, the enforced limits, the guarantees and refusals, each naming the test that proves it, and the harness events. Each crate's `tests/contract.rs` fails when the contract and the crate disagree. The harness is its own crate, `mzizi-harness`, the single Mzizi harness for the UI, the language and every server component: `Harness` has `event` (log), `motion` and `announce`, the three capabilities of `useMziziHarness`. A server component only logs. It is pluggable (`with_harness`), adaptable (implement the trait), removable (the default is `Noop`) and unable to carry a secret by type, since an event's names, keys and string values are `&'static str`. `mzizi-mongodb` plugs into it; no Roots UI crate does yet. The existing node crates and `mzizi-activitypub` have no server contract yet.
- **Not node crates.** They map to no helix node, so there is no entry in `crate-for-node.json` and no generated component copies.
- **Publishing.** `publish-crates.yml` lists `mzizi-harness`, `mzizi-data` then `mzizi-mongodb` in its publish order (it fails when the list and the workspace members disagree), so the next minor release publishes them with the other crates.
- Ported from the `weather-mongo` crate in `mukoko-dev/mukoko-weather` (MIT there); this copy is Apache-2.0 like the rest of the workspace.
- **Security review (2026-10-21).** `mzizi-mongodb` refuses `$where`, `$function` and `$accumulator` (server-side JavaScript) at any depth of a filter, projection or pipeline; the Worker client reuses a pooled connection only for the same user, password (compared in constant time), `authSource`, hosts and replica set, where it used to match on user and hosts alone; `find` never returns more than its limit and `aggregate` refuses more than `MAX_AGGREGATE_DOCS` even when a server sends them in one batch. Each has a test and a clause in `mzizi-mongodb.contract.json`.

## [4.14.0] - 2026-10-24

Releases `staging` to `main` as the next minor above v4.13.x ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` (and `lib/changelog.generated.ts`, generated from it) move to 4.14.0. It carries the Kweli phase-2 fixes tracked in #543: `showScore`, a canonical `--status-error` and the server-safe `mzizi-trust-tiers` lib for `mzizi-trust-meter` (#555); an `<img>` cover, optional avatar and opt-in banner role on `mzizi-cover-header`, and `linkComponent` on `discover-category-chip` (#556); the event card, review card and read-only `rating` (#557); `tierLabel` / `linkLabel` on `mzizi-place-card`, `codeLabel` and a light QR plate on `address-share-card` (new `--surface-qr` / `--on-surface-qr` roles), and a `loading` prop on `app-brand-mark` (#558); keyboard-operable `filter-bar` chips (#559); and the Kweli PWA and Apple icons (#560). No Mzizi Roots crate version changes.

**Breaking (defaults change):** three defaults change. `mzizi-trust-meter` writes no raw score unless `showScore` is set (#555). `mzizi-cover-header` no longer carries `role="banner"` unless `banner` is set (#556). `app-brand-mark`'s images load lazily unless `loading="eager"` is passed (#558). This is released as a minor, not a major: under the org versioning policy a major is only made by hand by the owner, and the release record marks the change `breaking: true`.

### Added — Kweli app icons: PWA 192 and 512, maskable 512 and the 180px Apple touch icon (2026-10-24, #560)

Item 10 of the Kweli phase-2 gaps, tracked in #543. Kweli had a vector favicon and marks but no raster app-icon set for a web app manifest or the iOS home screen.

- **Four new asset items**, PNGs in `components/registry/assets/`, rendered from `kweli-mark-light.svg` (the shield with a tick, malachite `#004d40`), unchanged, centred on an opaque white plate (the canon's `#FFFFFF`; an app icon must be opaque, and iOS fills transparency with black):
  - `kweli-icon-192` and `kweli-icon-512` (manifest `purpose: any`), installing into `public/icons/`; the mark's box spans 80% of the icon.
  - `kweli-icon-maskable-512` (manifest `purpose: maskable`), installing into `public/icons/`; the mark spans 66%, so the whole shield stays inside the launcher's 80% safe-zone circle.
  - `kweli-apple-touch-icon` (180px), installing into `public/apple-touch-icon.png`.
- **Wiring.** Each item's description carries the manifest `icons` entries and the `<link rel="apple-touch-icon">` line.
- **`scripts/render-kweli-icons.mjs`** (new) renders all four from the mark with sharp, so they are reproducible when the mark changes. It reads the mark's paths and colour from the SVG rather than restating them. It is run by hand, not in CI.
- **Known limit.** No brand shipped a raster icon set before, so there was no pattern to follow. The API inlines text sources only (`lib/registry-source.generated.json` skips binaries), so `npx shadcn add` of these four items gets the item without its bytes until `mzizi-api` serves binary `registry:file` content. A repo that vendors from this registry's files (`@bundu/ui`, a checkout) gets them as they are.

### Fixed — `filter-bar` chips are real buttons with `aria-pressed`, so the bar works from the keyboard (2026-10-24, #559)

Item 9 of the Kweli phase-2 gaps, tracked in #543.

- **`filter-bar`.** Each chip ("All" and every option) was a `Badge` `<span>` with an `onClick`: no keyboard could reach it, and no screen reader could tell it was a control or whether it was on. Each is now a `<button type="button">` with `aria-pressed`, rendered through `Badge asChild` so it keeps the badge's look, in the tab order and operated with Enter and Space like any button. "All" is pressed when nothing is selected. Selection, `multiple`, `showAll`, `showClear` and `onSelectionChange` behave as before.
- **Changed.** The root is `role="group"` instead of `role="toolbar"`: a toolbar promises arrow-key navigation between one tab stop, which the bar does not implement, while a group of ordinary buttons needs none. The new `label` prop names the group ("Filters" by default). Chips are 44px tall (`h-11`, `rounded-full`, the `discover-category-chip` height), and Clear is at least 44px tall with its icon `aria-hidden`.
- **Tests.** New `__tests__/components/filter-bar.test.tsx`. The bar has no Astro build, so no contract file.

### Changed — `mzizi-place-card` takes `tierLabel` and `linkLabel`; `address-share-card` takes `codeLabel` and draws its QR on a light plate (new `surface-qr` / `on-surface-qr` tokens); `app-brand-mark` loads lazily (2026-10-24, #558)

Items 7, 8 and 11 of the Kweli phase-2 gaps, tracked in #543.

- **`mzizi-place-card`.** New `tierLabel`: the tier's wording in the app's own words ("Identity verified" where the built-in name is "Contact Verified"). It is passed to the inner `mzizi-verified-badge` as its `label` (#550), so it is the badge's title and accessible name, and it is the text `showTierLabel` prints. New `linkLabel`: the accessible name of the card's link (with `href`) or button (with `onClick` alone). Without it the link is named by its content as before, and an article card keeps `name`.
- **`address-share-card`, contract `ui/address-share-card` 1.1.0.** New `codeLabel`, passed to the `address-code` chip as its `label` ("Address" by default). In a dark theme the QR was light modules on a dark card, an inverted code some scanners cannot read (the gap the contract recorded). It now sits on a `surface-qr` plate in `on-surface-qr` ink, with padding for the quiet zone, in both builds. The contract gains the prop, a `labelled` state and three checks, lists the two tokens, and drops the gap.
- **`--surface-qr` and `--on-surface-qr` (new canonical roles).** The plate behind a QR code and its modules, fixed in every theme: the canon's own white (`#FFFFFF`) and ink (`#0E0D0C`), the pair `onWhiteOrInk` already uses for foregrounds. `on-surface-qr` is gated at Lc 75 against `surface-qr`. Generated into `mzizi-tokens-globals.css` (`--color-surface-qr`, `--color-on-surface-qr` in `@theme`) and every platform target.
- **`app-brand-mark`: Breaking (a default changes), contract `app/brand-mark` 1.3.0.** Both images now carry `loading="lazy"` by default, beside the `decoding="async"` they had; Lighthouse flagged an eager footer mark. A mark in the viewport (a header) still loads at once, and the theme's hidden image is never fetched. The new `loading` prop takes `"eager"` for a mark that is the page's LCP image. No component in the registry renders the mark above the fold by default, so none needed `"eager"`. Both builds change, and the contract gains the prop, an `eager` state and two checks.
- **Tests.** New `__tests__/components/kweli-phase2-place-share-mark.test.tsx`; both contract runners run the updated contracts against both builds.

### Changed — `mzizi-event-card` gains price, description and share slots and all seven minerals; `mzizi-review-card` gains a headline, keeps line breaks, names its stars and shows the tier badge; a read-only `rating` is one named image (2026-10-24, #557)

Items 4, 5 and 6 of the Kweli phase-2 gaps, tracked in #543.

- **`mzizi-event-card`.** New optional `description` (two lines, `data-slot="event-card-description"`), `price` and `free` (`free` shows "Free", or `freeLabel`, in place of a price) and `share` (a button or share menu at the end of the footer) slots. The footer is drawn only when there is a price, `free` or `share`. `mineral` now takes all seven minerals: cobalt, tanzanite, malachite, gold, terracotta, sodalite and copper (sodalite and copper are new), each a literal `border-l-[var(--color-<mineral>)]` class. The clock and pin icons are `aria-hidden`. The new exported types are `EventCardProps` and `EventMineral`. The registry entry still marks the card deprecated in favour of `mzizi-ticket-card`; it stays maintained while Kweli uses it.
- **`mzizi-review-card`.** New optional `headline` above the body (`data-slot="mzizi-review-card-headline"`). The body (`data-slot="mzizi-review-card-body"`) is `whitespace-pre-line`, so a reviewer's line breaks are kept. The five `★` glyphs, which had no accessible text, are now the read-only `rating` (one `role="img"` named "4 out of 5 stars"; it was already a registry dependency). The reviewer's tier marks were emoji (🟤🔵🟡🟣); they are now `mzizi-verified-badge` at size `sm`, named with the tier and coloured by the existing tier ladder, which this change does not touch.
- **`rating`: Changed.** Read-only, it was a `role="radiogroup"` named "Rating" holding five disabled, unnamed buttons. It is now one `role="img"` named "<value> out of <max> stars" (to one decimal for a fractional value), with the stars and the optional value text `aria-hidden` and no buttons. The new `label` prop overrides the name in either mode. Interactive, a `radiogroup` holding plain buttons was not valid ARIA either, so the root is now `role="group"` (still named "Rating") and each star is a named toggle button ("3 stars", `aria-pressed`). Clicks and hover are unchanged.
- **Tests.** New `__tests__/components/kweli-phase2-cards.test.tsx`. None of the three has an Astro build, so none has a contract file; the rules are in the tests and in `registry.json`.

### Changed — `mzizi-cover-header` draws its cover as an `<img>`, draws the avatar only when given and makes `role="banner"` opt-in; `discover-category-chip` takes a `linkComponent` (2026-10-24, #556)

Items 2 and 3 of the Kweli phase-2 gaps, tracked in #543. Kweli carries marked forks of both until this lands.

- **`mzizi-cover-header`: Breaking (a default changes).** The root no longer has `role="banner"` by default. `banner` is the page's one site-wide header landmark, and the cover header usually sits inside `<main>` on a profile or place page, where a second banner duplicates the page's own and misleads landmark navigation. The new `banner` prop sets it, for a header that really is the page's top-level header outside `<main>`.
- **Cover image.** The cover was an unquoted CSS `url(${coverImage})` on a `div`, so a URL with a space, a quote or a `)` broke the declaration, and the browser could not treat it as the LCP image. It is now a real `<img>` with `object-cover` in a `data-slot="mzizi-cover-header-cover"` box: `loading="lazy"` and `decoding="async"` by default, and with the new `priority` prop `loading="eager"` and `fetchpriority="high"` (the same pair as `mzizi-place-card`, #549). The new `coverAlt` prop is its alt text, empty by default because a cover is usually decoration under a named heading.
- **Avatar.** The empty avatar box is gone: the avatar (`data-slot="mzizi-cover-header-avatar"`) is drawn only when `avatar` is given. Without one, `action` sits on its own row, right-aligned.
- **Mzizi Roots (`mzizi-brand`).** The Rust sibling `mzizi-cover-header.rs` follows: new `banner`, `priority` and `cover_alt` props, the cover is an `<img>`, the avatar is optional, and `cover_style` (the quoted `background-image` it used to work around the `.tsx`) is removed. Its `CONTRACT` now reads `when banner role is "banner"`, the contract suite renders a `banner` state, `background-image` leaves the component's allowed inline styles, and the divergence test that waited for the `.tsx` to quote its URL is replaced by one that checks both builds draw the cover the same way.
- **`discover-category-chip`.** New `linkComponent` prop, mirroring `mzizi-place-card`'s: the app's router link (Next `Link`, a React Router `Link`) renders the chip's link and receives `href`, `className`, `aria-current` and `children`. The new exported type `CategoryChipLinkProps` has the same shape as `MziziPlaceCardLinkProps`. Unset, the chip renders the plain `<a>` as before. The Astro build has no router to hand off to and keeps the plain `<a>`, so the prop is not a contract prop (the Astro build must declare every contract prop); contract `discover/category-chip` 1.0.1 records it in `gaps`.
- **Tests.** New `__tests__/components/mzizi-cover-header.test.tsx` and `__tests__/components/discover-category-chip.test.tsx`; `cargo test -p mzizi-brand` covers the Rust build.

### Changed — `mzizi-trust-meter` hides raw scores unless `showScore`; `--status-error` is a canonical token; the tier ladder is a server-safe module (2026-10-24, #555)

Item 1 of the Kweli phase-2 gaps, tracked in #543.

- **`mzizi-trust-meter`: Breaking (a default changes).** The meter used to write the composite score to three decimals over "/ 1.000" and each breakdown signal's value. Now, as on `mzizi-verified-badge` since #550, no raw number is written by default: the header names the level (Strong from 0.4, Growing from 0.2, Low from 0.05, None below) in the level colour, and the bars still show proportion. The root keeps `aria-valuenow` (`role="meter"` requires it) and adds `aria-valuetext` with the level. The new `showScore` prop brings back the numbers, for a trust audit view. Both builds (Astro and React) change together.
- **`contracts/ui/mzizi-trust-meter.contract.json` 2.0.0.** It gains the `showScore` prop and a `score` state; the checks now say the default writes no score and names the level, and that `showScore` writes the composite and the three signal values (17 checks, from 13). The Astro build's `since` is corrected from `0.7.0` to `0.6.0`: `@bundu/ui` is at 0.5.0, so 0.6.0 is the first release that ships the meter.
- **`--status-error` (new canonical role).** The meter and dozens of components use `text-status-error` / `var(--status-error, …)`, but only the site's own stylesheet defined it, so a consumer of the distributed tokens fell through to each component's hex fallback. It is now a role in `lib/tokens/roles.source.ts`, an alias of `destructive` (red, never the terracotta `status-danger`), and is generated into `mzizi-tokens-globals.css` (`--status-error` in both themes and `--color-status-error` in `@theme`) and every platform target: TypeScript, React Native, Rust (and the `mzizi-tokens` crate copy), Swift, Kotlin, ArkTS and Python.
- **`mzizi-trust-tiers` (new, `registry:lib`, installs to `lib/mzizi-trust-tiers.ts`).** `TIER_CONFIG`, `STATUS_OVERLAY`, `computeTrustScore` and the `VerificationTier` / `PlatformStatus` types move out of the client badge module into a server-safe one, with no `"use client"`, hooks or browser globals, so a Server Component or an Astro page can read the tier ladder. `mzizi-verified-badge` imports them from there, re-exports them (existing imports keep working) and lists `mzizi-trust-tiers` in `registryDependencies`. The ladder's values are moved verbatim; the tier colours are not changed.
- **Tests.** `__tests__/components/mzizi-trust-meter.test.tsx` covers the default (no number, the level as text and `aria-valuetext`), `showScore`, that `mzizi-trust-tiers` stays server-safe, and that the badge re-exports the same objects.

## [4.13.0] - 2026-10-24

Releases `staging` to `main` as the next minor above v4.12.x ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` (and `lib/changelog.generated.ts`, generated from it) move to 4.13.0. It carries the fixes for the gaps in the Kweli review tracked in #543: an Astro build of `mzizi-trust-meter` with one contract for both builds (#552), `linkComponent` and lazy cover images on `mzizi-place-card` (#549), `label` / `ariaLabel` / `showScore` on `mzizi-verified-badge` and the `mzizi-permission-gate` contrast fix (#550), and `"use client"` dropped from `lib/icons` (#551); plus minimum-version dependencies (#534). No Mzizi Roots crate version changes.

**Breaking (a default changes):** `mzizi-verified-badge` no longer shows the trust score in its title or accessible name. A consumer that wants the old "· Trust 0.x" wording passes `showScore` (#550). This is released as a minor, not a major: under the org versioning policy a major is only made by hand by the owner, and the release record marks the change `breaking: true`.

### Added — an Astro build of `mzizi-trust-meter`, and one contract, `ui/mzizi-trust-meter`, that both builds keep (2026-10-24, #552)

Gap 6 of the Kweli review (found during the 4.12.0 `@bundu/ui` sync), tracked in #543. The trust meter had only a React build, so `@bundu/ui` could not sync it.

- **`mzizi-trust-meter.astro`** (N3, new). The same component as the React build, at parity, with every prop: `trustScore`, `verificationScore`, `statusScore`, `ubuntuScore`, `ubuntuPoints`, `tierLabel`, `statusLabel`, `compact`, `loading`, and the `signals` and `title` props from #546. The root is `role="meter"` with `aria-valuenow`, `aria-valuemin` and `aria-valuemax`, named by the title. It is server-rendered with no script.
- **`contracts/ui/mzizi-trust-meter.contract.json`** (new, 1.0.0), listed in `contracts/index.json` and the coverage table. It has 5 states (default, signals, compact, suspended, loading), 8 clauses, 13 checks and a 44px density row for the signal rows. The React build is `identity: "contract"`, so `__tests__/astro/contracts.test.ts` and `__tests__/contracts/tsx-contracts.test.tsx` both run the whole contract. `contracts/ui/` grows from 16 to 17 contracts.
- **`mzizi-trust-meter.tsx`: Changed to the contract's markup.** The contract allows no inline style and no script, so the React build changes too:
  - It is a server component now: no `"use client"`, no harness hook, and so no enter animation, which the contract's `gaps` records.
  - Its bars are SVG `<rect>` widths in a 0–100 viewBox instead of `style` widths, and values are clamped to 0–1.
  - Score and signal colours are the `--status-*` utility classes instead of `var(--status-*, #hex)` styles. The Ubuntu signal is tanzanite in every brand, the one mineral the contract declares.
  - Icons come from the design system's `Icon` (`site-icon`) instead of Lucide.
  - The main root now carries `data-portal`, `data-level` and `text-card-foreground`.
  - Props are unchanged. The exported `TrustSignal` type is kept for existing imports but marked deprecated.
  - `registryDependencies` is now `site-icon` alone. It was `card`, `progress`, `badge`, `mzizi-verified-badge` and `mzizi-harness`, none of which the meter used after this change.
- **`site-icons`** gains two glyphs, `star` and `trending-up`, for the meter's Ubuntu-points line and its header.
- **`mzizi-verified-badge`.** A doc comment and a test title dated the `showScore` default to "4.12", a release that does not carry it (#550 merged after 4.12.0). Both now name #550.
- **`@bundu/ui`.** The sync needs a `scripts/registry-map.json` entry for `mzizi-trust-meter` in `mzizi-dev/packages-npm` when it bumps its registry pin.

### Added — `mzizi-place-card` takes a `linkComponent` and loads its cover lazily, with a `priority` opt-out (2026-10-24, #549)

Gaps 1 and 2 of the Kweli review of kweli#228 (the 4.11.0 re-vendor), tracked in #543.

- **`linkComponent`.** With `href`, the card's link can be rendered by the app's router link (Next `Link`, a React Router `Link`), so the app keeps client-side navigation and prefetch. The component receives `href`, `className` and `children`, plus the attributes the plain `<a>` would carry: `target`, `rel`, `onClick`, `style` and `data-slot` / `data-portal` / `data-variant`. The new exported type `MziziPlaceCardLinkProps` describes them. Unset, the card renders the plain `<a>` as before. The existing rules hold either way: `rel="noopener noreferrer"` for any `target` but `_self`, `_top` and `_parent`; with `onClick` and no `href` the card is `role="button"`, and `linkComponent` is not used; clicks and keys on a control in the footer stay with that control.
- **Cover image loading.** The cover `<img>` (both variants) now has `loading="lazy"` and `decoding="async"` by default, so a long list costs neither LCP nor bandwidth, and React no longer hoists a preload `<link>` for it. The new `priority` prop loads it eagerly with `fetchpriority="high"`, for the first card above the fold.
- `__tests__/components/kweli-place-embed.test.tsx` covers both, in both variants. The place card has no contract file (a contract needs an Astro build, and the place card has none yet), so the rules are in the tests and in `registry.json`.

### Fixed — `mzizi-icons` is no longer a client module, so Server Components can import `@/lib/icons` (2026-10-24, #551)

Gap 5 of the Kweli review of kweli#228 (the 4.11.0 re-vendor), tracked in #543.

- `lib/icons/index.tsx` (`components/registry/n1-tokens/mzizi-icons.tsx`) started with `"use client"` and does `export * from "lucide-react"`. Next's flight loader rejects `export *` inside a client boundary when a server module imports it, so any Server Component that imported `@/lib/icons` failed to build. The file only re-exports icons and defines stateless components (`Icon`, `MukokoLogo`, `MineralStrip`), so the directive is removed. Client components that import it are unaffected: they get client copies as before. Kweli's stopgap for this can go when it re-vendors.
- The `registry.json` description says the module is server-safe. A test in `__tests__/components/kweli-place-embed.test.tsx` fails if `"use client"` returns, or if the file starts using a hook or a browser global. No doc, skill or MCP install note relied on the directive.

### Changed — `mzizi-verified-badge` takes `label` and `ariaLabel` and drops the trust score from its name by default; `mzizi-permission-gate`'s upgrade action uses the primary pair (2026-10-24, #550)

Gaps 3 and 4 of the Kweli review of kweli#228 (the 4.11.0 re-vendor), tracked in #543.

- **`mzizi-verified-badge`: Breaking (a default changes).** The `title` used to read "Contact Verified · Trust 0.2", so the raw trust score showed to every reader on hover and could not be changed. Now the title and the accessible name are the tier's name alone. The new `showScore` prop adds "· Trust 0.x" to both, for a trust audit view. A consumer that wants the old title passes `showScore`.
- **`label` and `ariaLabel`** (new). `label` replaces the wording, the title and the accessible name in every state: the tier name, "Account Suspended", or "<tier> — Memorial". Use it to localise the badge or to name the tier in the app's own words. `ariaLabel` sets the accessible name alone, so the title keeps the label. `showTooltip={false}` still drops only the title. Neither prop changes the tier colour.
- **`mzizi-permission-gate`.** The upgrade button was hard-coded `text-white` on `var(--color-cobalt,#00B0FF)`. On dark cobalt `#00B0FF` that is 2.4:1, which fails WCAG AA. The canon has no on-cobalt token: cobalt has only `-container` / `-on-container`. So the button now uses the brand's primary pair, `bg-primary text-primary-foreground`. In the role set, `--primary-foreground` is "text and icons on `primary`", held to body contrast. In `styles/globals.css` the pair measures 18.4:1 in light (`#141413` / `#FFFFFF`) and 16.0:1 in dark (`#F5F5F4` / `#1B1A17`). The button's focus outline is `--ring` instead of `var(--color-primary,#00B0FF)`. It is now `type="button"` with `data-slot="mzizi-permission-gate-upgrade"`. The required tier's mineral still colours the shield and the tier name.
- **Tests and contracts.** The badge cases are in `__tests__/components/kweli-place-embed.test.tsx`. The new `__tests__/components/mzizi-permission-gate.test.tsx` checks that the button names no literal colour or mineral, and that the primary pair in every theme block of `styles/globals.css` is at least 4.5:1. Neither component has a contract file, since a contract needs an Astro build and neither has one yet. The badge's default change is recorded here, in its props' doc comments and in `registry.json`.

### Changed — `package.json` is 4.12.2 on `staging` after the 4.12.0 sync-back (2026-10-24, #548)

The release-version check allows only the next patch after `v4.12.1` (tagged when #534 merged) on `staging`, so the sync-back of 4.12.0 (#547) carries `package.json`, `README.md` and a 4.12.2 record in `content/changelog/releases.json` (and `lib/changelog.generated.ts`) instead of main's 4.12.0. The `[4.12.0]` section below is unchanged.

### Changed — every dependency and override is a minimum version (2026-10-21, #534)

- **`package.json`.** Every `dependencies`, `devDependencies` and `pnpm.overrides` entry is now `>=x.y.z` with no maximum, exact pins included (owner, 2026-10-21: "mark packages with minimum acceptable, latest shouldn't be a blocker on too old of a version"). Each floor is the version the lockfile already resolved, or the advisory floor `staging` already set where that is higher: `next` `>=16.4.1` (it was an exact pin), `dompurify` `>=3.4.17` as the dependency and the override, `vitest` `>=5.0.5` and the `ip-address` override `>=10.7.4` (4.11.0, #533), and `zod` `>=4.6.7`, `shadcn` `>=4.22.1`, `body-parser` `>=2.4.0`, `undici` `>=7.30.1` and `fast-uri` `>=3.1.9` (#545). The `zod@<4.6.6` override keeps its selector, and `auditConfig.ignoreGhsas` is unchanged. Four overrides for packages not in the tree (`@xmldom/xmldom`, `lodash-es`, `uuid`, `minimatch@8>brace-expansion`) keep their old floor.
- **`pnpm-lock.yaml`.** Regenerated from `staging`'s lockfile with pnpm 10.33.0, direct dependencies resolved at their floors, so no direct dependency moves. Duplicate transitive copies of a few packages collapsed onto the newer copy already in the tree. With no upper bound, a resolve without the lockfile may cross majors (undici 8, fast-uri 4); the `micromatch>picomatch` and `minimatch@8>brace-expansion` overrides no longer hold their parent's major on such a resolve.

## [4.12.0] - 2026-10-24

Releases `staging` to `main` as the next minor above v4.11.x ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` (and `lib/changelog.generated.ts`, generated from it) move to 4.12.0. It carries the Kweli design work tracked in #543: the four Kweli Address primitives (`address-code`, `address-share-card`, `address-selector`, `address-private-row`), the `qr-matrix` lib on `uqr`, and counted signals on `mzizi-trust-meter` (#546); the kweli brand entry and `--radius-xs` (#544); and zod 3 removed with new advisory floors (#545). Nothing is **Breaking**. No Mzizi Roots crate version changes.

### Added — the Kweli Address primitives: address code, share card with QR, "deliver to" selector, private-address row; counted signals on `mzizi-trust-meter` (2026-10-24, #546)

Gap 4 of #543, upstream before Kweli consumes them (Kweli Address RFC v0.1, mukoko-dev/kweli#195). Each is an Astro build and a React build under one contract in `contracts/ui/`. Both builds render every contract state in the suites. They are server-rendered with no script, and their colour is semantic only, so Kweli's brand overlay (malachite) colours the links and the selection.

- **`address-code`** (`ui/address-code`, N2). The code (`NYU-7K2Q`) is a `<code>` in the mono face. With `href`, a 44px link follows it, and the link's accessible name names the code ("Open address NYU-7K2Q"). Without `href` the chip is the code alone.
- **`address-share-card`** (`ui/address-share-card`, N3). A QR code that opens the share link, the code chip, the link written out, and the directions in words. The QR is drawn server-side as one SVG path in `currentColor` (`role="img"`, labelled with the link it opens).
  - **New dependency `uqr`** (MIT, zero dependencies, encoding only). No registry primitive drew a QR code on `staging`: `booking-confirmation` has a placeholder and `mfa-setup` takes an image URL. The hand-written encoder in #475 is not merged.
  - **New lib `qr-matrix`** (`qrMatrix(text, ecc?)`), shared by both builds.
  - **Gap, in the contract:** in a dark theme the code is light on dark.
- **`address-selector`** (`ui/address-selector`, N2). "Deliver to" as native radios in a `<fieldset>` with a `<legend>`. Each option is a 56px whole-row label with the address's name, a line and its code. "Private" and "Link only" addresses are marked in words. An empty list says so and offers the add link.
- **`address-private-row`** (`ui/address-private-row`, N2). A row with a decorative lock, the name, the code, who can open the address written out (`data-visibility`), an optional detail line, and a 44px manage link named for the address.
- **`mzizi-trust-meter`**, extended backward-compatibly. It did not cover a list of signals with counts. New `signals` (`{ label, count, detail? }[]`) and `title` props:
  - With `signals`, the meter lists one 44px row per signal with its count, instead of the Verification / Status / Ubuntu breakdown. Kweli's "Address trust" panel is `<MziziTrustMeter title="Address trust" trustScore={…} signals={[…]} />`.
  - Without `signals` it renders as before.
  - The `role="meter"` now carries `aria-valuenow`, `aria-valuemin` and `aria-valuemax`, which it lacked.
  - `__tests__/components/mzizi-trust-meter.test.tsx` covers both paths.
- `contracts/ui/` grows from 12 to 16 contracts.

### Added — the kweli brand entry (mark, favicon, lockup) and the `xs` radius rung (2026-10-24, #544)

Two of the Kweli gaps tracked in #543.

- **Kweli brand.** Kweli already had its canon row (`lib/tokens/brand.source.ts`, malachite, #404), so `--brand-*` and `@bundu/ui`'s `brand-kweli.css` were right; what was missing was the artwork, so `mzizi_search "kweli"` found nothing. Three new asset items: `kweli-mark-light` and `kweli-mark-dark` (the kweli mark, a shield with a tick, mono in malachite: `#004D40` on light grounds, `#64FFDA` on dark, both the registry's malachite values) and `kweli-favicon` (the same mark at 32px, switching with `prefers-color-scheme`). The artwork is Kweli's own, already live on kweli.mukoko.com (`mukoko-dev/kweli`, `workers/kweli-profiles` `Mark.astro` and `public/_kweli/favicon.svg`), copied, not redrawn. Kweli has no bundu-ecosystem-icons pair, so this is the one mark that is not from that set.
- **`app-brand-mark` 1.2.0** (Astro and React). `brand="kweli"` shows the kweli pair (128px PNGs rendered from the SVG masters). New `tagline` prop: a muted line under the wordmark, for a mini-app lockup. Kweli's lockup is `<BrandMark brand="kweli" wordmark tagline="mukoko · Africa" />`, as in the Kweli Address design: lower-case serif `kweli` over `mukoko · Africa`. The tagline shows only with `wordmark`. Existing calls render the same markup as before. The contract (`contracts/app/brand-mark.contract.json`) adds the `kweli`, `kweli-lockup` and `tagline-without-wordmark` states and seven checks, run against both builds.
- **`--radius-xs` (4px).** The radius ladder gains `xs`, the unit less 3 (`calc(var(--radius-unit) - 3px)` in `styles/globals.css`), for the smallest marks: legend swatches, kbd keys, inline tags. Before this a consumer's `rounded-xs` fell through to Tailwind's default (2px) because Mzizi defined no `xs`. `brandMeta.radii`, the role ladder, `lib/tokens`, every N1 platform file (`--r-xs` and `--radius-xs` in `mzizi-tokens-globals.css`, `Radius::XS` in Rust, and the Swift, Kotlin, ArkTS, Python and React Native scales) and `design-system/tokens.json` carry it; `/v1/brand` `.radii` gains `xs` and its `system` note now reads "Ecosystem numbers: 4, 7, 12, 14, 17". No registry component changes radius.
- **`2xl` stays 17px.** The issue asked whether `radii.2xl` should be 24px, as an old `nyuchi-design` skill said. Canon says 17: `brandMeta.radii`, `styles/globals.css` (`--radius-2xl: calc(var(--radius-unit) + 10px)`), `design-system/README.md` and the current `mzizi-design` skill in `@nyuchi/mzizi-skills`, which dropped the 24px line in 0.8.0. Nothing changes for `2xl`; the stale copy is the pre-0.8.0 `nyuchi-design` skill, which is no longer published.

### Security — zod 3 removed, and floors for the advisories that failed `audit` (2026-10-24, #545)

GHSA-mrhx-c7xc-m3w5 (high) affects every zod 3 release and zod 4 below 4.6.6, and no 3.x is patched, so the org `audit` check failed every pull request (first seen on #544). zod 3.25.76 came in through `shadcn` 4.21 (which depends on `zod ^3.24.1`) and was shared by `@modelcontextprotocol/sdk` and `zod-to-json-schema`, whose peer ranges both accept zod 4.

- `shadcn` `^4.22.1` (was `^4.21.0`), which depends on `zod ^4.2.0`. `shadcn build` still builds all 657 items.
- `zod` `^4.6.7` (was `^4.6.2`), plus an override `"zod@<4.6.6": ">=4.6.6"`, so no zod below the fixed release can come back through a transitive range. The lockfile now resolves only zod 4.6.7.
- New advisories that failed the same check, raised to the first patched release: `body-parser` override `^2.4.0` (GHSA-27r3-jxmh-p828, high), `undici` `^7.30.1` (GHSA-xjj6-f33q-929c high, GHSA-4qv8-2p9j-2685 and GHSA-f72v-6w45-q472 moderate), `fast-uri` `^3.1.9` (GHSA-w74x-v6f9-j3xg, GHSA-wjr9-j795-jxcr, moderate).

After this, `pnpm audit:check` reports one low and exits 0; `typecheck`, `test` (1,251 + 481) and `lint` pass.

## [4.11.0] - 2026-10-23

Releases `staging` to `main` as the next minor above v4.10.x ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` (and `lib/changelog.generated.ts`, generated from it) move to 4.11.0. It carries the `mzizi-verified-badge`, `mzizi-place-card`, `mzizi-icons` and `mzizi-harness` fixes Kweli needs for its place embed and the dependency floors for the `audit:check` advisories (#533), and Dependabot's move to `staging` (#508). Two changes are **Breaking**: the swapped `--tier-government` / `--tier-licensed` values, and the `mzizi-icons` install path (`@/lib/icons`). No Mzizi Roots crate version changes.

### Security — dependency floors for the advisories that failed `audit:check` (2026-10-23, #533)

`pnpm audit --audit-level=moderate` failed on `staging`'s lockfile, so it failed every pull request. Raised to the first patched release of each:

- `next` 16.3.8 → 16.4.1 (exact pin kept): two critical remote-code-execution advisories (GHSA-2464-fhr4-w9xw, GHSA-673q-mjm6-r5xr) and a high denial of service (GHSA-p3m5-59mp-jv5r), all `>=16.0.0 <=16.4.0`.
- `dompurify` `^3.4.17`, as the dependency and the override (was `^3.4.16` and `^3.4.0`): a critical and a high advisory (GHSA-cg2g-xh64-v4q7, GHSA-mrv2-3pqr-j5jr), `<=3.4.16`.
- `vitest` `^5.0.3` (resolves 5.0.5), which brings `@vitest/mocker` 5.0.5: two moderate advisories (GHSA-qxg6-89mg-rqv8, GHSA-xp26-3454-mjgp), `<5.0.3`.
- `ip-address` override `^10.7.4` (was `^10.7.1`; reached through `mongodb > socks`): a moderate advisory (GHSA-rxp7-6hxx-x8q5), `<=10.7.3`.

After this, `pnpm audit` reports one low (`katex`, through `markdownlint-cli2`) and the one already-ignored high, and `audit:check` exits 0.

### Fixed — `mzizi-verified-badge` tier colours, `mzizi-place-card` gaps, the `mzizi-icons` install path and the old harness name (2026-10-21, #533)

Found when Kweli vendored these for its place embed (mukoko-dev/kweli#225; tracked in #532).

- **`mzizi-verified-badge`:** government (Gold) now reads `--tier-government` and licensed (Tanzanite) reads `--tier-licensed`. Before, each read the other's variable, so setting one recoloured the wrong tier. The N1 verification tokens (`lib/tokens`, `mzizi-tokens-typescript`) had the same swap. They now define `--tier-government` as gold and `--tier-licensed` as tanzanite, which is the Mukoko ladder. **Breaking for anyone who set `--tier-government` or `--tier-licensed` themselves:** swap your two values. Some components used these variables only as a way to get a colour: `mzizi-profile-block` and `mzizi-wallet-gate` (tanzanite), and `org-profile-page` and `permission-badge` (gold). They now read the mineral directly. `mzizi-profile-block`, `mzizi-wallet-gate` and `permission-badge` look the same as before. **`org-profile-page`'s verified tick now resolves `--status-warning` first, then `--color-gold`**: it used to read `--tier-licensed` first, so an app whose `--status-warning` is not gold sees the tick change colour. `mzizi-trust-gate`'s government-ID action now shows gold, as on the ladder. The badge is `role="img"`, so its `aria-label` is announced. Its docs no longer promise a "Tooltip with tier explanation": it only ever set a native `title`. The unused `tooltip` registry dependency is gone.
- **`mzizi-place-card`:** the row variant shows `category` under the name, as compact does. New `footer` slot. New `href` and `target` props make the root a real `<a>` (use `target="_top"` in an embed). Any target but `_self`, `_top` and `_parent` (so `_blank` or a named window) adds `rel="noopener noreferrer"`, and nothing inside the link is interactive. `onClick` still works with or without `href`; without `href` the card is `role="button"`, focusable, and answers Enter and Space. A click or key that starts on a control inside the card (a button in `footer`, say) stays with that control: it does not fire the card's `onClick`, and Enter on it is not cancelled. The tier mark is now `mzizi-verified-badge` (labelled) instead of an unlabelled dot. New `showTierLabel` prints the tier name, with "Unverified" at tier 0. The card carries `data-portal`, not only its skeleton. Docs now match the code: variants are `row` and `compact` (no `hero`), and there is an open/closed flag, not opening hours. The unused `mzizi-listing-card` and `rating` dependencies are gone, and `mzizi-icons` is added.
- **`mzizi-icons`** installs to `lib/icons/index.tsx`, the `@/lib/icons` that 151 registry components import from, instead of `lib/mzizi-icons/index.tsx`. It also re-exports every Lucide icon, because 51 names those components import were not in its curated list. **Breaking for anyone who imports `@/lib/mzizi-icons`:** import `@/lib/icons`. **Breaking for a project with a hand-written `lib/icons/index.ts`:** delete it before running `shadcn add`. shadcn writes `lib/icons/index.tsx` beside it, and the bundler resolves the `.ts` file first, so the registry module is shadowed and the names it adds go missing.
- **`mzizi-harness`** exports `useNyuchiHarness` as a deprecated alias of `useMziziHarness`. A harness vendored before the rename exports only the old name, so current components cannot import from it. Reinstall the harness, or add `export { useNyuchiHarness as useMziziHarness }` to the old copy.
- `__tests__/components/kweli-place-embed.test.tsx` covers each fix.

### Changed — Dependabot runs against `staging`, and its version bumps pass the changelog gate (2026-10-20, #508)

- **`.github/dependabot.yml`.** Both update entries (npm and GitHub Actions) set `target-branch: "staging"`, so Dependabot opens its pull requests against `staging`, where this repository merges and releases, not against `main`. Pull requests already open against `main` are not retargeted by this change.
- **Cooldown.** Both update entries set `cooldown: default-days: 7`, so Dependabot waits seven days before proposing a newly published version. Semgrep (`dependabot-missing-cooldown`) blocks a Dependabot configuration without one.
- **`changelog / entry required` (`scripts/changelog-gate.sh`).** A pull request whose author is `dependabot[bot]` passes without a `CHANGELOG.md` entry, as it already does in `mzizi-dev/mzizi`. GitHub's generated release notes are the record of a version bump. The workflow passes the author login as `PR_AUTHOR`. Any other author still needs an entry. `scripts/changelog-gate.test.sh` gains two cases: a Dependabot bump with no entry passes, and the same change from another author fails.

## [4.10.0] - 2026-10-21

Releases `staging` to `main` as the next minor above v4.9.x ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` move to 4.10.0. It also carries the 2026-10-20 owner-decision docs pass (#513): repository names, the three build targets (Workers, containers, bare metal), the four gateways and the renderer in the doctrine, `README.md`, `AGENTS.md`, the Roots RFCs and the crate READMEs and keywords. The Mzizi Roots crates stay at 0.4.0; their READMEs and `Cargo.toml` metadata change, but no crate code or version does. `staging` had lost `main`'s 4.6.0 to 4.9.0 release records (these section headings, their `releases.json` entries and the version, which read 4.5.0); they are carried forward here so the release does not take them off `main`.

### Security — `vite` 8.3.3+, `markdown-it` 14.3.3+ and `sanitize-html` 2.18.0+ (2026-10-21, #525)

`pnpm audit` on `staging` reported two high advisories, `vite` 8.3.0–8.3.2 (GHSA-587h-7wmj-h5pm, via `launch-editor`) and `markdown-it` 14.1.0–14.3.2 (GHSA-gfr2-rv44-r23c, through `markdownlint-cli2`), plus moderate `sanitize-html` advisories below 2.18.0. They failed the org's dependency `audit` check on any pull request that touches `pnpm-lock.yaml`, and the pre-commit hook. The direct ranges and overrides now start at the patched versions (`vite` `^8.3.3`, `markdown-it` `^14.3.3`, `sanitize-html` `^2.18.0`). `pnpm audit --audit-level=moderate` passes; one low `katex` advisory (dev only, via `markdownlint`) remains. No published package or API changes.

### Changed — `@nyuchi/mzizi-skills` is a minimum version, `>=0.8.1`, not `^0.8.1` (2026-10-21, #525)

Owner decision, 2026-10-21: first-party packages are pinned to a minimum acceptable version, with no maximum. On a `0.x` version a caret stops below the next minor, so `^0.8.1` could never take 0.9.0 or later without a manifest edit. `pnpm-lock.yaml` still fixes the resolved version, 0.8.5, so nothing installs differently in this pull request, and `plugin/skills/` and `lib/skills.generated.ts` are unchanged. Taking a newer bundle is now `pnpm update @nyuchi/mzizi-skills` and a regenerate, not a `package.json` edit. Third-party dependencies, and the Roots crates' `path` + `version` dependencies on each other in `mzizi-rs/`, are unchanged.

## [4.9.0] - 2026-10-20

Releases `staging` to `main` as the next minor above v4.8.x ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` move to 4.9.0, and the Mzizi Roots crates are published at 0.4.0. The `v4.9.0` tag is cut on a second merge to `main`: the first (#514) published the crates at 0.4.0, but its CI on `main` failed on a newly published `hono` advisory (GHSA-5r4p-p66f-jhc7), so `release.yml` did not tag it. The second carries the fix (#521).

### Security — `hono` 4.13.13 through the override, for GHSA-5r4p-p66f-jhc7 (2026-10-20, #521)

`hono` 4.12.4 to 4.13.10 can let a request bypass middleware on static paths (moderate). It reaches the registry only as a dev dependency, through `shadcn` → `@modelcontextprotocol/sdk`. The `hono` override moves from `^4.13.5` to `^4.13.11`, and the lockfile resolves 4.13.13. Without it `pnpm audit --audit-level=moderate` fails, which blocks the pre-commit hook and the Security Audit job on every branch, and it failed CI on `main` for the 4.9.0 release, so `v4.9.0` was not tagged. No published package or API changes.

### Added — `border-control`, a control's edge at Lc 30 and 3:1; `border` is decorative; `text-tertiary` gets its own Lc 60 floor and 4.5:1; `input` is pending until slice 4 (2026-10-20, #518)

The owner's decision on the three roles that #485 left pending (#484, 2026-10-20). The contrast gate in `pnpm tokens:sync` and `pnpm tokens:verify` reports 0 violations. It lists each decorative exemption by name, and it reports one pending role, `input`, because the controls still draw their edge with it until slice 4.

- **Added: `border-control`** (`--border-control`, `border-border-control`). It is the edge that identifies a control: inputs, selects, textareas, checkboxes, radios and switch tracks.
  - **The bars.** APCA Lc 30 **and** WCAG 3:1 (1.4.11, non-text contrast), in both themes, on every surface a control can sit on (`CONTROL_SURFACES`):
    - the ladder from `pitch` to `raised`;
    - `muted` and `wash`;
    - the aliases `background`, `card`, `popover` and `sidebar`.
  - **How it is made.** The walk starts from the `border` role, so a pack's hairline carries through, and moves toward ink in light and white in dark until both bars clear. No hex is typed by hand.
    - **Light: `#787774`.** 4.03:1 and Lc 63.9 on base, and 3.05:1 and Lc 46.6 on `raised`, the tightest.
    - **Dark: `#818180`.** Lc −34.9 and 4.98:1 on base, and Lc −30.9 and 3.57:1 on `raised`.
  - **Why both bars.** Lc 30 alone stops at `#B4B3AF` in light, which is 1.81:1. A rule's new optional `wcag` field holds the ratio, and both derive walks and the gate measure it with the existing `wcag()`.
  - Registered in `@theme` like every colour role. No component uses it yet: moving the controls onto it is slice 4.
- **Changed: `border` and `sidebar-border` are `decorative`.** They are soft hairlines between regions (`#E7E5E0` / `#2A2927`, unchanged, Lc 0 on base), exempt from the Lc 30 ui bar. The reason in the manifest says they are never the only cue. Only a `ui` role can be decorative.
- **Changed: `input` is measured as the edge controls draw today, and reports pending.** Every control uses `border-input`, and `--input` is the control's own fill (`#FFFFFF` / `#100F0E`, about Lc 0). It is held to the same Lc 30 and 3:1 on the same surfaces. All 26 of its measurements are pending, with a reason that names slice 4, so the gate does not count a control edge as passing before one exists.
- **Changed: `text-tertiary` is gated at Lc 60 and WCAG 4.5:1.** Lc 60 is APCA's minimum for non-body text (placeholders, captions, timestamps, metadata); it was pending against 75. A text rule that names `nonBody` gets that floor; `nonBody` implies the bar, so the rule sets no `min`. Only a text role can use it.
  - **4.5:1 too.** The owner's decision on the ratio was "Add 4.5:1 too" (WCAG 1.4.3). `textRamp()` reads the ratio from the rule and walks the tier to both bars, on `base` and `surface`, the surfaces `text-secondary` is held to.
  - **Light moves from `#797877` to `#6B6A69`.** It was Lc 63.3 and 3.97:1 on base, 60.4 and 3.79:1 on surface. It is now Lc 69.7 and 4.86:1 on base, 66.8 and 4.65:1 on surface: 8.5 Lc under `text-secondary` (`#575655`, 78.2 / 75.3).
  - **Dark stays `#B3B3B1`.** Lc −60.9 and 9.25:1 on base, −60.5 and 8.91:1 on surface, 14.5 Lc under `text-secondary`.
- **The bars live in one place.** `BODY` (75), `NON_BODY` (60) and `UI` (30) are exported from `lib/tokens/roles.source.ts`, with `contrastFloor()` and `contrastMin()`. The gate and the text ramp read them from there.
- **Fixed: `derive: "fill"`.**
  - It honours a foreground's `wcag` ratio.
  - It holds a text-derived foreground to what that foreground will paint: a fill moves only where the foreground cannot reach its bar by its own walk.
  - The Mzizi pack's derived values do not change.
- **`roleGate()` returns `decorative`** beside `results`, `violations` and `pending`. The report line reads `✓ role gate: 215 of 241 measurements pass, 0 violations, 26 pending`, followed by each pending role with its reason and the decorative list.
- **`brand.source.ts`:** the `border` usage that `/v1/brand` serves no longer says it is a control's edge.
- **Regenerated** by `pnpm tokens:sync`: `mzizi-tokens-globals.css`, and the TypeScript, Swift, Kotlin, ArkTS, React Native, Python and Rust token files.

### Fixed — `markdown-renderer` 1.2.1: four parser bugs from the `@bundu/ui` 0.6.0 review; `brand-mark` 1.1.1: an unknown brand is a clear error (2026-10-20, #517)

Found by the code review of `@bundu/ui` 0.6.0 (mzizi-dev/packages-npm#63), which builds from registry v4.8.0. Each was confirmed by a failing test on `staging` first. The parser fixes are in `markdown-parse.ts` and the Rust parser alike, each with a shared fixture case that both run (81 cases in all).

- **Rich text: a list placed directly in a list.** Google Docs and Word paste a nested list as a child of the `<ul>` or `<ol>`, between its `<li>`s, not inside one: `<ul><li>a</li><ul><li>nested</li></ul><li>b</li></ul>`. Only `<li>` children were read, so the nested list and its words were lost. It now nests under the item before it, as a browser draws it. One that comes before any item gets an item of its own with no line (the contract's gaps say it shows an empty marker).
- **Rich text: `<br>` in `<pre>`.** A code block read its text without its `<br>`s, so `<pre><code>line1<br>line2</code></pre>` showed `line1line2`. A `<br>` is now a line break in it, including one at the start (only a source newline right after `<pre>` is dropped, as a browser drops it), and a space in inline `<code>`.
- **A numbered line in a paragraph.** A line such as `1984. was a year` or `2) or two` ended the paragraph and started a list. As in CommonMark, a list now interrupts a paragraph, or the text of the list item before it, only when its first item has text and, if numbered, is numbered 1. So `Text\n1984. was a year` stays one paragraph of two lines, `- a\n  2) foo` is one item of two lines, and a line that is only a marker, such as `-`, after a paragraph line no longer draws an empty bullet. After a blank line, or numbered 1, it is still a list, and a bullet with text still interrupts.
- **List indentation.** An item indented between two open levels (`- a\n    - b\n  - c`) started a second nested list under `a`. It now joins the nested list it falls inside, so `a` holds one list of `b` and `c`, and an item two spaces deeper than it nests under it. Nesting is still by indentation, not CommonMark's content columns (a contract gap now says so).
- **BrandMark.** `<BrandMark brand>` with a brand outside the shipped set (from untyped data, or one whose icon pair has not shipped, such as `"bundu"`) threw `Cannot read properties of undefined` during render, in both the Astro and React builds. It now throws `BrandMark: unknown brand "bundu"; expected one of "nyuchi", "mukoko"`, and a name such as `toString` no longer reaches the object's prototype. It shows no other brand's mark in its place. `contracts/app/brand-mark` 1.1.1 says so.
- `contracts/ui/markdown-renderer` 1.2.1 states these rules in its behaviour and gaps; no state or check changed. Shared fixture cases also pin, in both languages, that a self-closing `<svg/>` or `<math/>` inside a paragraph is closed (already so on `staging`), and that a self-closing slash on `<iframe/>` or `<textarea/>` is ignored, as a browser ignores it, so they drop to their end tag (per the contract, checked against parse5).

Not changed, because `staging` already has them (#483): a tab between a link's address and its title ends the address (the title is dropped and the hover title is the address, per the contract), and backslash escapes in an address are undone (`[a](foo\)bar)` goes to `foo)bar`, still through the link allow-list).

### Added — `markdown-renderer` 1.2.0: a link shows its address on hover, normalised, with an IDN host as punycode (2026-10-20, #483)

Closes #470, a follow-up from the Toddle extension's review (#460): its old flag renderer showed each link's address on hover, and `markdown-renderer` 1.1.0 did not.

- **Every kept link has a `title`**: its address as the URL parser writes it, with the scheme and host lower-cased and the host in ASCII. An internationalised host shows as punycode, so a look-alike such as `https://аpple.com` (a Cyrillic `а`) reads `https://xn--pple-43d.com` on hover. A `mailto:` address shows each domain the same way (`mailto:help@аpple.com` reads `mailto:help@xn--pple-43d.com`); a `tel:` address is as written. The `href` stays as written. All three builds give the same title: TypeScript reads the WHATWG URL `hostname`, and Rust uses the `url` crate's host parser (`idna` plus the same percent-decoding and IPv4/IPv6 rules), now a dependency of `mzizi-ui` at 2.5.4 or later (the first `url` releases on `idna` 1.x, which the parity depends on).
- **Where TypeScript has no `URL` global**, it keeps only the hosts it can write exactly as the parser does (plain ASCII names, lower-cased, and dotted-decimal IPv4 addresses) and refuses the rest (an IDN, `0x7f.1`, `1.2.3.999`, an `xn--` label, percent-encoding, IPv6), so a kept link's title never depends on the runtime. Every browser, Node, Deno and Workers has `URL`.
- **A web address whose host the URL parser rejects is refused** (`https://a<b/`, `https://1.2.3.999/`, `//:80/x`), and so is one whose port is not a number up to 65535 (`https://example.com:abc/`, `:99999`), as `new URL()` refuses both, since no browser could follow it. A `mailto:` address with a domain the parser rejects (`mailto:a@`, `mailto:a@1.2.3.999`) is refused too. The https-only rule and the host and credentials checks are unchanged.
- **The tree.** A link node now carries `title` (`{ t: "link", href, title, c }`; Rust `Inline::Link { href, title, children }`), and `markdown-parse` exports `safeLink` (`mzizi_ui::safe_link`), which returns both. `safeHref` and `safe_href` are kept. **Breaking** for code that builds or matches link nodes or list items itself (see the next entry). The #486 test of a decoded rich-text address now expects the kept link's `title`, and the `markdown-renderer` item's description in `registry.json` names the hover title and `safe_link`.
- `contracts/ui/markdown-renderer` 1.2.0 adds a `titles` state (an IDN look-alike, a loud scheme and host, a relative link, a `mailto:` look-alike) with checks on each title, and a check that every kept link has one. The Astro, React and Rust builds pass it.

### Fixed — `markdown-renderer`: five parser bugs in `markdown-parse` and the Rust parser (2026-10-20, #483)

Found by code reviews and confirmed by running the code. Each has a shared fixture case that TypeScript and Rust both run (72 cases in all, with the heading case from #500) and a unit test in each language.

- **Emphasis.** A search for a closing marker that failed over the whole line stopped later searches inside a mark from finding theirs: `*x **a *b***` showed the text `*x` and then a bold `a *b*`. The cache now remembers where the failed search started and answers only searches to the end from there on, so it renders `*x <strong>a <em>b</em></strong>`, as CommonMark does (`_x __a _b___` and `*a* b *c **d *e***` too).
- **Rich text: dropped elements.** A `<script>`, `<style>`, `<template>`, `<svg>` or other dropped element ended at the first tag that started with its name, so its content could show as text: `<script>var s="</scripts>"; secret()</script>` showed `"; secret()`, and `<template><template></template>secret</template>` and `<svg><svg></svg>secret</svg>` showed `secret`. It now ends where a browser ends it. A text element (`<script>`, `<style>`, `<textarea>`, …) ends at its own end tag (`</script` followed by whitespace, `/` or `>`; inside `<!--` a nested `<script>` needs its own `</script>` first, as the HTML tokenizer reads it). A `<template>`, `<svg>`, `<math>`, `<object>` or `<head>` ends at the end tag that matches it once what is nested in it has closed, the way a browser nests it. An end tag inside a comment, an attribute value, a CDATA section or a nested text element does not end it, and inside SVG or MathML a `<script>` is not a text element until a tag such as `<p>` returns to HTML. Where a browser would end it sooner, it is dropped to the later end.
- **Rich text: tags and comments are read as the HTML tokenizer reads them.** A tag's name runs to whitespace, `/` or `>` (`<svg-x>` is not `<svg>`), only HTML whitespace separates attributes (so `title=\u00a0"…"` opens no quote), `<svg/>` is empty, a comment also ends at `--!>` (and `<!-->` is empty), and a doctype or other bogus comment (`<!DOCTYPE html>`, `<?xml …?>`, `</ x>`) no longer shows as text. A random cross-check of 240,000 generated documents against parse5, a spec-compliant HTML parser, found no word a browser hides that the reader shows. The contract's gaps name what it still does not model (`<select>` content, which browsers parse differently from one another).
- **Rich text: lists.** Text after a nested list in an `<li>` was joined to the text before it and the list moved below: `<li>a<ul><li>b</li></ul>c</li>` showed `ac`. It now stays in document order: a list item's `children` can hold `{ kind: "lines", lines }` after a nested list (Rust `ListChild::Lines`).
- **Trailing backslash.** Every paragraph line lost one trailing backslash, so `Save it to C:\` lost its `\`. A backslash is dropped (as a hard break) only when another line follows.
- **Link addresses.** The address ended only at a space or a newline, and backslash escapes stayed in it: `[a](http://x.com\t"title")`, with a tab before the title, put the title into the `href`, and `[a](http://x.com/\(y\))` kept the backslashes. It now ends at a space, a tab or a line break, as CommonMark ends it, and escaped ASCII punctuation is unescaped. Other whitespace, such as a no-break space, is part of the address, as in CommonMark, and so is a control character; either way the link is refused, as in 1.1.0, never sent to the part of the address before it (`[a](https://x.com/a\u00a0b)` does not go to `https://x.com/a`).

Also: `markdown-parse.ts` is formatted with the repo's Prettier config (packages-npm syncs it byte for byte and had to exempt it from `vp fmt`), and `markdown-renderer.astro` draws the tree with plain recursive template functions and one dynamic heading tag instead of an `Astro.self` instance per node and a six-way ternary. Its output is byte for byte the same.

### Changed — the Mzizi Roots crates move to 0.4.0 (2026-10-20, #483)

The next minor above `mzizi-rs-v0.3.0`, so `mzizi-ui` 0.4.0 on crates.io carries `markdown-renderer` 1.2.0. **Breaking** for code that builds or matches `Inline::Link` or `ListItem::children` (now `Vec<ListChild>`). `mzizi-ui` depends on `url` 2.5.4 or later. The crate READMEs and the `mzizi-roots` crate docs install `"0.4"`. `plugin/skills/mzizi-roots/SKILL.md` still installs `"0.1"`: it is a copy of the published `@nyuchi/mzizi-skills` bundle, so it changes when that skill is fixed in `mzizi-dev/agent-tools`, republished, and this repo bumps its pin.

### Changed — docs follow the 2026-10-20 owner decisions: repo renames, three build targets, four gateways, Mzizi's own renderer (2026-10-20, #513)

- **Repo renames.** The Mzizi API repository is now `mzizi-dev/mzizi-api` (formerly `mzizi-api-gateway`). `AGENTS.md`, `CONTRIBUTING.md`, `SECURITY.md`, `README.md`, `docs/deploying.md` and `docs/roots/RFC-roots.md` use the new name. The old name is kept once, in brackets, where a reader might look for it. Live hosts do not change: `api.mzizi.dev` is the same. The owner has renamed the repository; GitHub redirects the old name.
- **README corrected.** The README called the API gateway "a pure-Rust Cloudflare Worker". It is a Hono (TypeScript) Worker. The ecosystem table and the host table now say so.
- **Four API gateways.** `README.md` (new "The four API gateways" table) and `AGENTS.md` (new "Build targets and the four API gateways" section) name the Mzizi API, the Nyuchi API (B2B), the Mukoko API and the Nyuchi Servers API. Only the Mzizi API is served from this repository. The other three are described as today's state and as decided direction, and their private repositories are named, not linked.
- **Three build targets.** `docs/roots/RFC-roots.md` §2.2 records the owner's 2026-10-20 decision that Roots and the server crates target Cloudflare Workers, containers and bare metal. It is marked as direction: the Workers, container and bare-metal host adapters are not built, and the container and bare-metal work is designed and waits for the Phase 0 gate (the language's RFC-0016, `mzizi-dev/mzizi#123`, is approved as design only, owner 2026-10-21). The container target is a standard OCI image, built with Docker by default and run by any OCI runtime. The planned axum adapter for containers and bare metal sits beside `mzizi-worker` in the plan. `mzizi-roots-server`'s README and `Cargo.toml` describe the same three targets, and its keyword `observability` becomes `containers` (crates.io keywords are capped at five). Every Rust crate still builds and tests natively; `mzizi-roots-server`'s dependency-free features also pass a `wasm32-unknown-unknown` `cargo check`, run for this entry.
- **Components.** `RFC-roots.md` §2.1 carries a status note: Mzizi Roots uses Mzizi's own `render(props) -> String` path, not Dioxus, and Dioxus remains a dependency of `mzizi-ui`, `mzizi-brand`, `mzizi-shell`, `mzizi-docs` and the two umbrellas until the migration in `docs/roots/RFC-roots-renderer.md` finishes. Seven files have a `render` path (skeleton, badge, progress, separator, status-badge, safe-area-frame, chart). The renderer RFC's status now says which PRs landed. `AGENTS.md`, the crate READMEs and `docs/pulling-in-primitives.md` say the Dioxus part is in transition. No new Dioxus, Leptos or Yew work is accepted, and Svelte is out.
- **Doctrine.** `content/doctrine/genetic-code-conventions/domain-and-docs-routing.mdx` says that Workers is what ships today and records the three-target decision as direction. `lib/doctrine.generated.ts` is regenerated from it.
- **Private repositories unlinked.** The README's ecosystem table named `nyuchi/mukoko-platform`, `bundu-labs/bundu-docs` and `nyuchi/nyuchi-docs` as links; it now names them as text, and the Nyuchi Console row names `nyuchi/nyuchi-platform`. `RFC-roots.md` links `mzizi-api#49` at its new address.
- **Not changed in this entry.** `registry.json` descriptions for the `mzizi-data` and `mzizi-mongodb` items sit on open pull requests and are not on `staging`. `plugin/skills/` and `lib/skills.generated.ts` are generated from `@nyuchi/mzizi-skills` and still say `mzizi-api-gateway` and "every Worker is TypeScript"; they clear when that bundle is republished. Code comments and `.github/workflows/notify-pin-bots.yml` still name the old repository, which GitHub redirects after the rename.

### Added — `mzizi-ui` gets a render path with no Dioxus for six static primitives, byte-identical to `dioxus-ssr` (2026-10-20, #510)

- `separator`, `progress`, `badge`, `status-badge`, `safe-area-frame` and `chart` each gain `RenderProps` and `render(&RenderProps) -> String`, beside their Dioxus component. The Dioxus components are unchanged, and `dioxus` stays a dependency of every `mzizi-rs` crate. This is the first batch of `docs/roots/RFC-roots-renderer.md` §5; alert, card and markdown-renderer follow.
- Checked by `mzizi-ui/tests/render_parity.rs`: 40 cases, each compared byte-for-byte with `dioxus-ssr`. The `status-badge` and `safe-area-frame` states come from `contracts/ui/*.contract.json`; the rest are undeclared cases (the five escaped characters, non-ASCII text, empty values, chart's loading and container branches).
- Goldens for those cases are committed under `mzizi-ui/tests/goldens/`, captured from `dioxus-ssr`, so the later PR that removes Dioxus can still check parity.
- Each registry file carries its own inline escaping writer; `mzizi-ui/src/html.rs` holds the reference and a test that holds every copy to it.
- Public API: the `RenderProps` and `render` items of those six modules. Additive, unreleased, and nothing is published or version-bumped.

### Removed — Svelte from the registry's text, doctrine, validators and tests (2026-10-20, #507)

- **Doctrine, docs and README.** Svelte is no longer named as a framework or a target. `astro-vite-plus` drops its "two surfaces still carry Svelte" passage; `resolver-deployment-decision` drops `shadcn-svelte` from its verified list; `docs/pulling-in-primitives.md` drops the `svelte` tier example and its "Svelte" install section (the `optional` tier now reads "none today"); `docs/roots/RFC-roots.md` and `README.md` drop Svelte from their framework lists and from the mini-app description.
- **Components.** The comments in `mzizi-motion.tsx` and `mzizi-ai-context.ts` no longer name Svelte. No component code, token, contract or Rust crate changed. `lib/doctrine.generated.ts` and `lib/registry-source.generated.json` are regenerated from those sources.
- **Validators and tests keep refusing Svelte.** `scripts/validate-registry.mjs`, `lib/astro.ts` and `__tests__/astro/contracts.test.ts` still list `svelte` among the frameworks an Astro target may not import, beside React, React DOM, Next, Preact and Vue, so a module that imported it fails the framework-free check. `docs/roots/RFC-roots.md` keeps naming it in that rule.
- **Not changed here.** `plugin/skills/mzizi-roots/SKILL.md` and `lib/skills.generated.ts` still say "no React, Svelte or Vue layer under Astro". Both are copies of the published `@nyuchi/mzizi-skills` bundle, which is generated and must not be hand-edited. The latest published bundle (0.11.0) still carries the sentence, so it clears when that bundle is republished from `mzizi-dev/agent-tools` and this repo bumps its pin. Past `CHANGELOG.md` entries and the generated release history are unchanged.

### Changed — registry descriptions: SvelteKit becomes Astro as design direction; `mzizi-fundi` says what the crate is; Rust APIs named in Rust-led descriptions (2026-10-20, #504)

- **Ten N1 items (`mzizi-a11y`, `mzizi-data`, `mzizi-dx`, `mzizi-harness-prewire`, `mzizi-icons`, `mzizi-layout`, `mzizi-locale`, `mzizi-motion`, `mzizi-platform`, `mzizi-resilience`).** Their description said `wasm-bindgen` exposes the interface to SvelteKit. It now says that Astro renders the HTML on the server, with WASM sent to the browser only for behaviour through the component's `data-slot` root, and that static components ship zero WASM. It is stated as design direction: no Rust crate or WASM build of these components exists today. The React hook names in these descriptions are unchanged, because these components have no Rust build.
- **`mzizi-fundi`.** The description said both that it is deployed as a Cloudflare Worker and that it is not one. It now describes the crate: the client-side rung (it decides what is worth filing, shapes the issue and learns which fixes worked), with its three modules named. It makes no network calls. The healing loop is a separate TypeScript Worker in agent-tools. The Supabase read the description attributed to the Worker is removed, because neither the crate nor the Worker source named in the N9 doctrine reads Supabase.
- **Rust-led descriptions.** `mzizi-avatar-stack`, `mzizi-meta-tile`, `mzizi-theme-provider`, `status-badge`, `markdown-renderer` and `mzizi-seo` no longer name React Server Components, React context or Next.js App Router, and each names its Rust API (the `mzizi-brand`, `mzizi-shell`, `mzizi-ui` and `mzizi-discovery` items).
- **Not changed.** The Dioxus wording, `mzizi-data`'s node and its React hook names. No component code, contract, or Rust crate changed. Only `registry.json` descriptions changed; the derived fields (`title`, `categories`, `docs`, `author`) were regenerated by `pnpm registry:metadata` and are unchanged.

### Added — `mzizi-ui` `skeleton` gets a render path with no Dioxus (`render`), byte-identical to `dioxus-ssr` for the tested cases (2026-10-20, #506)

- `mzizi_ui::skeleton::render(&RenderProps)` returns the skeleton's HTML as a `String`. It is the first `mzizi-ui` component whose render path has no Dioxus dependency. `mzizi-discovery`'s `mzizi-seo` already writes its `<head>` HTML without Dioxus (`Metadata::to_head_html`), so this is not the first Roots HTML writer without Dioxus. The Dioxus `Skeleton` is unchanged, and no other component changes yet.
- Checked by `mzizi-ui/tests/render_parity.rs`: the output equals `dioxus-ssr`'s output for every state of `contracts/ui/skeleton.contract.json` and for six undeclared cases (quotes, the five escaped characters, a non-ASCII class). A mutation of the quote escape fails it.
- The escaping writer is crate-internal (`mzizi-ui/src/html.rs`), with no dependencies. It uses the reference table `dioxus-ssr` uses today. The registry file `skeleton.rs` carries its own inline copy of it, so that one file installs alone; a unit test in `html.rs` holds the two equal.
- Public API: two new items, `skeleton::RenderProps` and `skeleton::render`. Additive only. Nothing is published or version-bumped here.
- The design for removing Dioxus from every `mzizi-rs` crate is in `docs/roots/RFC-roots-renderer.md`. It is design, not shipped behaviour: the rest of the Roots crates still render through Dioxus.

### Security — `markdown-parse`: a long run of spaces or tabs in a heading no longer freezes the page (2026-10-14, #500)

Upstreamed from the Toddle extension's installed copy of this file (nyuchi/toddle-enhancement-extension#68).

- **The bug (ReDoS).** The ATX heading expression `/^ {0,3}(#{1,6})[ \t]+([^]*?)(?:[ \t]+#+)?[ \t]*$/` backtracked quadratically on a run of spaces or tabs inside a heading: one 160,000-character line such as `# a`, spaces, `b` took about 50 s to parse, so one crafted line of Markdown could freeze the page that renders it, in React and in Astro.
- **The fix.** `markdown-parse` reads a heading with `atxHeading`, a one-pass function that gives the same level and text as the expression for every line; the same line now parses in milliseconds. `atxHeading` is exported.
- **Nothing else changes.** It matches the old expression on 20,000 generated lines in the test suite (and on 1,000,000 random lines and every line of up to 10 characters over space, tab, `#`, a letter and U+2028 before merging). A new shared fixture case pins heading closers (tabs, a `#` with no space before it, a text of `#`s), which the Rust build passes unchanged: its `heading` is hand-written and already linear. The fixture has 56 cases, identical in TypeScript and Rust. The contract is unchanged.

### Changed — `markdown-renderer`: more tests for its link and image address allow-list (2026-10-10, #486)

- New cases in `__tests__/components/markdown-renderer.test.tsx` cover more refused address forms, decoded rich-text attributes, scheme-relative external links, refused links rendered as plain text, and images (never emitted).
- The component and its contract are unchanged.

### Added — the role layer: N1 tokens components can name, switchable per brand (2026-10-07, #485)

Slice 1 of #484 ("switchable N1"). It adds roles and changes no component and no contract. A role is a name with a job (`status-success-text`, `rounded-control`, `h-touch`). The Mzizi palette is now the default pack that maps onto the roles, so a later slice can let a brand bring its own pack.

- **`lib/tokens/roles.source.ts`, the role manifest.** Each role has a `name`, a `kind` (text, fill, ui, surface, size, radius or font), `required`, a `contrast` rule and the Mzizi default mapping per theme. It covers:
  - **identity:** `primary`, `ring`, `brand-accent` and the new `app-accent`, each with a foreground;
  - **surfaces and the shadcn set,** as today;
  - **status tones:** `status-{success,warning,info,danger,premium,neutral}`, each with `-container`, `-on-container` and `-text` (malachite, gold, cobalt, terracotta, tanzanite and the muted ladder);
  - **lifecycle:** `status-{stable,beta,alpha,deprecated}`, aliases of the tones;
  - **destructive:** `destructive`, `-foreground`, `-container` and the new `-text`, red #B3261E. It stays separate from the terracotta `status-danger` (owner decision, 2026-10-07);
  - **categorical:** `chart-1..7` and the new `category-1..7`;
  - **size:** `spacing-touch` (56px) and `spacing-touch-min` (48px), plus `spacing-control`, `-sm`, `-lg`, `-icon`, `-dense` (32px, fine pointer only), `spacing-field` and `-sm`, from `brandMeta.componentSpecs`;
  - **radius:** `radius-control` (pill, 9999px: Mzizi stays pill and a pack may switch it), `-field`, `-badge`, `-card` (14px) and `-dialog` (17px);
  - **font:** `font-body`, `font-display` and `font-code`.
- **`mzizi-tokens-globals.css` declares every role.** Each one is a bare var in `:root`, redeclared under `.dark` / `[data-theme="dark"]` where the theme changes it. Each one is also registered with Tailwind in `@theme inline`: `--color-<role>`, `--radius-<role>` (bare `--r-<role>`) and `--spacing-<role>` (bare `--size-<role>`). A brand moves a role by redeclaring one var, with no Tailwind rebuild.
  - **The touch floor.** `--spacing-touch-min` is the literal `3rem`. Every size role the manifest marks as a floor (`touch`, `control`, `control-sm`, `-lg`, `-icon`, `field`, `field-sm`) is registered as `max(var(--size-<role>), 3rem)`, so a brand that lowers the bare var still paints 48px. A size role marked `fixed` is registered as its own literal value.
  - **Radius roles follow their rung.** `--r-control`, `--r-field` and `--r-badge` are `var(--r-full)`, `--r-card` is `var(--r-base)` and `--r-dialog` is `var(--r-xl)`, so a consumer that moves a rung moves the role too, as `--r-badge` and `--r-card` did before. `--r-button` and `--r-input` stay as deprecated aliases of `--r-control` and `--r-field`.
  - **Alias chains.** A role that had to be derived to meet its contrast bar is a measured literal in both themes. So overriding its source var (`--error` for `--destructive`) moves it in both themes or in neither, never in one. The stylesheet header documents the rule.
- **Fonts move to a non-inline `@theme`.** `.font-sans` used to compile to the literal "Noto Sans". It now compiles to `var(--font-sans)`, which is `var(--font-body)`, declared on `:root`, so a brand can override the type at runtime. `font-sans`, `font-serif` and `font-mono` stay as aliases.
- **The contrast gate.** `pnpm tokens:sync` and `pnpm tokens:verify` measure the Mzizi mapping with the existing APCA code and fail on a violation:
  - text roles need |Lc| ≥ 75 on `base` and `surface` in both themes;
  - a foreground needs ≥ 75 on its fill;
  - UI roles need ≥ 30;
  - every size marked as a floor must be ≥ `spacing-touch-min`;
  - a derived value must exist. A fill is walked the way all of its foregrounds allow, and a foreground on a derived fill is resolved after the fill. When no walk clears the bar, the gate fails and names the roles, and nothing is painted #000 or #FFF.
- **Where the gate moved a value:**
  - `--text-secondary` and `--text-tertiary` are walked to clear their bar on `--surface` too;
  - `status-danger-text` light, `status-premium-on-container` dark, `destructive-text` and the dark `destructive` fill get measured values derived with `walk()`, beside the untouched palette variables;
  - three roles are left pending an owner decision, listed in the manifest and pinned by a test: `border` and `sidebar-border` (a decorative hairline, about Lc 0 on base) and `text-tertiary` (Lc 60 by design).
- **The duplicated constants are folded.** `STATUS`, `RADIUS`, `SIZING`, the surface `LADDER` and `MUTED` in `scripts/render-globals-css.ts`, and the radius and font scale in `scripts/sync-tokens.ts`, are now read from canon (`brand.source.ts`). They keep the same exported names, so the text ramp and the gate measure the same surface. `tokens:sync` resolves the roles once and passes them to the gate and every emitter.
- **Every platform file carries the roles,** resolved for the Mzizi pack in both themes:
  - Swift and Kotlin: `MziziRoles.Light` / `MziziRoles.Dark`;
  - ArkTS and React Native: `MziziRoles`;
  - Python: `MziziRolesLight` / `MziziRolesDark`;
  - TypeScript: a generated `roles` region in `mzizi-tokens-typescript.ts`;
  - JSON twin: `roles` in `renderGlobalsJson`;
  - Rust: `mzizi-tokens` gains `RoleColors`, `Roles { light, dark }`, `Roles::mzizi()`, and the size, radius and font roles as consts. Every floored size has a compile-time `const _: () = assert!(Roles::X >= Roles::SPACING_TOUCH_MIN)` item outside the tests, so any build fails if one undercuts the floor.

### Fixed — `text-base` is Tailwind's 16px font size again, not the page colour (2026-10-07, #485)

`mzizi-tokens-globals.css` registered `--color-base`, so Tailwind compiled `text-base` to `color: var(--color-base)`. That is the page background, which made input text invisible and dropped the 16px size (#456). The ladder step now registers as `--color-surface-base` (`bg-surface-base`), and nothing in the registry used `bg-base`. A test compiles the stylesheet with the repo's Tailwind and checks that `.text-base` is a font size, and that no role key collides with a Tailwind keyword.

### Fixed — `--muted-foreground` clears APCA Lc 75 on cards, not only on the page (2026-10-07, #485)

Light `--text-secondary` (`--muted-foreground`) was walked to Lc 75 on `--base` only, so it measured Lc 72.5 on `--surface`, the card colour (#399, as the registry ships it). It is now `#575655`: Lc 78.2 on base and 75.3 on surface. Light `--text-tertiary` moves the same way, to `#797877`. The dark values already cleared both and are unchanged.

### Added — every contract runner fails an inline `style` attribute, in Astro, React and Rust (2026-10-07, #478)

`MineralStrip` in `@bundu/ui` 0.2.0 coloured its segments with an inline `style=`, so it rendered colourless under an app CSP without `'unsafe-inline'` (#444). `@bundu/ui` 0.3.0 fixed the strip. The registry now enforces the rule on everything a contract holds.

- **Rendered: the rule.** Every state of every build a contract declares is rendered, and any element with a `style` attribute fails, however the style was written.
  - **Astro and React:** `evaluateInlineStyles` in `contracts/runner.ts` is the one CSP check, and `evaluateTheming` calls it in the same pass as the colour checks. Its messages are unchanged, so `@bundu/ui`'s synced runner and its tests keep working; `__tests__/contracts/runner-theming.test.ts` pins both functions' output. The new `inlineStyles` export lists each style with its value. The React `badge`, which its contract holds by identity only, is now rendered in every state too.
  - **Rust:** `Case::check` in `mzizi-rs/contract-eval/` applies it to every top-level node of the SSR output, so it also sees Dioxus CSS-property attributes such as `background_color:`. Every Case-based suite has it: `mzizi-ui`'s `contracts_json.rs`, which also renders `badge.rs`, and `mzizi-brand`'s.
  - **No declared Rust build is skipped.** `contracts_json.rs` fails, naming the contract and the path, when a `.rs` a contract declares does not exist under `components/registry/`, or when no crate's suite evaluates it (a renderer in `mzizi-ui`, or an entry in `mzizi_brand::CONTRACTS`).
  - **Recorded gaps (#481).** Eleven `mzizi-brand` components still render inline styles. Each names the properties it may render in its `Case`'s `allowed_styles` (for example `animation` and `stroke`). Any other property fails, and so does an allowed property no state renders any more, so each list only shrinks.
- **Source: a backstop, read with real parsers.** `inlineStylesInSource` in `contracts/source-scan.ts` scans every `.astro` and `.tsx` a contract declares. It walks the TypeScript compiler's syntax tree for a `.tsx`, and `@astrojs/compiler-rs`'s (the parser the installed `astro` compiles with) for an `.astro`, so comments, strings, JSX text, nested objects and component props never read as a style. A source the parser cannot read fails the scan.
  - It reports a valued `style` attribute on a lowercase element in any form (`style="…"`, `style={…}`, `` style=`…` ``, `{style}`), a spread object literal with a top-level `style` key, `<style define:vars>`, a top-level `style` key in a `createElement`, `cloneElement` or `jsx` call on an element (not a component), and `setAttribute("style", …)`.
  - It is not part of `contracts/runner.ts`, so `@bundu/ui`'s synced runner gains no parser dependency.
  - There is no `.rs` source scan: no Rust parser is available from TypeScript. The rendered check holds every Rust build.
- **Fixtures.** In React, Astro and Rust, each way of writing an inline style fails the rendered rule; in React and Astro each form the scan reads fails it, and comments, JSDoc examples, strings, text, nested objects and component props pass.
- **Test order.** The CSP suite runs in its own vitest project, after every other file, so its parsing and rendering does not slow a timing-bounded test running beside it.
- **No component changed.** Today none of the 144 implementations behind the 67 contracts renders or writes one: 67 `.astro`, 67 `.tsx` and 10 `.rs`.
- **Shared test helpers.** The contract test suites share one loader, `__tests__/contracts/contract-files.ts`, and one React renderer, `render-tsx.ts`.

### Added — `has` and `not` in the contract grammar; `ui/status-badge` 1.1.0 covers all four statuses (2026-10-07, #477)

- **Two new predicates in the contract grammar.**
  - `has "<token>"` matches one whole whitespace-separated class token, where `contains` matches any substring. So `has "line-through"` is not satisfied by `hover:line-through`.
  - `not <predicate>` negates any one predicate, as in `class not contains "line-through"`.
  - `contracts/schema/component-contract.schema.json` and `contracts/README.md` document both. Existing contracts are unchanged.
- **Both runners give every predicate the same verdict.** `contracts/runner.ts` (the Astro and React builds) and `mzizi-rs/contract-eval/` (the Rust builds) had disagreed on malformed operands, so `not` could pass in one and fail in the other.
  - Every operand is quoted, and a predicate takes exactly the operands it names. An unquoted operand (`is a`), an extra one (`is "a" "b"`), a quote left open, or `in` with no quoted operand cannot be evaluated, in either runner.
  - A predicate that cannot be evaluated fails its clause, and `not` of it fails too: it never passes. Before, `class not in foo` passed in `runner.ts`.
  - In `runner.ts` a predicate's verdict is now held / not held / cannot be evaluated, the shape of the Rust evaluator's `Result<bool, String>`, rather than a failure with an optional flag. A root attribute the element does not carry cannot be evaluated in both.
  - `__tests__/contracts/fixtures/predicates.json` is one table of predicates and verdicts, and both runners' tests evaluate every row.
  - `mzizi-avatar-stack.rs`'s inline contract quotes its operand (`max is "4"`). The component is unchanged.
- **`ui/status-badge` 1.1.0.** The contract gains an `alpha` state, so all four statuses are rendered and checked.
  - Each state writes its status out, and has the `rounded-full` and `uppercase` classes.
  - `data-status` is checked in every state.
  - `deprecated` must have `line-through`; `stable`, `beta` and `alpha` must not.
  - A `gaps` note records that the pill shape becomes the radius-control role under #484.
  - `pnpm contracts:sync` wrote the clauses into `status-badge.rs`'s `CONTRACT` and the `mzizi-ui` copy. The Astro, React and Rust builds pass them unchanged.
- **Colour is not asserted yet (#440).** By owner direction (#484), contracts reference token roles and never name a mineral or another colour value, so a brand that switches N1 tokens keeps passing them. The status colour checks #440 asks for wait on the token-roles design.

### Fixed — `openapi.yaml` describes the colour families and ecosystem rows `/v1/brand` serves, and a test keeps it that way (2026-10-07, #480)

The brand schemas in the OpenAPI document that api.mzizi.dev serves at `/openapi` had drifted from the payload. `minerals` was pinned at five items, the heritage and experimental tones were missing, and no text value was described. The result was the #316 failure: a client that couldn't find a text value reached for `darkHex`, an accent.

- **`BrandSystem`** lists and requires `minerals`, `heritage` and `experimental`, with no item counts (the spec's own rule: counts are never hardcoded).
- **A shared `ColorFamily` base** (via `allOf`) holds `name`, `hex`, `lightHex`, `darkHex`, `textLight`, `textDark` and `cssVar`. It feeds three schemas:
  - **`Mineral`** adds `role`, `family` (the shared `MineralFamily` enum), `containerLight` / `containerDark`, `onContainerLight` / `onContainerDark`, `sortOrder`, `origin`, `symbolism` and `usage`;
  - **`HeritageColor`** is new;
  - **`ExperimentalColor`** is new.
- **Colour values** all use one `Hex` schema.
- **Text values:** each colour schema says `lightHex` / `darkHex` are accents. `textLight` / `textDark`, the value of `--color-<name>-text`, are the text values, and they equal the canonical value where that already clears APCA Lc 75.
- **`EcosystemBrand`** gains `displayName`, `accent` and `aliases`, which the API has served since #411 and #449.
- **The `/brand` operation and the Brand tag** describe the 21 colour families and their `-text` values. The "Seven African Minerals" phrasing is retired.
- **The new text fields are optional** in the schema until mzizi-dev/mzizi-api-gateway#74 is in production.
- **Added: `__tests__/openapi-brand-schemas.test.ts`.** It reads the spec from `lib/openapi.generated.ts` (the bytes the gateway serves) with a small reader for the YAML subset the file uses, so no dependency and no lockfile change. The reader is held to the whole document: every referenced schema must be read. It fails if `Mineral`, `HeritageColor`, `ExperimentalColor` or `EcosystemBrand` (through `allOf`) differ from the keys `/v1/brand` serves. Those keys are the token objects' own keys from `palette.generated.ts` and `brand.source.ts`, plus the keys the API adds, minus a listed few it leaves out, each with its reason. It also fails if the spec states a family count.
- `lib/openapi.generated.ts` is regenerated (`pnpm openapi:generate`).

### Fixed — the doctrine calls the system Mzizi, and no longer describes a database as its source (2026-10-07, #479)

Eight `documentation/` doctrine pages, `mzizi-ai-context` and `ui-utils` still called the system "the Nyuchi Design System" (#323). Several of the same pages, and the three AI instruction sets, also described Supabase as the source of truth, the follow-up #474 left (#472). This entry covers both:

- **The name:** `introduction` (its title, description and H1), `contributing`, `changelog-system`, `installation`, `ai-agent-instructions`, `semantic-tokens`, `component-catalogue` and `ubuntu-pillars-and-principles` now say Mzizi. `introduction` keeps one sentence noting the old name. The `mzizi-dx` and `mzizi-icons` descriptions in `registry.json` change the same way.
- **No database:** `introduction`, `contributing`, `changelog-system`, `ai-agent-instructions`, `component-catalogue` and `architecture-overview` describe the registry as it is: files in `mzizi-dev/mzizi-registry`, changed by pull request. That means components in `components/registry/` held to `contracts/`, tokens in `lib/tokens/*.source.ts`, the changelog in `CHANGELOG.md` and `content/changelog/releases.json`, and component version history with the Mzizi console. SQL functions, `components.source_code`, `public.changelog` and the Supabase project ref are gone.
- **The AI instruction sets** (`/v1/ai/instructions`, `mzizi_get_doctrine`): the Claude project, Copilot and MCP prompts point at the live API and the `mzizi_*` MCP tools instead of SQL functions and `styling-*` collections, describe the token source files, and give the skills as `@nyuchi/mzizi-skills` and the public plugin. Touch targets are 56px by default and 48px at minimum, as `brandMeta` says, where the prompts said 48 and 44.
- **`mzizi-ai-context`:** the `.ts` renders what the Rust build does: "# Mzizi Design System", the uncapped node map through N12 in place of the retired four-axis model, and `mzizi-dev/mzizi-registry` and `https://mcp.mzizi.dev/mcp` in place of `nyuchi/mzizi` and the Supabase footer. Both builds' rule 10 takes Shona terms from the Ubuntu doctrine, not "the database". Both builds are held to one committed golden output per case (`__tests__/fixtures/ai-context/`), which `cargo test` and vitest each compare against. The `.ts` exports a `NodeEntry` type matching Rust's. **Breaking:** `EcosystemCounts` loses `totalStable` (TS) and `total_stable` (the `mzizi-docs` crate), and the rendered counts line drops "N stable", because the registry has no per-component status and `/v1/stats` reports no stable count. Installed copies change only when you reinstall.
- **Node set:** the Claude project and MCP prompts list the N12 Skills rung, and the MCP prompt's decision guide covers N11 and N12, so every AI surface names the same nodes. `node-decision-guide` gets `category: architecture`, maps each place to its `components/registry/` directory instead of `component_documents` collections, and points at `/v1/search`, `mzizi_list_components` and `mzizi_get_architecture` instead of SQL and retired tools. The Copilot prompt keeps its icon-size rule, now with the real `mzizi-icons` presets (12/16/20/24/32px, default 20).
- **Registry metadata:** the `mzizi-ai-context` item no longer says it reads `documentation_pages` and `ai_instructions` tables or takes counts from `get_system_counts()`, and `mzizi-dx` no longer says `component_docs` table; the vitest guards both items.
- **Retired vocabulary:** `ubuntu-pillars-and-principles` and `semantic-tokens` say DNA helix and nodes where they said 3D architecture and layers.

### Security — `mzizi-fundi-reporter` files at `mzizi-dev/mzizi-registry`, keeps GitHub tokens out of browsers, and reports failures (2026-10-07, #476)

**Installed copies change only when you reinstall.** The reporter is copied into your project (`lib/mzizi-fundi-reporter.ts`), so run `npx shadcn@latest add https://api.mzizi.dev/v1/ui/mzizi-fundi-reporter` again (after the API re-pins to this release), or update the `mzizi-fundi` crate, to get any of this.

- **Destination.** The reporter filed at the hardcoded `nyuchi/mzizi`, the registry's name before the rename, which worked only through GitHub's rename redirect (#321). It now files at `mzizi-dev/mzizi-registry`, exported as `GITHUB_REPO` and overridable with the new optional `githubRepo`. The Rust build exports the same `GITHUB_REPO` and an `issues_api_url(Option<&str>)` for hosts that file the issue themselves.
- **No GitHub token in the browser. Breaking for client code that passes `githubToken`.** The module is `"use client"`, so a token in its config ships to every visitor. `githubToken` is deprecated in client code: in a browser the reporter warns, ignores it, and sends the report to `fundiEndpoint` (or files nothing, `reason: "token-in-browser"`). Filing straight to GitHub with a token still works where there is no `window` (a server, a Worker, a script). Point browser code at a `fundiEndpoint` that holds the credential.
- **Failures are failures.** `report()` treated any response as success, so a 401, 404 or 5xx came back as `queued: true` with no issue URL. It now returns `queued: false` with a `reason` (`http-error` with the `status`, `network-error`, `invalid-response`, `cooldown`, `no-endpoint`, `token-in-browser`) and never rejects, including when `fetch` or the response body fails.
- **Cooldown.** It started before the request, so one failure blocked retries for five minutes. It now starts only after a report is accepted. It is keyed on component and error type, as the Rust build already was, so a render and a network defect on one component are both filed.
- **Tests.** The Rust contract test, which had pinned the stale value, now reads the `.ts` with comments removed. It holds both builds to the destination, `githubRepo`, the cooldown key and the browser token rule, and catches a wrong slug in any quote style or URL. The new `__tests__/lib/fundi-reporter.test.ts` exercises each path against a stubbed `fetch`. `docs/n8-telemetry.md` and the registry item's docs say the same.

### Fixed — the architecture doctrine describes the stack as it is: Astro by default, Rust, plain TypeScript, React at parity, Python planned (2026-10-07, #474)

The node, rung and strand doctrine that `mzizi_get_architecture` and `/v1/architecture` serve still described the React-and-Svelte era (#472, N10). Rewritten against the repository:

- **N2 primitives:** React is no longer "the verified Mzizi baseline", and Svelte (shadcn-svelte) is gone. Astro is the default build; the Dioxus primitives in `mzizi-ui` ship (they were described as "metadata_only… zero Dioxus primitives wired"); React is kept at parity. The Radix, CVA and `asChild` rules now say which build they apply to.
- **N3 brand, N6 pages, N7 shell:** "Svelte optional", `app/layout.tsx` plus `next-themes` and "Next.js App Router routes" are replaced by the Astro builds, the `mzizi-brand` and `mzizi-shell` crates, and React at parity. The harness is a React context in React and props in Astro and Rust (the Mzizi Roots RFC).
- **N4 safety, N5 resilience:** no wasm-bindgen-to-SvelteKit. N5 describes the target being built in #472: one Rust state machine, `mzizi-resilience`, used natively by Rust hosts, with a plain TypeScript build held to it by shared fixtures, thin Astro shells and React at parity, and Python planned. Chaos and observability belong to N8.
- **N8 assurance, N9 fundi:** `mzizi-assurance` and `mzizi-fundi` ship; `lib/metrics.ts` (which does not exist) and the Supabase REST reads are gone. Telemetry leaves over OTLP; fundi keeps its logs in Cloudflare D1.
- **N1, N10, N11:** the token source is `lib/tokens/palette.source.ts`, not Supabase; doctrine is inlined by `pnpm doctrine:generate`, not `@next/mdx`; the `mzizi-docs` and `mzizi-discovery` crates ship.
- **Swappable strand, the Astro + Vite+ framework, Next.js, mobile-first, ownership and installation:** "SvelteKit the declared migration target" and "Next.js remains at mzizi.dev" are gone; installation shows the Astro, Rust and React install paths.

## [4.8.0] - 2026-10-07

Releases `staging` to `main` as the next minor above v4.7.x ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` move to 4.8.0. The Mzizi Roots crates are unchanged (0.3.0).

### Fixed — `markdown-parse` compiles under `noUncheckedIndexedAccess` (2026-10-07, #468)

`markdown-parse.ts` (installed with `markdown-renderer`) had 80 type errors in a project with `noUncheckedIndexedAccess`, as the Toddle extension is (#460). Every array, string and match index is now checked, with no behaviour change (the 55 shared cases still give the same trees). `tsconfig.consumer-strict.json` type-checks the installable markdown files with that setting, and `pnpm typecheck` runs it. The whitespace set no longer spreads a string, which consumers' `no-misused-spread` lint flags.

## [4.7.0] - 2026-10-07

Releases `staging` to `main` as the next minor above v4.6.x ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` move to 4.7.0, and the Mzizi Roots crates are published at 0.3.0.

### Changed — the Mzizi Roots crates move to 0.3.0 (2026-10-07, #466)

The next minor above `mzizi-rs-v0.2.0`, so `mzizi-ui` 0.3.0 on crates.io carries `markdown-renderer` 1.1.0 (#465): link addresses with a control character, whitespace or credentials are refused, and rich-text lists keep their nesting and start. The crate READMEs and the `mzizi-roots` crate docs install `"0.3"`.

### Security — `markdown-renderer` 1.1.0: links need a host and no credentials; rich-text lists keep their nesting and start (2026-10-07, #465)

Upstreamed from the Toddle extension's flag text, which `markdown-renderer` replaces there (#460).

- **Links:** an address with whitespace or a control character still inside is refused (it is not one address; this closes `<\u0001javascript:…>`, which v4.6.0 kept as a scheme-less address that a browser reads as `javascript:`), and a web address (`http:`, `https:` or scheme-relative `//host`) needs a host and no credentials. `https://bank.example@evil.example` shows one site and goes to another, so it now keeps its words and loses its address, like a refused scheme.
- **Rich text (`from="html"` / `"auto"`):** a list inside a list item stays a nested list (up to 8 deep), where it was joined into the item's line, and `<ol start="n">` keeps its first number.
- `contracts/ui/markdown-renderer` 1.1.0 adds a nested list with a start to the `rich` state and a credentials link to the `xss` state. A scheme-less `\\host` or `/\host` is scheme-relative too (browsers read `\` as `/`), so it gets the same host and credentials check and opens in a new tab. The shared fixture has 55 cases, identical in TypeScript and Rust.

## [4.6.0] - 2026-10-07

Releases `staging` to `main` as the next minor above v4.5.x ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` move to 4.6.0, and the Mzizi Roots crates are published at 0.2.0, so `mzizi-ui` 0.2.0 on crates.io carries `MarkdownRenderer`.

### Changed — the Mzizi Roots crates move to 0.2.0 (2026-10-07, #463)

The next minor above `mzizi-rs-v0.1.0` (nyuchi/.github#80): the workspace version, every internal path dependency and `Cargo.lock` move to 0.2.0, and the crate READMEs and the `mzizi-roots` crate docs install `"0.2"`. On the next release to `main`, `publish-crates.yml` uploads them, so `mzizi-ui` 0.2.0 on crates.io carries `MarkdownRenderer` (#462). `cargo package --workspace` verifies all eleven.

### Security — `markdown-renderer` is safe by construction, in React, Astro and Rust under one contract (2026-10-07, #462)

`markdown-renderer` built an HTML string with regular expressions and injected it with `dangerouslySetInnerHTML`. Each hole found in it was patched (a `javascript:` link, an unescaped table cell), but the design kept an HTML sink fed by untrusted text, which is not acceptable where it shows text written by others on pages that hold personal data (the Toddle extension's student flags). It is rebuilt so that there is no sink to get wrong (#460).

- **A typed tree, then elements.** The new `markdown-parse` (registry:lib, `lib/markdown-parse.ts`) reads Markdown into blocks and inlines; the React build draws them as React elements, the new Astro build (`markdown-renderer.astro`, pure Astro, `@bundu/ui/MarkdownRenderer.astro` from its next pin) as Astro elements, and the new Rust build (`mzizi_ui::MarkdownRenderer`, Mzizi Roots) as Dioxus elements, with its own parser that matches the TypeScript case for case. No build has `dangerouslySetInnerHTML`, `set:html` or `dangerous_inner_html`, and a test fails if one appears.
- **Raw HTML is text.** `<script>`, `<img onerror>` and `<a href>` in the source show as written, in paragraphs and in table cells.
- **Links pass an allow-list.** http, https, mailto, tel and relative addresses; `links="https"` keeps https only. Tabs, newlines and controls are removed first, so `\tjavascript:` is refused like `javascript:`; `data:` and `vbscript:` are refused. A refused link keeps its words and loses its address. http(s) links open in a new tab with `rel="noopener noreferrer"`.
- **Supported:** paragraphs with every line break kept, headings (`headingBase` shifts them under a page's own headings), bulleted and numbered lists nested by indentation (a numbered list keeps its first number), blockquotes, fenced code (its language as `data-language`), code spans, bold, italic, links, rules and GFM tables with alignment.
- **Rich text:** `from="html"` (or `"auto"`) reads an editor's HTML with a small reader of its own (`richTextBlocks`, `rich_text_blocks` in Rust) that builds plain data, never a DOM, and turns it straight into the same tree: nothing in it runs or loads, and the result is the same on a server, in a browser (no hydration mismatch) and in Rust. Text in it is text (Markdown typed into an editor stays as typed), source newlines are spaces and non-breaking spaces stay, marks keep their edges, a `<br>` inside bold, italic or a link splits the mark across lines (a mark inside the same mark adds nothing, so this stays linear), empty marks vanish, and elements nest at most 32 deep.
- **Hostile text stays linear:** each inline parse has a scanning budget that every scan and marker run is charged to, so unmatched markers cannot make rendering quadratic.
- **Theming** reads tokens only: links are `--primary` with a `--ring` focus outline (the old build named `cobalt`); the blockquote rule is `--border`.
- **Breaking** for the React build's output, not its props: a paragraph's lines are now one `<p>` with `<br>`s (each line was its own `<p>`), and the root no longer accepts `children` or `dangerouslySetInnerHTML`. `content` is unchanged. Re-install with `npx shadcn@latest add https://api.mzizi.dev/v1/ui/markdown-renderer` (it now also installs `markdown-parse`).
- `contracts/ui/markdown-renderer` 1.0.0 holds all three builds to the same states, including a hostile one. `__tests__/fixtures/markdown-renderer.cases.json` holds 50 cases (Markdown and rich text) that the TypeScript and Rust suites both run. The shared Rust contract evaluator now decodes numeric character references, which `dioxus-ssr` writes for `<`, `>` and `&`.

### Security — `sharp` 0.35.5 and `@modelcontextprotocol/sdk` 1.31+ through overrides (2026-10-07)

`pnpm audit` (the CI `audit` job) began failing on two new high advisories in dev-only transitive dependencies: `sharp` below 0.35.5 under `astro` (GHSA-wq5f-xc86-pv6w) and `@modelcontextprotocol/sdk` 1.12 to 1.30 under `shadcn` (GHSA-6qxp-vccf-f47h). The `pnpm.overrides` floor for `sharp` moves from `^0.35.4` to `^0.35.5`, and `@modelcontextprotocol/sdk` gets a `^1.31.0` floor. Nothing the registry ships changes: both are build and test tooling.

### Added — `app/brand-mark` 1.1.0: `brand="mukoko"` renders the Mukoko mark (2026-10-06, #459)

`BrandMark` knew only Nyuchi, so a Mukoko app (verify.mukoko.com, the Mukoko dashboards) had no way to show its own logo through the Dashboard Standard. `brand` now also takes `mukoko`, in the `.astro` and the `.tsx`.

- The images are the bundu-ecosystem-icons pair `mukoko-icon-{light,dark}.png` (the honeycomb, as vendored in nyuchi/workspace-tools), scaled to 128px with the same `sips -z 128 128` step that made `nyuchi-mark-*.png` (byte-identical for Nyuchi), never redrawn. They ship as `components/registry/assets/mukoko-icon-{light,dark}.png`, transparent like the Nyuchi pair.
- `assets/mukoko-mark-{light,dark}.png` is not used: it is the design system's 500px tile on an opaque cream or near-black ground, which shows as a square behind the mark in a header.
- The contract adds the `mukoko` and `mukoko-lockup` states and five checks (alt text, the right image in each theme, `data-brand`, the wordmark). The `/v1/astro/app-brand-mark` document now carries four assets.
- `@bundu/ui` picks this up when its registry pin moves past this change (mzizi-dev/packages-npm).

### Added — `AGENTS.md` loads the Mzizi dev skills (2026-10-06)

- **`AGENTS.md` gains "Dev skills, progress reports and the merge gate"**, the canonical rule block from nyuchi/.github#87, after "Track big work in GitHub issues": load the Mzizi dev skills (`digital-hygiene` and `progress-report`), clone only into a directory unique to the agent, run dev work on a 10-minute progress-report loop whose ticks never publish, release, merge or deploy without the owner's approval, and merge only through the merge gate. Docs only: no behaviour changes, and CI is unchanged.

### Added — the shipped `globals.css` carries the container utilities (2026-10-06, #455)

`site-container`, `site-section`, `site-hero` and the Discover pages render through `.container-custom`, `.container-narrow` and `.container-prose`, which lived only in each consuming site's `globals.css`. A repo that copied `mzizi-tokens-globals.css` and installed those components got a full-width div with no gutters. The generator (`scripts/render-globals-css.ts`) now emits them in the generated part of the file.

- `@theme { --container-narrow: 42rem; --container-prose: 48rem; --container-wide: 80rem }`: the widths `@bundu/ui` 0.5.0 renders (`max-w-narrow`, `max-w-3xl`, `max-w-7xl`). `max-w-narrow` and `max-w-wide` are new utilities. Tailwind's `max-w-prose` keeps its 65ch: it is a static utility and wins over the theme key.
- `@utility container-custom`, `container-narrow` and `container-prose`: `@bundu/ui`'s boxes on the spacing ladder (`--space-lg`, then `--space-xl` from `sm`, and `--space-xl-plus` from `lg` for `container-custom`).
- `site/container` 1.0.1 has no gaps left. `site/section` 1.0.1 and `site/hero` 1.0.1 no longer list `.container-custom` as missing.
- A site that defines its own unlayered `.container-*` rules keeps them (unlayered CSS wins); drop the local copy to take the registry's.

## [4.5.0] - 2026-10-06

Releases `staging` to `main` as the next minor above v4.4.5 ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` move to 4.5.0.

### Fixed — `discover/meta-list` 1.1.0 is a valid description list, and hides a row with no value (2026-10-06, #450)

MetaList wrapped each row's `<dt>`/`<dd>` in a second `<div>` beside the icon (`dl > div > div > dt`). HTML allows only one `<div>` between a `<dl>` and its terms, and axe reports `definition-list` and `dlitem` as serious. Found adopting the detail pattern on mukoko-dev/mukoko-circles.

- Each row is now `<div><dt><dd></div>`, with the icon inside the `<dt>`, before the label. This applies to the `.astro` and the `.tsx`.
- A row whose value is empty hides itself (`has-[dd:empty]:hidden`), so a server-filled shell can leave optional facts (place, start date) empty.
- Contract checks: `dl > div > dt` (4), no `dl > div > div`, the icon is in the `<dt>`, and the row-hiding class in the template state.

### Added — `discover/result-grid` 1.1.0: an error state (2026-10-06, #451)

`ResultGrid` knew `ok` and `empty`, so a server-filled shell whose request failed had no block to show. mukoko-dev/super-app-web hid the grid with its own CSS rule and added a separate error message. `state` now also takes `error`, and a new `error` slot holds a `StateMessage kind="error"`. On `error`, the summary, the results, the empty block and "load more" hide, and the error block shows. As with the other states, every block is in the markup and CSS picks one, so a `{{placeholder}}` can set the state. The change is in the `.astro` and `.tsx` builds. The contract adds an `error` state and checks, and has no Rust build.

### Security — override `proxy-addr`, `source-map-js` and `smol-toml` for the 2026-10-06 advisories (2026-10-06, #452)

Three advisories published on 2026-10-06 failed the pre-commit audit, which blocked every commit. `pnpm.overrides` now pins each to its patched release within the same major:

- **`proxy-addr` `^2.0.8`** — GHSA-jqcg-44mw-7w3h (critical), via `shadcn` > `@modelcontextprotocol/sdk` > `express`.
- **`source-map-js` `^1.2.2`** — GHSA-68fv-2mgg-jv7q (high), via `astro` > `magicast`.
- **`smol-toml` `^1.9.0`** (was `^1.7.1`) — GHSA-r4xh-jqrq-34v2 (moderate), via `astro`.

### Changed — Mukoko Circles is tanzanite with a terracotta accent (2026-10-06, #449)

Owner decision, 2026-10-06: circles.mukoko.com is tanzanite primary + terracotta accent. Canon's `circles` row was terracotta primary.

- **`BrandEcosystemEntry.accent`** (optional): a second palette family for `--brand-accent`. Without it `--brand-accent` follows `--primary`, as before.
- **`circles` row:** `mineral: "tanzanite"`, `accent: "terracotta"`, `displayName: "Mukoko Circles"`. `/v1/brand` serves it.
- **`mzizi-tokens-globals.css`:** a `[data-brand="circles"]` block sets `--primary` (tanzanite) and `--brand-accent` (terracotta).
- **Mini-app accent table** (`lib/tokens` `brandOverrides.circles`): tanzanite, following canon.
- @bundu/ui's `brand-circles.css` follows in mzizi-dev/packages-npm#46.

### Fixed — `text-body-sm` is defined in `mzizi-tokens-globals.css` (2026-10-06, #448)

The registry's components use `text-body-sm` for the 14px body size (116 uses: `discover-card`, `discover-search`, `discover-category-chip`, `discover-hero`, `site-breadcrumb`, the n6 page and n7 shell components), and `@bundu/ui` / `@nyuchi/ui` 0.3.0 ship it in `styles/theme.css` and `tailwind-preset.mjs`, but the stylesheet the registry serves defined only `--text-small`. A repo that copied it and installed those components got no rule for `text-body-sm`, so the text rendered at 16px (mukoko-dev/mukoko-events `/discover`). The `@theme` block now carries `--text-body-sm: var(--fs-small)`, an alias of the existing 14px size, not a new one; `--text-small` stays. `__tests__/tokens-type-utilities.test.ts` fails when any `text-<size>` a registry component uses has no `--text-<size>` in the stylesheet.

## [4.4.0] - 2026-10-05

Releases `staging` to `main` as the next minor above v4.3.3 ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` move to 4.4.0.

### Added — four Dashboard Standard deltas from the Nyuchi console: form-field controls, multipart forms, thinned bar-chart labels, status pills (2026-10-05, #443)

The Nyuchi console (nyuchi/nyuchi-platform `console/web`) carried these in local copies of `FormField`, `FormLayout`, `BarChart` and `DataTable`; they now live in the contracts and every build, so the console can use `@bundu/ui` as it is. Related: mzizi-dev/packages-npm#40.

- **`app/form-field` 1.1.0.** The control can be a textarea (`as="textarea"`, `rows`, default 5) or a native select (`as="select"`, `options: { value, label }[]`, `emptyOption`), with the same id, name, required, aria-describedby and aria-invalid wiring and app density as the input. `type` adds `number`, `date` and `file`; `accept` and `multiple` (file; a file input never carries a value), `min` / `max` / `step` (number and date), `inputmode` adds `numeric` and `decimal`. `wide` spans both of FormLayout's columns (`@xl:col-span-2`). A read-only select is disabled. New states: `textarea`, `select`, `select-readonly`, `file`, `number`, and density rows for the select (36/48px) and the textarea (an 80/96px floor).
- **`app/form-layout` 1.1.0.** `enctype?: "multipart/form-data"` on the form, for a file field; state `upload`.
- **`app/bar-chart` 1.1.0.** Axis labels in the `columns` layout never crowd: at most 6 from `sm` up, and below `sm` only the first, the middle (from 5 points) and the last; always the first and the last, never one crowding the last. The label row is `data-axis`. New state `long` (12 points: 3 labels on a phone, 6 from `sm`). The SVG bars and `locale` are unchanged.
- **`app/data-table` 1.1.0.** A cell's `tone` (`neutral`, `success`, `warning`, `info`, `accent`, `premium`) renders a status pill (`data-slot="status"`, `data-tone`) in the mineral container colours, declared as the contract's status colours (malachite, gold, cobalt, terracotta, tanzanite). `badge` keeps the registry badge's variants; `tone` wins over `badge`. New state `status`.
- **`ui-variants`:** `appTextareaClasses`, `appFileInputClasses`, `STATUS_TONES` / `StatusTone` and `statusToneClasses(tone)`.

### Changed — Astro is the default web UI and every other build is the same component; `ui/toaster` in React (2026-10-05, #442)

Owner, 2026-10-05: "Astro is our default web ui but other may not use Astro". Tracking: #427.

- **The rule** is now in AGENTS.md, CONTRIBUTING and `contracts/README.md`. A component's Astro build is its default build. Where builds disagree, the Astro design is the contract unless the owner decides otherwise. React and Rust builds must be the same component, complete, for consumers that do not use Astro.
- **`ui/toaster` 1.1.0: `toaster.tsx` now renders the Astro toaster's markup.** It is a polite `role="status"` live region (`#toaster`, `data-duration`). It exports `toast(message, kind?)`, which does what `toaster.astro`'s inline `window.toast` does, and it sets `window.toast` once mounted. The contract names it as a `contract`-identity build, and `__tests__/components/toaster.test.tsx` covers `toast()`.
  - **Breaking** for React users of the old Radix toaster, which rendered the `useToast` queue. The `toaster` item no longer depends on `toast` and `use-toast`. Those primitives, and `sonner`, are unchanged for apps that want a hook-driven toast. For a message a reader must not miss, use `app-toast`, which has no timeout.

### Changed — `ui/native-select` and `ui/segmented-control` are one component in every build (2026-10-05, #441)

Owner decision, 2026-10-05: per component, so that each primitive has one design. Tracking: #427.

- **`ui/native-select` 2.0.0 follows the registry's React markup.** The wrapper is `native-select-wrapper` (with `data-portal` and `data-size`), the `<select>` is `native-select` and the chevron is `native-select-icon`.
  - `native-select.tsx` gains an `options` prop (`[value, label]` pairs) beside <option> children. `name` defaults to `id`. A `value` with no `onChange` marks the selected option instead of making the field controlled.
  - `native-select.astro` now renders the same markup and takes `size`.
  - **Breaking** for CSS or scripts that targeted the Astro build's old root, `[data-slot="native-select"]` on the wrapper: that slot is now the `<select>` itself.
- **`ui/segmented-control` 1.1.0: the no-JS design wins.** `segmented-control.tsx` is now a server component with the same markup as the Astro build: a `<fieldset>` and `<legend>` with native radios. Its props are `name`, `legend`, `options`, `value`, `hideLegend`, `size` and `className`.
  - **Breaking** for React users. `SegmentedControlItem`, `value`/`onValueChange`/`ariaLabel`, the `lg` size and the `segmentedControlVariants`/`segmentVariants` exports are removed. The registry item drops `class-variance-authority` and is no longer marked ALPHA.
- Both contracts now name a `contract`-identity `.tsx`, evaluated by `tsx-contracts.test.tsx`.

### Changed — `ui/safe-area-frame`, `ui/alert` and `ui/skeleton` are held in full by every build (2026-10-05, #439)

Follow-up to #428. Tracking: #427.

- **`safe-area-frame.tsx` and `safe-area-frame.rs` render SVG geometry, like `safe-area-frame.astro`.** The thumbnail is now an `<svg>` (`width`/`height`/`viewBox`), and its canvas is a nested `<svg>` whose bands are `<rect>`s in a 100×100 space, instead of `<span>`s sized by inline `style` attributes. A page can keep `style-src 'self'`. The data-slots, the `data-band` values and `safeAreaBands` / `safe_area_bands` are unchanged. **Breaking** for CSS that targeted the old `<span>` markup: the outer element is now `svg.block.shrink-0`, not `span.grid`. The React props are now `<svg>` attributes, not `<span>` attributes. In Rust, the public class constants changed to match: `FRAME`, `CANVAS`, `BAND_Y` and `BAND_X` now hold SVG classes, and `CANVAS_FILL` and `OUTLINE` are new.
- **New: `alert.rs` and `skeleton.rs`** in `mzizi-ui` (`Alert`, `AlertTitle`, `AlertDescription`, `AlertAction`, `AlertVariant`, `alert_variants`; `Skeleton`, `skeleton_variants`). They are the Rust builds of `ui/alert` and `ui/skeleton`.
- These three contracts now name a `contract`-identity `.tsx` and `.rs`. `mzizi_ui::CONTRACTS` lists alert, safe-area-frame and skeleton, and `tests/contracts_json.rs` renders and evaluates them.
- **The Rust contract evaluator** (`mzizi-rs/contract-eval/`) now understands child (`>`) and descendant (space) combinators in check selectors, as the TypeScript runner already does.

### Changed — registry primitives get their own `ui/` contracts; the Dashboard Standard builds become `app-*` (2026-10-05, #428)

Owner request, 2026-10-05: "Give registry primitives their own ui/ contracts". Tracking: #427.

- **Added: `ui/button`, `ui/card`, `ui/input`, `ui/label`, `ui/alert` and `ui/skeleton`.** Each registry primitive now has a contract of its own, held in full (`identity: "contract"`) by every build: a new pure-Astro `<name>.astro` with the registry classes (the pill button and input, 56px/48px targets, the 14px card), `<name>.tsx`, and `<name>.rs` for button, card, input and label (rendered by `mzizi-ui`'s `tests/contracts_json.rs`; their `CONTRACT` consts are written by `pnpm contracts:sync`, and `mzizi_ui::CONTRACTS` lists them). `label.astro` ships the one enhancement Radix's Label adds: a double-click does not select its text.
- **Changed: the Dashboard Standard builds are `app-*`.** The `.astro` files that implemented `app/button`, `app/card`, `app/input`, `app/label`, `app/alert` and `app/skeleton` are renamed `app-<name>.astro` (the `app-*` patterns import them by the new names), and each gains a React build, `app-<name>.tsx`, that keeps the whole app contract; the old `slot`/`slot+role` link from those contracts to the registry `.tsx`/`.rs` becomes `related`. New registry items `app-button`, `app-card`, `app-input`, `app-label` and `app-alert` (`npx shadcn add https://api.mzizi.dev/v1/ui/app-<name>`) join `app-skeleton`. **Breaking** for anyone importing `components/registry/n2-primitives/{button,card,input,label,alert,skeleton}.astro` directly: those paths are now the registry primitives; the app builds are `app-<name>.astro`. `app/badge` is unchanged: its builds already follow the registry badge.
- **Fixed: this file's intro.** The #428 entry below had been spliced into the format paragraph; it is back under Unreleased.

### Changed — one contract per component, whatever the language; `ui/status-badge` in every format (2026-10-05, #428)

Owner decision, 2026-10-05: "a contract should be added for components no matter the language, a single contract per component". Tracking: #427.

- **`ui/status-badge`, a contract for StatusBadge.** Its four statuses are tinted with the Seven Minerals: stable is malachite, beta cobalt, alpha gold, and deprecated terracotta, struck through. It is held in full (`identity: "contract"`) by:
  - a new `status-badge.astro` (`@bundu/ui/StatusBadge.astro`), rendered in every state by `__tests__/astro`;
  - `status-badge.tsx`, by `__tests__/contracts/tsx-contracts.test.tsx`;
  - `status-badge.rs`, by `mzizi-ui`'s new `tests/contracts_json.rs`.
- **Rust builds are evaluated against the whole contract.** `tests/contracts_json.rs` renders every contract state of each `contract`-identity `.rs` with `dioxus-ssr` and evaluates every clause, check and density row, through the shared evaluator in `mzizi-rs/contract-eval/`. The evaluator gains `when <state> <attribute>`, `uses <slot>`, and a CSS-selector subset for checks and density.
- **`pnpm contracts:sync` / `contracts:sync:check`:** a `contract`-identity `.rs`'s `pub const CONTRACT` is written from its contract file. It is a copy, never authored by hand, and a new CI step fails on drift.
- **Fixed — `status-badge.tsx` defaults `status` to `stable`,** as the contract and the other builds do. Rendered with no props, it used to carry no `data-status` and no label.
- **AGENTS.md, CONTRIBUTING and `contracts/README.md`:** "contract first" for every new component or format, and local checks with Vite+ (`vp run test`, `vp run ci:check`).

## [4.3.0] - 2026-10-05

Releases `staging` to `main` as the next minor above v4.2.1 ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)). `package.json`, `README.md` and `content/changelog/releases.json` move to 4.3.0.

### Fixed — the v4.2.0 release and the pre-1.0 Doctrine 4.2.0 no longer share a version, and CI fails on a duplicate (2026-10-05, #435)

- **The pre-1.0 Doctrine 4.2.0 record is keyed `4.2.0+doctrine`** in `content/changelog/releases.json`. Its `major`, `minor`, `patch`, `line` and content are unchanged; the `+doctrine` build metadata only gives it its own key. `/api/v1/changelog/4.2.0` (and api.mzizi.dev's `/v1/changelog/4.2.0`) now answers the v4.2.0 release alone, and `/v1/changelog/4.2.0+doctrine` the doctrine record. v4.2.0 is the canonical holder of the number: it is the git tag and `package.json`'s version.
- **`pnpm changelog:generate:check` fails when a version names more than one release**, unless every entry is in the closed pre-1.0 line (the eight historical versions with separate changesets, such as 4.0.31). The check now runs in CI with the other generated-artifact checks; until now it ran only under `pnpm check`.

## [4.2.0] - 2026-10-05

The first release of `staging` to `main` under the org versioning policy ([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)): the next minor above the highest tag (v4.1.16). The code version moves from 1.0.0 to 4.2.0 in `package.json`, `README.md` and `content/changelog/releases.json`; the pre-1.0 doctrine record also numbered 4.2.0 is a different release, keyed `4.2.0+doctrine` since #435. Everything below, back to 1.0.0, ships in it.

### Changed — Open in Mukoko covers every Mukoko service, and its examples use the canonical link (2026-10-05, #432)

- **`discover/open-in-app` 1.2.0 and `discover/detail-actions` 1.1.0:** `service` also takes `places` (Mukoko Kweli), `lingo` and `profile` (a handle, without the `@`), matching the resolver's link table in mukoko-dev/super-app-web (`crates/links`). `MUKOKO_SERVICES` in `discover-open-link.ts` gains the three.
- **The `outline` example** is the canonical `https://mukoko.com/open/news/123`, not the retired `news.mukoko.com/open/article/123`.
- **The behaviour text** says what the resolver does now: a desktop browser or a crawler is redirected to the item's public page; a phone gets "Open in the Mukoko app" or "Continue on the web".

### Changed — the Roots RFC makes pure `.astro` a first-class implementation (2026-10-05, #431)

- **`docs/roots/RFC-roots.md` §2.5, amended** (owner decision, 2026-10-05). It is now "The four formats and the frontend paths": a component is one registry name with one contract in `contracts/` and up to four sibling implementations, `.rs`, `.astro`, `.tsx` and `.mz`, all held to that contract by `contracts/runner.ts`. It sets the rules every `.astro` keeps (no framework and so no React layer under Astro, no client JavaScript unless the contract allows one script, no inline styles, which the runner enforces, flat imports), names the registry as the single source that `mzizi-dev/packages-npm` builds `@bundu/ui` and `@bundu/server` from behind its drift check, and documents the Astro target: `/v1/astro/{name}`, `mzizi add --target astro` and the MCP `astro` block. An Astro app now has three paths (a pure `.astro`, Roots as static HTML, a Roots island) instead of two. The original §2.5 is kept as Appendix B. No `.mz` file is touched.

### Added — every component in every format here: the Astro target, React builds of every contract, the Discover detail pattern and Open in Mukoko (2026-10-05, #430)

Owner decision, 2026-10-04: this registry is the single source of every component in every format (`.tsx`, `.rs`, `.astro`, and `.mz` as it lands). Tracking: #397 (the Astro target) and #429 (the detail pattern).

- **Added: `.astro` implementations.** The 54 Astro components `@bundu/ui` hand-authored in `mzizi-dev/packages-npm` (the Dashboard Standard's `src/app/*`, the Discover Standard's `src/discover/*`, the primitives and the marketing-site components) now live here, beside each component's `.tsx`: `app-*` (N6/N7, `app-brand-mark` in N3), `discover-*`, `site-*`, and `button`, `badge`, `card`, `alert`, `input`, `label`, `skeleton` beside their existing `.tsx`/`.rs`. With them come the framework-free modules they use (`ui-utils`, `ui-variants`, `app-nav`, `site-icons`, `site-breadcrumbs`), `@bundu/server`'s helpers as `n4-safety/server-*.ts` (the TypeScript mirror of `mzizi-roots-server`), and the Nyuchi brand-mark pair in `components/registry/assets/`. `site-hero` now composes a pure-Astro `site-cta-button` instead of a React button, so no `.astro` has React under it.
- **Added: React (`.tsx`) builds of every contract.** The 24 Dashboard Standard patterns and shell components, the 11 Discover components and the 8 site components each have a `.tsx` that keeps the whole contract (`identity: "contract"`), so Next.js apps adopt the same design through the registry (`mzizi add <name> --target tsx` or `npx shadcn add https://api.mzizi.dev/v1/ui/<name>`).
- **Added: the Discover detail pattern** (`discover/detail-hero`, `breadcrumb`, `meta-list`, `detail-actions`, `related-rail`), each a contract, an `.astro` and a `.tsx`, for the page of one item reached from a discover page.
- **Changed: Open in Mukoko** (`discover/open-in-app` 1.1.0). New `service` and `id` props build the canonical universal link `https://mukoko.com/open/<service>/<id>` (`discover-open-link.ts`, `openInMukokoUrl`); `href` stays as an explicit override.
- **Added: the `site/` contract family** (8 contracts), so every component has a contract. `site-breadcrumb` and `site-social-icon` gain a root `data-slot`.
- **Added: the `ui/` contract family** (4 contracts) for the Astro ports of existing registry primitives that `@bundu/ui` 0.3.0 added: `native-select`, `segmented-control`, `toaster` and `safe-area-frame` (`.astro` beside their `.tsx`, with the `safe-area` geometry module). `safe-area-frame.astro` now draws its box, canvas and bands as SVG geometry instead of inline `style` attributes, so it keeps the no-inline-style rule; its `.tsx` and `.rs` share only the slot until they follow.
- **Added: contracts test every format.** `__tests__/astro/contracts.test.ts` (`pnpm test:astro`, run by `pnpm test`) renders every `.astro` in every state; `__tests__/contracts/tsx-contracts.test.tsx` holds every `contract`-identity `.tsx` to the whole contract with the same runner, now canonical here as `contracts/runner.ts` (it lower-cases attribute names as a browser does). The schema gains `implementations.astro.registry` and the `contract` identity; `index.json` gains `astro`.
- **Added: `lib/astro.ts`**, the reader `mzizi-api-gateway` bundles for `GET /v1/astro/{name}` (documented in `openapi.yaml`): the `.astro` (or framework-free `.ts`), its flat imports as `/v1/astro/` registry dependencies, its npm dependencies, and its brand assets as base64 files (`lib/registry-assets.generated.json`). `pnpm registry:validate` rejects a framework import in an `.astro` or a flat import that does not resolve.
- **Changed:** registry `.astro` and framework-free `.ts` files import each other flat (`./button.astro`, `./ui-utils`), as installed; `vitest.astro.config.ts`, the default vitest config and tsconfig's `rootDirs` resolve them. `astro`, `css-select`, `domhandler`, `domutils` and `htmlparser2` are new devDependencies.

### Fixed — CONTRIBUTING no longer says to curl a local server (2026-10-04, #426)

The "Verify" step for a new component ran `curl http://localhost:11736/api/v1/ui/my-component`, but the app and its `/api/*` handlers were removed on 2026-10-02 and nothing listens there.

- **`CONTRIBUTING.md`**: the step now runs `pnpm registry:validate && pnpm registry:verify`, then `pnpm build && git status --porcelain` (every generator in write mode; commit what it writes). Once the change is on `main` and mzizi-api-gateway's registry pin reaches it, `https://api.mzizi.dev/v1/ui/my-component` serves it.
- **`.github/pull_request_template.md`**: the "API verified" checkbox that curled the same local URL is replaced by the same `pnpm build` check.

### Added — a push to `main` tells the registry pin bots at once (2026-10-04, #425)

The registry pin bots (`registry-pin-bump.yml` in mzizi-api-gateway and agent-tools) only ran on their hourly schedule, and GitHub delays and drops scheduled runs: on 2026-10-04 they ran 2–3 hours apart, so api.mzizi.dev and mcp.mzizi.dev served a registry hours behind `main`.

- **`.github/workflows/notify-pin-bots.yml`**: on every push to `main` (and by hand), it sends a `repository_dispatch` of type `registry-main-moved` to mzizi-dev/mzizi-api-gateway and agent-tools with `RELEASE_BUMP_TOKEN`, carrying the pushed SHA. It checks out and runs no code. A send that fails, or a missing token, only warns: the hourly run stays the backstop.
- It does nothing until each bot also triggers on `repository_dispatch`, which lands in those repositories separately.

### Fixed — `wallet-card` and `mzizi-create-listing` take their colours from N1, and CI runs `lint:colors` (2026-10-04)

`pnpm lint:colors` failed on `main` for nine raw palette hexes, and no CI job ran it (#423).

- **`wallet-card`**: each token type's card is its mineral (MIT tanzanite, MXT malachite, NST cobalt, NHC gold), filled from `var(--color-<mineral>)` to `var(--color-<mineral>-on-container)` with `text-<mineral>-container` text, in place of four fixed hex gradients under `text-white`. The card now follows the theme: a deep fill with pale text in light mode and a bright fill with deep text in dark mode, where white text on the old bright end (`#FFD740`, `#64FFDA`) was barely legible.
- **`mzizi-create-listing`**: the terracotta cover theme ends on `var(--color-terracotta)` instead of a raw `#A0522D`, and the gold and terracotta swatch comments, which were swapped, name the right mineral.
- **CI**: the `Lint` job runs `pnpm lint:colors` after ESLint, so a hardcoded palette hex fails a pull request instead of waiting for someone to run `pnpm check`.

### Added — `status-badge` in three builds (React, Mzizi Roots, the Mzizi language), and a CI gate for `.mz` components (2026-10-04, #418)

Owner decision, 2026-10-04: StatusBadge comes back as a registry component, built in Rust and in the Mzizi language. Components gain Rust and `.mz` builds beside their TypeScript, and the TypeScript stays for now.

- **`status-badge`** (N2): a pill-shaped lifecycle label, tinted with one of the Seven Minerals at 10% behind the mineral itself. `stable` is malachite, `beta` is cobalt, `alpha` is gold, and `deprecated` is terracotta, struck through. It ships in three builds that share one contract:
  - `status-badge.tsx` (React, built on `Badge`; `npx shadcn@latest add https://api.mzizi.dev/v1/ui/status-badge`);
  - `status-badge.rs` (Mzizi Roots, exported from `mzizi-ui` as `StatusBadge` with a `CONTRACT`);
  - `status-badge.mz` (the Mzizi language).
    `beta` is new; the removed app-only component had three statuses.
- **`.mz` files sit beside `.tsx` and `.rs`** in the registry. There are twelve. Eight are the N2 primitives already written and verified in mzizi-dev/mzizi `primitives/`: `button`, `badge`, `card`, `avatar`, `input`, `separator`, `spinner` and `alert`. They are copied beside their siblings unchanged. The other four, `status-badge`, `label`, `progress` and `chart`, are written here. `lib/registry.generated.ts` and `lib/registry-source.generated.json` list every one. **`pnpm mz:check`** (`scripts/check-mz.mjs`) runs `mz check` and `mz contract` on every one. A new **Mzizi components** CI job builds `mz` from mzizi-dev/mzizi at the commit in `scripts/mz-pin`. Any error or warning fails the job.
- **`mzizi-ui` now evaluates `CONTRACT` clauses** against `dioxus-ssr` markup, as `mzizi-brand` does, and exports `CONTRACTS`. The evaluator moved out of `mzizi-brand`'s test file into `mzizi-rs/contract-eval/contract_eval.rs`, shared by both suites, so there is no second copy.

### Added — the mzizi design system in `design-system/`, and a registry `assets/` directory with the official marks (2026-10-04, #418)

Owner decisions, 2026-10-04:

- The official marks are the mzizi seven-node network, the bundu ring, the nyuchi bee and the mukoko seven-mineral honeycomb, each in a light and a dark version.
- **mzizi is not gold.** Its mark is drawn in hematite, mzizi's ecosystem mineral. The first supplied version used nyuchi's gold.
- The repo is the source of the design system. The Design System artifact is published from `design-system/`.

The copper crosshair disc that used to ship as `public/icons/mzizi-icon.*` was not mzizi's mark. Tracking: #417.

- **`components/registry/assets/`**: a brand-asset directory beside the node directories, holding the marks for mzizi, bundu, nyuchi and mukoko. Its items list under N3 (brand) in `lib/registry.ts` and the node map, so `ui.mzizi.dev` serves them.
  - **`mzizi-mark-light` and `mzizi-mark-dark` are new installable items**: vector SVG masters in hematite (`#546e7a` light, `#90a4ae` dark), redrawn from the supplied geometry, with PNG renders beside them. Install one with `npx shadcn@latest add https://api.mzizi.dev/v1/ui/mzizi-mark-light`.
  - The bundu, nyuchi and mukoko marks are raster PNGs. They are listed but not installable until vector masters exist, and `registry:validate` says so.
  - `generate-registry-source` skips binary files, and `generate-file-paths`, `validate-registry` and `lib/registry.ts` rank a vector asset above its raster sibling.
- **`design-system/`**: the design system, mirroring the artifact's files one to one.
  - `design-system.json` is the artifact's index.
  - `README.md` is the brand book: voice and casing, surfaces, ink and accent, the ecosystem minerals (Mukoko Events, kweli, Nyuchi Learning, news and weather included), the 21 colour families, type, shape, spacing, states, accessibility and iconography.
  - `assets/<Group>/README.md` holds the mark notes.
  - `components/` holds static renditions of the Button, Input, Badge, Card, Switch, Checkbox and Tabs primitives, plus the cover.
  - `PUBLISHING.md` says how it stays current and how it is published.
- **`design-system/tokens.json`**: 104 colour tokens with light and dark values, plus type, spacing, radius, size and aspect tokens. It is generated by `pnpm design-system:generate` from `styles/globals.css`, `lib/tokens/palette.source.ts` and `lib/tokens/brand.source.ts`. `pnpm design-system:generate:check` gates it in CI and in `pnpm check`.
- **`__tests__/design-system.test.ts`** fails if any of these happens:
  - the flagged low-contrast colours (copper, sunset and kalahari in light; sodalite in dark) stop matching the palette;
  - an on-container pair drops below 7:1;
  - a colour alias dangles;
  - a mark is missing;
  - the mzizi mark is drawn in anything but hematite;
  - a component rendition names a source file that no longer exists.

### Added — `safe-area-frame`, `preview-canvas`, `preset-picker` and `mzizi-email-preview` (2026-10-04, #398)

- **Four components from nyuchi-tools** (`nyuchi/workspace-tools`), contributed because the registry had no equivalent. `safe-area-frame` (N2) draws a canvas shape at thumbnail size with its platform-UI bands shaded, in React and as a Mzizi Roots component in `mzizi-ui` (`SafeAreaFrame`, `safe_area_bands`) — one geometry, held together by the contract suite. `preview-canvas` (N2) is a single-image stage with Fit or scaled zoom and a busy state; `preset-picker` (N2) picks output sizes on `safe-area-frame`, keeping "active" and "included" apart; `mzizi-email-preview` (N3) shows email HTML in a sandboxed frame on an always-light body. Tests in `__tests__/components/` and `mzizi-rs/crates/mzizi-ui/tests/contract.rs`.

### Added — `mzizi-activitypub`, the shared ActivityPub crate (2026-10-04)

Owner decision Q5, 2026-10-04 (mukoko-dev/kweli#171; nyuchi/api-gateway `docs/architecture/activitypub.md`): the ActivityPub code circles.mukoko.com and kweli.mukoko.com each carried is one Mzizi server crate, used by both Workers.

- **New crate `mzizi-activitypub`** (`mzizi-rs/crates/mzizi-activitypub`), N11 discovery on the fediverse. Sans-IO functions returning `serde_json::Value`: the `@context` (`context`, `with_context`, `without_context`), content negotiation (`wants_activity_json`), `escape_html`, `text_to_html`, `encode`, `property_value`, WebFinger (`webfinger_user`, `jrd`, `self_link`, `profile_page_link`), `host_meta`, `nodeinfo_links`, `nodeinfo(&NodeInfo)`, and outboxes (`ordered_collection`, `ordered_collection_page`, `page_id`, `public_activity`). Builds for `wasm32-unknown-unknown`. Extracted from mukoko-dev/mukoko-circles `worker/src/ap.rs`; actors stay the host's.
- **Authored in the crate**, not under `components/registry/`: it has no TypeScript sibling and no UI, like the umbrella crates.
- **`mzizi-roots-server` gains an opt-in `activitypub` feature** re-exporting it as `mzizi_roots_server::activitypub`. Not a default feature, because it brings `serde_json` and `url`.
- `publish-crates.yml` publishes it, before the umbrellas. Its first crates.io release is 0.1.0 at the workspace version.
- Phase 2 of the design (HTTP signatures, the inbox, delivery) is built here next.

### Changed — every contract's `since` is `@bundu/ui` 0.3.0 (2026-10-04)

Owner decision, 2026-10-04: versions bumped but never published are reset to the org versioning policy, so the next `@bundu/ui` release is 0.3.0, one minor above 0.2.0 on npm, and it carries everything the unpublished 0.3.0, 0.4.x and 0.5.0 entries described. The `implementations.astro.since` of the ten `app/` contracts that said 0.4.0 and the eleven `discover/` contracts that said 0.5.0 now say 0.3.0. Contract versions are unchanged.

### Added — the Mzizi Discover Standard: a contract for each of the 11 Discover components (2026-10-04, #415)

Owner decision, 2026-10-04: the discover pages of news, events, circles and weather must be identical, so they move into the Mukoko super-app on the web unchanged. Tracking: #413.

- **`contracts/discover/`, a second contract family**: DiscoverShell, DiscoverMeta, DiscoverHero, DiscoverSearch, CategoryChips, CategoryChip, DiscoverSection, ResultGrid, DiscoverCard (one contract, variants `article`, `event`, `circle`, `place`), LoadMore and OpenInApp. Each is built in `@bundu/ui` (`src/discover/*.astro`, mzizi-dev/packages-npm) and evaluated there in every state. Where a server fills a prebuilt shell (circles.mukoko.com's Rust Worker), each contract has a `template` state with `{{placeholders}}`.
- **`app/filter-bar` 1.1.0**: a `search` prop (`false` renders only the selects), `searchLabel` and `q` become optional, and a select whose value is `""` is no longer an active filter.
- **`app/app-shell` 1.1.0**: the accent is `data-accent` plus the shell's stylesheet, not an inline `style`. **`app/bar-chart` 1.0.1**: bars are SVG geometry, not inline styles. The Astro runner now fails any inline `style` attribute, so a CSP needs no `style-src-attr 'unsafe-inline'`.
- **`__tests__/contracts`** reads every family (`FAMILIES`) and fails on a directory under `contracts/` it does not read.
- **CONTRIBUTING.md and AGENTS.md: upstream first.** A new or altered component goes upstream to Mzizi immediately; a local copy lives only as `TODO(mzizi)` with an open upstream PR.

### Changed — releases follow the org versioning policy (2026-10-04, #412)

`release.yml` and `publish-crates.yml` check the version with the shared `next-version` action (nyuchi/.github, pinned) before tagging or uploading. A release to `main` must be the next minor above the highest tag (the registry: 4.2.0, above v4.1.8; the crates: 0.2.0, above mzizi-rs-v0.1.0). A major is only released by hand, with `bump: major` on a manual run. The new `staging-version.yml` tags each merge into `staging` as the next patch. CONTRIBUTING.md § Versioning describes the policy.

### Changed — the nhimbe brand is retired: canon's events row is Mukoko Events, at events.mukoko.com (2026-10-04, #411)

Owner decisions, 2026-10-04 ([mukoko-dev/nhimbe#155](https://github.com/mukoko-dev/nhimbe/issues/155)): the events platform is **Mukoko Events**, at `https://events.mukoko.com`. The name "nhimbe" is retired as a brand, and the mineral stays **malachite**.

- **Canon's `ecosystem` table (`lib/tokens/brand.source.ts`, served as `/v1/brand` → `.ecosystem`) replaces the `nhimbe` row with `events`.** The new row has display name "Mukoko Events", role "Events & gatherings", mineral malachite and url events.mukoko.com, in the same `sortOrder` slot. `BrandEcosystemEntry` gains two optional fields. `displayName` is the product name where it differs from the wordmark. `aliases` lists deprecated names that still resolve to the row. The `events` row carries `aliases: ["nhimbe"]`. A new export, `ecosystemAliases`, maps each alias to its row, and `resolveEcosystemName()` resolves a name through it. No other row changes.
- **`nhimbe` is a documented deprecated alias, so nothing breaks.** `brandOverrides` (in `lib/tokens/index.ts` and the `mzizi-tokens-typescript` registry item) gains `events` and keeps `nhimbe` with the same malachite accent, marked `@deprecated`, and `BrandId` gains `"events"`. `mzizi-tokens-globals.css`'s brand block is now `[data-brand="events"], [data-brand="nhimbe"]`: the selector list is built from canon's `aliases` by `BRAND_ALIASES` in `scripts/render-globals-css.ts`, so `data-brand="nhimbe"` keeps resolving. `brandIndustryCategories.mukoko.events.products` now reads `["Mukoko Events"]`.
- **Copy:** the `app-switcher` entry is now `events`. The `mzizi-footer` (React and Dioxus) Platform link is "Mukoko Events" at `/events`. `sidebar-15` and `sidebar-16` show a "Mukoko Events" workspace in malachite; they said tanzanite, which was never this brand's mineral. Item `useCases` say `events` instead of `nhimbe`, and descriptions say "Mukoko Events". The README ecosystem table now lists events.mukoko.com. The wordmark lists in CONTRIBUTING, the PR template and the brand guidelines drop nhimbe. Doctrine reads "Mukoko Events gatherings".
- **Not changed:** the word _nhimbe_ where it names the Shona practice of communal work, as in sample data ("a working nhimbe") and history. `plugin/skills/` is copied from `@nyuchi/mzizi-skills`, so its ecosystem table follows when that package is bumped.
- **New tests** in `__tests__/tokens-brand-blocks.test.ts` pin the `events` row, the alias, and the `nhimbe` brand block and accent that still resolve. They also check that no alias shadows a live canon row.

### Changed — releases tag themselves with RELEASE_BUMP_TOKEN, and the crates get a tag and release (2026-10-04)

- `release.yml` creates the `v<package.json version>` tag and release with the `RELEASE_BUMP_TOKEN` org secret instead of `GITHUB_TOKEN`, so a workflow listening for the tag or the release can start (GitHub starts none from `GITHUB_TOKEN`).
- `publish-crates.yml` now tags each crates version it publishes as `mzizi-rs-vX.Y.Z` and creates a GitHub release linking every crate on crates.io, once all of them are there. If the tag already exists, the step does nothing; a dry run skips it. Tracking: mzizi-dev/packages-npm#25.

### Changed — Kweli is malachite, Nyuchi Learning is gold, and news and weather join canon (2026-10-04, #409)

Owner decisions, 2026-10-04 (#404):

- **Canon's `ecosystem` table (`lib/tokens/brand.source.ts`, served as `/v1/brand` → `.ecosystem`) gains four rows:** `kweli` (malachite; kweli.mukoko.com, trust and verification, "Truth" in Swahili), `learning` (gold; Nyuchi Learning, learning.nyuchi.com), `news` (cobalt) and `weather` (cobalt). Kweli had no canon row and borrowed Mukoko's tanzanite. News and weather were cobalt only in the mini-app accent table, so `@bundu/ui` overlays had to read that table; they now come from canon.
- **Nyuchi Learning / education is gold, not cobalt.** `brandIndustryCategories.nyuchi.education` said cobalt, which contradicted the rule that every Nyuchi brand is gold. The Nyuchi rule wins. Mukoko's `lingo` mini-app stays cobalt, as its own canon row says.
- **`brandOverrides` (the mini-app accent table, in `lib/tokens/index.ts` and the `mzizi-tokens-typescript` registry item)** gains `kweli` (malachite) and `learning` (gold), and `BrandId` gains both. `brandIndustryCategories.mukoko` gains `trust` (malachite, Kweli).
- **`mzizi-tokens-globals.css`** gains `[data-brand="weather"]`, `[data-brand="kweli"]` and `[data-brand="learning"]` blocks, and the `news` block now reads its mineral from canon instead of naming `lib/tokens/index.ts`.
- **New tests** in `__tests__/tokens-brand-blocks.test.ts` pin the four decisions, keep the education category gold, and fail if any `brandOverrides` entry disagrees with canon's mineral for a brand canon has.

### Changed — README, AGENTS and CONTRIBUTING name `contracts/` (2026-10-04, #408)

- **`README.md` and `AGENTS.md` now say what `contracts/` holds** (added in #406): a versioned, machine-readable contract for each `@bundu/ui` app component of the Mzizi Dashboard Standard, 31 in `contracts/app/`, in the format `contracts/schema/component-contract.schema.json` defines, listed in `contracts/index.json`, with the coverage table in `contracts/README.md`. Both link [docs.mzizi.dev/registry/contracts](https://docs.mzizi.dev/registry/contracts). `CONTRIBUTING.md`'s test layout lists `__tests__/contracts/`.

### Added — `AGENTS.md`: track big work in GitHub issues (2026-10-04, #402)

- **A new "Track big work in GitHub issues" section in `AGENTS.md`.** Any substantial build, migration, investigation or multi-step task gets a GitHub issue in the repo that owns it, before or as work starts, so another session, agent or person can pick it up. The issue holds the goal, the owner's decisions (verbatim where given), the plan, acceptance criteria, owner-only steps and links.
- **Every PR references its issue** (`Refs #n`; `Fixes #n` only when the merge completes it). Progress, decisions and a hand-off note (what's done, what's left, branch names) go in issue comments, at each merge and before a session or agent finishes. Work spanning repos gets a tracking issue that links the per-repo issues.
- **No secrets, credential status or exploitable detail in issues on public repos.**

### Fixed — shamwari's mini-app accent is sodalite, not tanzanite (2026-10-04)

- **`brandOverrides.shamwari` and `brandIndustryCategories.shamwari.ai` now say sodalite**, in `lib/tokens/index.ts` and in the `mzizi-tokens-typescript` registry item. Canon (`lib/tokens/brand.source.ts` ecosystem, `/v1/brand`) and the `mzizi-design` skill have shamwari on sodalite; these two tables still had Mukoko's tanzanite. Values: primary `#3D5AFE`, container `#E8EAF6`, on-container `#141A5C` (canon's sodalite), muted computed as before. Canon authors no sodalite hover tint, so `primaryHover` is `#6E83FE`, cobalt's rule (25% toward white) applied to `#3D5AFE`, until canon authors one.

### Security — the audit sets one advisory aside, by ID, until 2026-11-04 (2026-10-04)

- **`pnpm audit` ignores GHSA-vfj7-8cjw-p6xm and nothing else** (`pnpm.auditConfig.ignoreGhsas` in `package.json`). It is `braces` <=3.0.3 (ReDoS on deeply nested patterns), which has **no patched release**, reached only through `@next/eslint-plugin-next > fast-glob > micromatch`: lint tooling run on this repository's own files, never shipped in a registry item or served by the API. It failed `audit:check` (and so `pnpm check` and the pre-commit hook) on every branch, `main` included. The level stays `moderate`, so any other advisory still fails. **Recheck by 2026-11-04**: remove the entry once `braces` publishes a fix or the plugin drops it.

### Added — component contracts, and the Mzizi Dashboard Standard (2026-10-04, #404)

- **`contracts/`: a machine-readable, versioned contract for every `@bundu/ui` app component** (31: the shell, page and data patterns and the seven primitives under them). Owner decision, 2026-10-04: the Nyuchi console shell is the standard dashboard design for the whole Bundu ecosystem, with each brand's mineral as an overlay, and every component carries a contract, as in the language. `contracts/schema/component-contract.schema.json` is the format: props and slots with types, behaviour, named states, accessibility, density for fine and coarse pointers, theming (brand overlay tokens only; layout never varies by brand), the no-JS fallback, responsive rules, a `contract … end` block in the language's clause grammar (RFC-0006 / RFC-0010), and selector checks. An unevaluable clause fails (FM-12). `contracts/index.json` lists them; `contracts/README.md` has the coverage table and the gaps.
- **`__tests__/contracts/contracts.test.tsx`** validates every contract against the schema and the clause grammar, keeps the index and the README's coverage table honest, renders each declared React sibling (`badge`, `button`, `card`, `alert`, `input`, `label`, `skeleton`) and checks it carries the contract's identity, and checks each declared Rust sibling (`badge`, `button`, `card`, `input`, `label`) emits the same `data-slot`, variants and role. The Astro builds are evaluated in full in `mzizi-dev/packages-npm`.
- **24 of the 31 have no React or Rust implementation of their contract yet** (every shell and page pattern). They are #397 and #401 work; `contracts/README.md` lists them.

### Security — security reports go to `security@nyuchi.com` (2026-10-03, #396)

- **`SECURITY.md` names `security@nyuchi.com` as the email fallback** behind GitHub private advisories, in place of `security@bundu.org` (owner decision, 2026-10-03: one security contact for every repository). GitHub advisories stay the first channel.

### Changed — `vite-plus / check` gates on ESLint + tsc for now; the old Vite+ workflow moved (2026-10-03, #395)

- **`ci:check` = `pnpm lint && pnpm typecheck`.** The org-required `vite-plus / check` job runs it in place of `vp check` until this repo's TypeScript has been through the formatter. `.github/workflows/reusable-ci-vite-plus.yml` is now a pointer to `nyuchi/.github`'s `reusable-vite-plus.yml`.

### Changed — lint runs once, from the org-required workflow (2026-10-03)

- **Removed `.github/workflows/lint.yml`.** The `mzizi-dev` org ruleset now runs the shared lint on every pull request through `mzizi-dev/.github`'s `org-lint.yml`, publishing the same five `lint / …` checks, so the repo's own caller only ran lint a second time.

### Changed — stop tracking `.DS_Store` (2026-10-02, #388)

- **The repo root's macOS `.DS_Store` is no longer tracked**, and `.gitignore` now ignores it. Local copies stay on disk.

### Removed — the Next.js app: this repo is the registry and nothing else (2026-10-02)

- **Breaking (for anyone running this repo's app locally):** removed `app/` (every page, the `/api/*` route handlers and `/mcp`), `next.config.mjs`, `mdx-components.tsx`, `postcss.config.mjs`, `public/`, and the `dev`, `start`, `prebuild` and `postbuild` (pagefind) scripts. Nothing served them: `mzizi.dev` is mzizi-site, `app.mzizi.dev` mzizi-console, `api.mzizi.dev` mzizi-api-gateway and `mcp.mzizi.dev` mzizi-mcp in agent-tools. No public URL changes.
- **Removed the `mzizi-api/` Worker** generated from `app/api/**`, with `scripts/generate-api-routes.mjs`, `api:routes`, `api:routes:check`, `api:dev` and their tests. mzizi-api-gateway replaced it on 2026-09-29.
- **Removed the app-only components, hooks and `lib/` modules** that nothing else imports (`components/landing`, `playground`, `patterns`, `mukoko`, `docs`, `mdx`, the portal's own `components/ui` overrides, `lib/nav`, `lib/metrics`, `lib/file-backed-pages`, `lib/db/client`, and the installed copies of `lib/a11y`, `lib/motion` and `lib/resilience`), and the dependencies only they used (MDX, rehype, shiki, three/react-three, `@modelcontextprotocol/sdk`, pagefind, PostCSS). `next` stays, as a devDependency, because registry items import it.
- **The token source moved from `app/globals.css` to `styles/globals.css`.** `tokens:sync`, `tokens:verify`, `tokens:registry` and `lint:colors` read the new path. Install targets are unchanged: `mzizi-tokens-globals` still installs to `app/globals.css` in a consumer's project, and `mzizi-tokens` is still `cssVars`.
- **Kept:** `registry.json` and `components/registry/**`, the token pipeline, `mzizi-rs/`, `plugin/`, doctrine, `openapi.yaml`, every generator and its `--check`, every `lib/` module mzizi-api-gateway bundles, and the `mzizi-ui` and `mzizi-plus` proxy Workers.
- **`pnpm build` now runs every generator in write mode**, and CI's `Build` job fails if that changes a committed file. It used to be `next build`.

### Security — the old portal is no longer deployable, and `next/og` is gone (2026-10-02)

- **Removed the `next/og` routes** (`app/opengraph-image.tsx`, `app/components/[name]/opengraph-image.tsx`, `app/icon.tsx`, `app/apple-icon.tsx`) and `lib/og/`. The component route put the URL slug into a Node `ImageResponse`, which is the exposure in GHSA-vcvr-r3jv-pc5j (critical RCE, `next` >= 16.2.0 < 16.3.6).
- **`next` is 16.3.8** (patched), with `@next/eslint-plugin-next` and `@next/mdx` to match. It stays a dependency because registry items such as `mzizi-sidebar`, `mzizi-bottom-nav` and `mzizi-seo` import Next.js for the apps that install them.
- **Removed the OpenNext deployment** (`wrangler.jsonc`, `open-next.config.ts`, `@opennextjs/cloudflare`, the `cf:*` scripts). The live surfaces moved on: `mzizi.dev` is mzizi-site, `app.mzizi.dev` mzizi-console, `api.mzizi.dev` mzizi-api-gateway and `mcp.mzizi.dev` mzizi-mcp. The orphaned `mzizi-registry` Worker is being deleted. Removing the rest of the Next.js app follows separately.

### Changed — agent skills 0.8.5: the language at `62a0f32` (the tracker, the service slice, `mz build`, RFC-0012) (2026-09-30, #387)

- **The lockfile resolves `@nyuchi/mzizi-skills` 0.8.5** (the range stays `^0.8.1`, which allows it). `lib/skills.generated.ts` and `plugin/skills/` are regenerated from the package, so `/v1/skills`, `/v1/skills/{name}` and the public plugin now serve 0.8.5 (agent-tools#166). The skills now follow language main `62a0f32`.
- **`mzizi-language`:** it points agents at `LANGUAGE-TRACKER.md` in `mzizi-dev/mzizi` before any capability claim, and summarises its gaps. It teaches the backend `service` (routes, handlers with `when`, `header` and `respond`, and `example` and `ensure` contracts; RFC-0011), `mz contract` running a service in process, and `mz build`, which lowers a service to a local Rust + axum package. It adds the MZ08xx codes and MZ0606 and MZ0611–MZ0613. It cites the harness's design as RFC-0012 (a draft) and the charter as v0.4. What is not built is listed exactly: expressions, bindings, callable functions, loops, error handling, modules, a standard library, component lowering and a release. Its description changes to match.
- **`mzizi-backend`:** the language now has one backend slice. It runs in process under `mz contract` and lowers with `mz build` to a local axum package. It has no Workers target and serves nothing live. A new "A Mzizi service" section shows the slice. The skill cites charter v0.4, and its description changes to match.
- **`mzizi-roots`:** only a Mzizi `service` lowers, not a component, so `mz contract` does not read a Roots `CONTRACT`. The contracts-everywhere RFC is named as RFC-0010.
- **The public Claude Code plugin is 1.2.3** (`plugin/.claude-plugin/plugin.json`), and its description and the marketplace entry name skills 0.8.5. `mzizi-design` and `discoverability` are unchanged.

### Changed — agent skills 0.8.4: Mzizi is a programming language, built to make Rust better (2026-09-30, #386)

- **The lockfile resolves `@nyuchi/mzizi-skills` 0.8.4** (the range stays `^0.8.1`, which allows it). `lib/skills.generated.ts` and `plugin/skills/` are regenerated from the package, so `/v1/skills`, `/v1/skills/{name}` and the public plugin now serve 0.8.4. These are the wording changes from agent-tools#157 (0.8.3) and agent-tools#159 (0.8.4), which position Mzizi as a programming language.
- **`mzizi-language`:** it opens by saying Mzizi is a general-purpose programming language built to make Rust better, the way TypeScript makes JavaScript better: no borrows, lifetimes or ownership in the language you write, with the harness at the core. Rust is its platform (designed to lower to Rust, with Mzizi Roots as its component model). Replacing TypeScript, Python and C++ and "makes Rust better" are stated as goals, not results. It separates the language, the harness (the layer an agent reads: the language as an agent sees it, the `mz check --agent` protocol and the plugin host; designed, not built, apart from the agent output) and the toolchain that implements the language and attaches to the harness (`mz`, the CLI, the MCP server, the skills, the benchmark harness). It also separates the components that support the language. It says Mzizi is "designed to lower to Rust", not that it "compiles to Rust", and places the Phase 0 pilots as tests inside Phase 0.
- **`mzizi-roots`:** Mzizi Roots is built to support the language as its component model; it is not the language.
- **`mzizi-design`:** Mzizi's ecosystem identity names the programming language and its toolchain first, instead of "the framework".
- **The public Claude Code plugin is 1.2.2** (`plugin/.claude-plugin/plugin.json`), and its description and the marketplace entry name skills 0.8.4. `mzizi-backend` and `discoverability` are unchanged.

### Added — a `-text` token for every colour family: the value to use as text on `--base` (2026-09-30, #385)

- **`mzizi-tokens-globals.css` gains `--mineral-*-text`, `--heritage-*-text` and `--exp-*-text` for all 21 families, in both themes, with `--color-*-text` in `@theme`** (Tailwind: `text-hematite-text`). Each one clears APCA Lc 75 as text on `--base` (`#F3F3F1` light, `#0E0D0C` dark), the same bar `--text-secondary` is walked to. Use it for links, accents and headings in a brand colour on the page background.
- **Why:** in light mode `-aa` is measured as a fill under white text, not as text on the page. Light hematite `#546E7A` passes that (5.40:1 under white) but measures APCA Lc 69.7 as text on `#F3F3F1`. docs.mzizi.dev worked around it with a hand-derived `#4A616B` (mzizi-docs #20); that value is now canon: `--heritage-hematite-text` is `#4a616b` light (Lc 75.1) and `#c9d2d7` dark (Lc -78.1).
- **How the values are made:** `scripts/render-globals-css.ts` `textOnBaseTier()` walks each family's light canonical hex toward black in 1% steps with the existing `walk()` and keeps the first step that passes. In dark, `-text` is the dark `-aa` value, which is already measured as text on base-dark (APCA Silver, Lc 78), so dark adds no new colour. Six families change in light: terracotta `#8e4928`, copper `#93452a`, savanna `#725915`, sunset `#a43310`, hematite `#4a616b`, kalahari `#675c46`. The other 15 keep their canonical hex.
- **Unchanged:** every existing token keeps its value, including every `-aa` and the brand blocks' `--primary`. `/v1/brand` does not serve the accessibility tier, so its response is unchanged. The Rust, Swift, Kotlin, ArkTS, React Native, Python and TypeScript token files carry the palette only and are unchanged.

### Changed — agent skills 0.8.2: Mzizi's own colour is hematite (2026-09-30, #384)

- **The lockfile resolves `@nyuchi/mzizi-skills` 0.8.2** (the range stays `^0.8.1`, which allows it). `lib/skills.generated.ts` and `plugin/skills/` are regenerated from the package, so `/v1/skills`, `/v1/skills/{name}` and the public plugin now serve 0.8.2.
- **`mzizi-design`:** the brand constellation gains a `Mzizi` row (the root: language, registry, design system; hematite; Root; precise, honest, grounded), with a note that hematite is a Heritage tone rather than one of the seven minerals, how `/v1/brand` serves it, and which stylesheets set it. Copper stays the ecosystem layer, not Mzizi's own surfaces. The skill's description says the same.
- **`mzizi-roots`:** the `--brand-accent` examples add a Mzizi surface = hematite.
- **`discoverability`:** the OG image guidance names the brand's colour (for mzizi.dev, hematite) instead of "the brand mineral".
- **The public Claude Code plugin is 1.2.1** (`plugin/.claude-plugin/plugin.json`), and its description and the marketplace entry name skills 0.8.2. `mzizi-language` and `mzizi-backend` are unchanged.

### Security — raise five dependency override floors past new advisories (2026-09-30, #383)

- `pnpm audit --audit-level=moderate` (the pre-commit hook and the required Security Audit check) failed on advisories published after the last green run: `brace-expansion` (uncontrolled recursion and quadratic expansion; reached through `@opennextjs/cloudflare`), `fast-uri` (inconsistent host case; through `shadcn`) and `ip-address` (subnet comparison and parse diagnostics; through `mongodb`). The `pnpm.overrides` floors move to the patched versions: `brace-expansion` `^5.0.12` (and `minimatch>brace-expansion`), `minimatch@8>brace-expansion` `^2.1.7`, `fast-uri` `^3.1.8` and `ip-address` `^10.7.1`. The lockfile is regenerated. No direct dependency changes.

### Changed — Mzizi's default primary is hematite (2026-09-30, #380)

- **Visible change: the default `--primary` of `mzizi-tokens-globals.css` is now hematite, not gold.** A consumer that copied this stylesheet and sets no `data-brand` renders its primary as `var(--heritage-hematite-aa)` instead of `var(--mineral-gold-aa)`, and the `[data-brand="mzizi"]` block moves the same way. The owner decided Mzizi's brand mineral on 2026-09-30 (#378); gold had been borrowed from nyuchi because canon had no mzizi record.
- **The stylesheet's brand blocks now read their family from the `/v1/brand` ecosystem table** instead of typing it into `scripts/render-globals-css.ts`, so the two cannot disagree again. The only row with no record is `news`, which is unchanged. Every other brand's value is unchanged.
- **To keep gold:** put `--primary: var(--mineral-gold-aa);` in your copy's LOCAL OVERRIDES block, or set `data-brand="nyuchi"`.
- **Unchanged:** `--ring` stays cobalt for every brand. The `mzizi-tokens` Rust crate carries the palette only (no brand default), so its generated copy does not change; a test pins that.

### Fixed — the public Claude Code plugin loads, and ships only what it should (2026-09-30, #381)

- **The plugin manifest failed validation, so the plugin could not load.** `claude plugin validate` rejected `repository` (an object; it must be a string) and the MCP entry's `"type": "url"` (not a transport). The MCP entry is now `{ "type": "http", "url": "https://mcp.mzizi.dev/mcp" }`, and the fields Claude Code ignores (`icons`, `permissions`, `$schema`) are gone.
- **The plugin moves from the repo root to `plugin/`.** Claude Code always loads `.mcp.json` at a plugin's root and the manifest cannot exclude it, so a root-level plugin would have configured this repo's developer `shadcn` MCP for every user. The manifest is now `plugin/.claude-plugin/plugin.json` (version 1.2.0), the skills are `plugin/skills/`, and `.claude-plugin/marketplace.json` points at `./plugin`. The install lines do not change: `/plugin marketplace add mzizi-dev/mzizi-registry`, then `/plugin install mzizi@mzizi`. Installed from the branch, the plugin registers five skills and one MCP server (`mzizi`), with no hooks or agents.
- **Breaking** for anything that read `.claude-plugin/plugin.json` or `skills/` at the repo root: they are now under `plugin/`.

### Changed — agent skills 0.8.1 (2026-09-30, #381)

- **`@nyuchi/mzizi-skills` `^0.8.1`** (lockfile 0.8.1). `lib/skills.generated.ts` and `plugin/skills/` are regenerated. 0.8.1 changes only `mzizi-roots`'s plugin install lines.
- **Each skill's `source` is `mzizi-dev/agent-tools/mzizi-skills/…`**, not `mzizi-tools/mzizi-skills/…` (the repository's old name). `/v1/skills` and `/v1/skills/{name}` return the new value.
- **`openapi.yaml`:** the `/skills` routes no longer describe a `nyuchi-design skills` CLI subcommand, which does not exist, and the example skill name is `mzizi-design`.
- **The N12 skills rung** (`/v1/architecture`) now describes what is true: no database copy, the generators and their `--check` gates, `mzizi_get_skills`, the working install lines and the public plugin. It used to describe a Supabase `skills` collection, `get_skill` / `list_skills`, `pnpm skills:sync` and `npx skills add`.

### Added — the `changelog / entry required` check, and the missing entries (2026-09-30)

- **New CI check, `changelog / entry required`** (`.github/workflows/changelog.yml`, logic in `scripts/changelog-gate.sh`). It fails a pull request that changes any non-exempt file without adding a line to this file. Exempt: the `no-changelog` label (pure CI, lint or typo changes), and pull requests that touch only `.github/`, lockfiles or lint config. `scripts/changelog-gate.test.sh` tests the gate, and the check runs it first. The same two scripts are in mzizi-api-gateway, mzizi-site, mzizi-docs and agent-tools.
- **Backfilled every merged pull request since the v1.0.0 release** (#183, 2026-07-26) that had no entry here, through #379, and added a `[1.0.0]` section for the release itself. The four entries dated 2026-04 that sat under Unreleased (from #43) move under `[1.0.0]`, where they shipped.
- `AGENTS.md` gains a Changelog section beside the freshness rule, and no longer says `CHANGELOG.md` is generated on a version bump: it is written by hand, and `release.yml` only tags the release. The header of this file now names the registry and states the rule.

### Added — the public `mzizi` Claude Code plugin carries the skills, and a marketplace (2026-09-30, #379)

- **The plugin in this repository now ships the five agent skills as well as the MCP.** The only plugin with skills lived in the private `mzizi-dev/agent-tools`, so nobody outside the org could install it. `skills/` is a byte-for-byte copy of `@nyuchi/mzizi-skills` 0.8.0 (5 skills, 10 files), written by `scripts/generate-plugin-skills.mjs` (`pnpm plugin:skills`) and checked in CI by `pnpm plugin:skills:check`, because a plugin installs from git and cannot read `node_modules`.
- **New `.claude-plugin/marketplace.json`:** marketplace `mzizi` with one plugin, `mzizi`. Install with `/plugin marketplace add mzizi-dev/mzizi-registry`, then `/plugin install mzizi@mzizi`.
- **`.claude-plugin/plugin.json` 1.0.0 → 1.1.0** describes the five skills and the MCP as they are (Rust first, free except the Fundi tools), and names `support@bundu.org` as the author contact. It used to describe a "Seven African Minerals palette" and tools that no longer exist.
- **`/skills` install lines are fixed.** They pointed at the private agent-tools marketplace and at `npx skills add @nyuchi/mzizi-skills`, which the skills CLI reads as a GitHub repository and fails to clone. They now give `npm install -D @nyuchi/mzizi-skills` with `npx skills experimental_sync`, and this repository's marketplace.

### Added — Mzizi's brand mineral is hematite (2026-09-30, #378)

- **`/api/v1/brand` gains a `mzizi` row in `ecosystem`, with `mineral: "hematite"`** (owner decision, 2026-09-30), at `sortOrder` 17 so no existing row moves. The table is the brand-to-mineral map, and it had no Mzizi row, so consumers guessed; `@bundu/ui`'s Mzizi overlay carried a local fallback marked "pending confirmation". Hematite is a heritage tone, so `BrandEcosystemEntry.mineral` is documented as naming a palette family, usually a mineral. A test checks that every ecosystem row names a family the palette serves.
- api.mzizi.dev serves the row once the gateway's registry pin moves past this commit.

### Changed — `/api/v1/skills` serves `@nyuchi/mzizi-skills` 0.8.0: five skills (2026-09-30, #377)

- **The skills dependency moves from `0.5.1` to `^0.8.0`**, so `/api/v1/skills` (and api.mzizi.dev `/v1/skills` after the gateway re-pins) serves the five 0.8.0 skills, `mzizi-language`, `mzizi-roots`, `mzizi-design`, `mzizi-backend` and `discoverability`, instead of nine including the retired `bundu-design`. npm and mcp.mzizi.dev already served 0.8.0. `lib/skills.generated.ts` is regenerated.
- **Breaking:** 0.8.0 renames, merges or removes the older skills with no aliases, so `/api/v1/skills/{name}` answers 404 for the old names. `nyuchi-design` is now part of `mzizi-design`; the `/skills` page's example request names `mzizi-design`.

### Changed — the code of conduct reports to `support@bundu.org` (2026-09-30, #376)

- **`CODE_OF_CONDUCT.md` names `support@bundu.org`**, the Mzizi contact the owner set on 2026-09-30, as the address for conduct reports. Security reports stay at `security@bundu.org` (`SECURITY.md`).

### Changed — the site, docs and skills freshness rule (2026-09-30, #375)

- **`AGENTS.md`, `CONTRIBUTING.md` and the pull request template record the owner's rule** that mzizi.dev, docs.mzizi.dev and `@nyuchi/mzizi-skills` must never lag this repository. A pull request with a user-visible change says so under a `Site/docs/skills impact` heading, so the standing freshness agents pick it up.

### Added — Mzizi Roots: the first batch, the umbrella crates and crates.io publishing (2026-09-29, #372)

- **New `mzizi-brand` crate (node N3), with Dioxus ports of twelve brand components** beside their `.tsx`: `mzizi-alert-banner`, `-avatar-stack`, `-cover-header`, `-empty-state`, `-escalation-card`, `-gauge-card`, `-hero-stat`, `-meta-tile`, `-stats-row`, `-success-screen`, `-suitability-card` and `-user-card`. Each exports a `CONTRACT` in the Mzizi language's `contract … end` clause grammar (RFC-0006); the crate's contract suite renders each component with `dioxus-ssr` and evaluates every clause against the markup, and a clause it cannot evaluate fails.
- **New umbrella crates `mzizi-roots`** (re-exports tokens, ui, brand and shell) **and `mzizi-roots-server`** (assurance, fundi, docs and discovery), each part a default feature. The eight node crates keep their names.
- **Fixed: `/api/v1/rs/{name}` named `mzizi-ui` as the crate for every component**, which was wrong for 34 of the 43 it served (`mzizi-footer` is in `mzizi-shell`, `mzizi-seo` in `mzizi-discovery`). `crate.name` now comes from `mzizi-rs/crate-for-node.json`, and a new `crate.git` gives an install that works before and after a crates.io release. The response shape is otherwise unchanged.
- **`publish-crates.yml`** publishes the workspace crates to crates.io, in dependency order, on merges to `main` that touch the Rust (dry run by default when run by hand). Each crate README gains the git install line, and `mzizi-ui`'s description names its nine primitives.
- **Security:** the `markdown-it` override moves to `^14.3.1` (GHSA-253c-mchw-3w2r, reached through markdownlint-cli2).

### Changed — Mzizi is named as the registry's operator (2026-09-29, #374)

- **README, `NOTICE` and the Claude Code plugin manifest no longer say Nyuchi operates or develops Mzizi.** Mzizi owns and operates the registry, the design system and the API; the Bundu Foundation is the copyright holder; Nyuchi operates only the Mzizi console and the revenue products. The `NOTICE` copyright line is unchanged.

### Changed — search reads the fields items have; file-backed routes serve their files (2026-09-29, #373)

- **`/api/v1/search` filters on `node` and `categories`, and returns `type`.** It used to filter on `layer` and `category` and project `registry_type` — the retired database row's field names, which no registry item carries — so those filters matched nothing and every hit was a bare name and description. Hits now carry `name`, `type`, `title`, `description`, `categories`, `node` and `nodeLabel`, and `meta` reports `node` instead of `layer`. Parameters combine (AND).
- **`?layer=` is deprecated.** It still works, as an alias of `?node=`, so older clients keep their results; a response to it carries `meta.deprecation` and a `Deprecation: true` header. It will be removed.
- **`/api/v1/ui/{name}/docs` and `/api/v1/ai/instructions/{name}` serve their files** instead of `503 Database not configured`, with the shapes they had before the Supabase removal. This is what `api.mzizi.dev` (mzizi-dev/mzizi-api-gateway) already serves.
- **`/api/v1/ui/{name}/versions`** still answers `503`, and now says why: version history is console-owned data, and this API has no database.
- **The discovery document and `openapi.yaml` stop describing a database.** `database: { status: "not_configured", components: 0 }` is replaced by `data: { source: "files", repository, components }` with the live count; the "operated and developed by Nyuchi" and "All data routes read from Supabase" lines are gone; Mzizi is named as the operator and the Bundu Foundation as the project's home. The schemas for docs, search and AI instructions now match their handlers, and no file-backed route lists a `503` any more.

### Added — the Mzizi Roots RFC (2026-09-29, #371)

- **`docs/roots/RFC-roots.md`:** an inventory of all 434 mzizi- and nyuchi-owned items by node and collection with their Rust status and planned batch; what a Roots UI or server component is, including the contract every one carries; crate naming and install; an additive API change that serves Rust first without breaking a URL; and the order of conversion in six batches.

### Changed — dependency updates (2026-09-29, #370)

- The ten open dependabot updates, #357 to #366, in one change: `@react-three/fiber` ^9.8.1, `typescript-eslint` ^8.70.1, `lucide-react` ^1.48.0, `three` ^0.186.1, `@next/mdx` ^16.3.6, `markdownlint-cli2` 0.23.3, `vite` ^8.3.1 (dependency and pnpm override), `wrangler` ^4.141.0, `tailwind-merge` ^3.7.0, `jsdom` ^30.1.1 and `vitest` ^5.0.2.

### Security — security reports go to `security@bundu.org` (2026-09-29, #369)

- **`/.well-known/security.txt` `Contact` and both fallback addresses in `SECURITY.md` are `security@bundu.org`** (owner decision, 2026-09-28: every Mzizi surface except the console). A test pins the address.

### Removed — Supabase (2026-09-29, #368)

- **The registry holds no database, client or credential.** `registry.json` and the files on disk are the whole data layer. Removed: the Supabase client and every database-backed reader and writer in `lib/db`, the `usage_events` tracker in `lib/metrics` and its call in every route, `supabase/functions` (the analytics edge function), the one-time extraction scripts, the seed module, `LiveComponentCount`, the Supabase MCP server entry, the `SUPABASE_*` environment examples, and the `@supabase/server` and `@supabase/supabase-js` dependencies.
- **Breaking** for anything that imported those modules. Nothing a consumer of the API sees changes: Supabase was never configured on the registry Worker, so the gated routes and pages already served their "not configured" answer, and now serve it directly. Pages whose content is file-backed keep their implementation behind `RENDER_FILE_BACKED_PAGES` (off).
- **Security:** the `ip-address` and `undici` overrides move past three moderate advisories.

### Changed — `NOTICE` names the Bundu Foundation as copyright holder (2026-09-29, #356)

- **`NOTICE` and the README licence line name the Bundu Foundation** as the parent copyright holder; Mzizi is not a separate legal entity. Other text stays Mzizi.

### Changed — `nyuchi-*` components are now `mzizi-*` (2026-09-27, #355)

- **All 123 `nyuchi-*` registry components are renamed `mzizi-*`.** Mzizi owns the registry, and Nyuchi operates it. The full old → new list is in `lib/component-renames.json`. Install them under the new name, for example `npx shadcn@latest add https://api.mzizi.dev/v1/ui/mzizi-footer` (previously `.../nyuchi-footer`).
- **Exported names follow the rename:** `Nyuchi*` → `Mzizi*`, `useNyuchiHarness` / `useNyuchiQuery` → `useMziziHarness` / `useMziziQuery`, the `nyuchi*Dark` / `nyuchi*Light` token constants → `mzizi*`, and the Rust modules `nyuchi_*` → `mzizi_*`.
  - `data-slot` and `data-portal` values change with them.
  - The earlier `mzizi-*` safety, resilience and assurance components are covered too; they still exported `Nyuchi*` names with `nyuchi-*` slots.
- **Old URLs keep working.** Every old URL form 308-redirects to the new slug on `mzizi.dev` and on the `api.mzizi.dev` Worker. That covers `/components`, `/source`, `/playground`, `/changelog`, `/api/v1/ui` (with `/docs` and `/versions`), `/api/v1/rs`, `/api/health`, `/api/chaos`, and the `/v1/*` API shape. Existing links and `shadcn add` commands still resolve.
  - The MCP `get_component` tool also accepts an old name.
- **Version history keeps its data.** `component_versions` is read under both the old and new names. A forward data migration, `supabase/data-migrations/20260927_rename_nyuchi_components_to_mzizi.sql`, moves the rows to the new names; it can be applied before or after deploy.
- **Unchanged:** npm package names and scopes (`@nyuchi/*`, `@bundu/*`), the Kotlin package `com.nyuchi.design.tokens`, CSS animation and keyframe names (`nyuchi-fade-slide-up`, …), `NyuchiLogo`, the AI-instruction document slugs, database names, and telemetry rows recorded under the old names.

### Added — primitives wave 1 in Rust: input, label, avatar, separator, progress and chart (2026-09-27, #351)

- **Dioxus ports in `mzizi-ui` of `input`, `label`, `avatar` (all six pieces), `separator` and `progress`**, among the most depended-on primitives. Before this, only `button`, `badge` and `card` had a Rust sibling, and the Phase 0 benchmark scores against those. **`chart` is ported as its container and contract only** (`data-slot`/`data-chart`, the class list, the loading skeleton); the Recharts-specific config, tooltip and legend pieces have nothing in Rust to port against. `/api/v1/rs/{name}` serves all six.

### Changed — Mzizi owns the non-revenue work; docs move to docs.mzizi.dev; README and AGENTS.md split (2026-09-27, #352, #353, #354)

- **Mzizi, not the Bundu Foundation, is named as owner** in `NOTICE`, the README, package and plugin metadata, the OpenAPI `info`, site metadata and JSON-LD, page copy, crate READMEs and the brand-system name. In served data, registry `meta.owner` and doctrine `owner` values `bundu` become `mzizi`, and N9 (fundi) reads "Nyuchi-operated, Nyuchi-governed". Nyuchi text, identifiers and URLs are unchanged. (#354)
- **Every link meaning "Mzizi's docs" points at docs.mzizi.dev**, including the `migrated_to` entries that `/api/v1/docs` answers with; `docs.bundu.org/mzizi` returns 404. (#353)
- **The README is split:** the human overview stays, and the full command reference, the generate/check pattern, the Rust gates and the honesty rules move to a new `AGENTS.md`. (#352)

### Added — the combined `globals.css` as a registry item (2026-09-25, #350)

- **`nyuchi-tokens-globals.css` (now `mzizi-tokens-globals.css`) is the eighth token target:** one self-contained stylesheet with `@import "tailwindcss"`, its own `@theme`, `:root`, `.dark`, the per-brand blocks and every non-colour ladder, so a repository can copy it in as its `globals.css`. It is generated from `lib/tokens/palette.source.ts` through the same drift gate as the other seven.

### Changed — Mzizi documentation lives in mzizi-docs, at docs.mzizi.dev (2026-09-25, #324)

- **The N10 documentation rung names one home for Mzizi's docs**, `mzizi-dev/mzizi-docs` on Mintlify at docs.mzizi.dev, instead of two Starlight sites in other orgs. Those sites keep their own non-Mzizi content.

### Changed — dependency updates (2026-09-25 to 2026-09-27, #340 to #349)

- `dompurify` 3.4.15, `lint-staged` 17.5.1, `lucide-react` 1.44.0, `input-otp` 1.5.0, `typescript-eslint` 8.70.0, `@supabase/server` 1.6.0 (since removed by #368), `shadcn` 4.21.0, `zod` 4.6.2, `@next/mdx` 16.3.4 and `@types/node` 26.6.2.

### Changed — the API is advertised and served at `api.mzizi.dev/v1` (2026-09-11 to 2026-09-14, #325, #327, #335, #339)

- **The docs, `llms.txt`, the OpenAPI `servers` entry and the API's own responses advertise `https://api.mzizi.dev/v1`** instead of `https://mzizi.dev/api/v1`. The path changes shape as well as host: `mzizi.dev/api/v1/X` becomes `api.mzizi.dev/v1/X`. No route is removed. (#325)
- **`registry.json` moves its 1,373 URLs onto `api.mzizi.dev/v1`**, including 804 `registryDependencies`, so `npx shadcn add https://api.mzizi.dev/v1/ui/<name>` resolves every dependency on the same host. (#327)
- **`/v1/*` is served at the root of the API host** as a rewrite of `/api/v1/*`, so both shapes answer and no install pays a redirect per dependency. Deploys install `wrangler`, which `@opennextjs/cloudflare` needs as a peer. (#335)
- The README links the canonical `/v1` form. (#339)

### Fixed — every token emitter carries the same 21 colour families (2026-09-11, #329, #330)

- **`nyuchi-tokens-typescript` carried 10 of the 21 families**, and six of its hexes predated the Seven palette (`baobab` was `#A5D6A7`, a green, where the palette says `#A1887F`). Its palette region is now generated between markers, and the six generated platform emitters (Swift, Kotlin, ArkTS, Python, React Native, Rust) gain the seven experimental tones. A gate fails when any emitter's family set differs. (#329, #330)

### Changed — the seven Rust crates are publishable (2026-09-11, #328, #331, #337)

- **Every crate can be packaged for crates.io.** They reached their components through `#[path]` includes four levels above the crate root, which `cargo package` cannot carry; each now includes a committed copy under `src/generated/`, written by `pnpm rust:generate` and checked in CI. (#328)
- Every crate has a README, keywords and categories, and the registry README and the seven crate READMEs were corrected against what they ship. (#331, #337)

### Changed — brand, changelog, health and node detail are served from files (2026-09-11, #332)

- **`/api/v1/brand`, `/api/v1/changelog`, `/api/v1/health` and the node detail route answered 503 on the Worker**, which carries no database credential. The brand collections are committed as `lib/tokens/brand.source.ts`, and the release history as `content/changelog/releases.json`, so they answer from files.

### Added — the washed theme in the registry (2026-09-11, #333)

- **New N3 component `nyuchi-washed-theme` (now `mzizi-washed-theme`):** the one implementation of "surface tinted by accent", which had been built four ways. From a named family or an explicit accent it emits `--washed-accent`, `--wash`, `--washed-on-wash` and `--washed-gradient`, plus the `--event-*` aliases existing pages read; `resolveWashedTheme()` solves a theme without rendering. The heritage accents in `lib/tokens` are fixed.

### Changed — org references and audit floors (2026-09-11, #319, #320)

- **85 references to `nyuchi/mzizi` or `nyuchi/mzizi-tools`** across routes, doctrine, docs, workflows and `security.txt` name `mzizi-dev/mzizi-registry` (or the right repository), decided one by one: `mzizi-dev/mzizi` is the language. (#319)
- **Security:** the `pnpm.overrides` floors move past six new advisories: `sharp` ^0.35.4, `js-yaml` ^4.3.2, `hono` ^4.13.5, and a new `smol-toml` ^1.7.1. (#320)

### Fixed — accessible text colours on the architecture page (2026-09-08, #317)

- **Mineral text on `/architecture` uses each mineral's `-on-container` text token**, not its fill. Sodalite's badge text went from APCA Lc -26.2 to Lc -73.9.

### Added — `ui.mzizi.dev` and `plus.mzizi.dev` (2026-09-08, #310, #311)

- **Two proxy Workers split the registry's pages by node:** `ui.mzizi.dev` for N1 tokens, N2 primitives, N3 brand, N6 pages and N7 shell, and `plus.mzizi.dev` for N4 safety, N5 resilience and N8 to N11. Each fetches the page from mzizi.dev or 302s to its canonical URL, gated by a generated node map. (#310)
- The `/cli` page says `ANTHROPIC_API_KEY` is optional for `fundi plan` and `fundi chat`. (#311)

### Changed — dependency updates, and `@tanstack/react-table` v9 (2026-09-05 to 2026-09-08, #235 to #309)

- **The `DataTable` primitive moves to `@tanstack/react-table` 9.2.4** and its Table Features API (`useTable` with `tableFeatures()`), since v9 removed the v8 factory API. A consumer who installs `data-table` now gets v9. (#299)
- **Security:** `sanitize-html` ^2.17.7 clears GHSA-g8qq-57p8-ggw5 (stored XSS through an SVG SMIL URI list), and `qs` is raised. (#298)
- Dependabot updates: `vitest` 5.0.0, `eslint` 10.9.1, `typescript-eslint` 8.69.0, `lint-staged` 17.4.1, `postcss` 8.5.28, `zod` 4.5.4, `dompurify` 3.4.14, `mongodb` 7.6.0, `@supabase/supabase-js` 2.115.0, `lucide-react` 1.37.0, `@next/mdx` 16.3.3, `@hookform/resolvers` 5.9.1, `@base-ui/react` 1.7.0, `@react-three/fiber` 9.7.0, `@react-three/drei` 10.7.8, `tsx` 4.23.13, the testing and types groups, and `actions/checkout` 7.0.1 and `actions/setup-node` 7.0.0.

### Fixed — the palette lint reports only real hits (2026-09-02, #289)

- **`pnpm lint:colors` reported 139 violations, 130 of them wrong**, from three defects in how it matched `var(` fallbacks. It now reports the nine real ones.

### Changed — mzizi.dev and the API run on Cloudflare Workers, with no request-time filesystem reads (2026-08-29 to 2026-08-30, #275 to #287)

- **Skills are served from the published `@nyuchi/mzizi-skills` bundle**, inlined at build time, not from a Supabase collection that a manual sync had let go stale. (#275)
- **Doctrine, the registry index and every component's source are inlined at build time** (`lib/registry-source.generated.json` and the other generated modules), so nothing reads the filesystem at request time. (#276, #277, #278)
- **mzizi.dev runs on Cloudflare Workers through OpenNext**, and **the API has its own Worker at api.mzizi.dev** (`mzizi-api/`), which imports the same route handlers unmodified. (#279, #285)
- Deploys go through the Cloudflare GitHub app, not CI; the short-lived deploy workflow is removed. (#280, #287)
- `next build` typechecks (`ignoreBuildErrors` is gone), `tokens:sync` formats through prettier, and the `--exp-*` block of `globals.css` is generated instead of hand-kept. (#282, #283, #284)

### Changed — one MCP server, and the framework doctrine (2026-08-26 to 2026-08-27, #265 to #273)

- **`mzizi.dev/mcp` answers 308 to `mcp.mzizi.dev/mcp`.** The registry's own four-tool MCP (`lib/mcp-server.ts`) is removed; mcp.mzizi.dev is the one Mzizi MCP. 308 keeps the method and body, so a client configured against the old URL keeps working. (#272)
- **The recorded framework doctrine is Astro with Vite+:** the UI is Astro, underneath is Rust first and TypeScript second, with no third UI framework. It was "Next.js + Capacitor", served to every agent through `/api/v1/architecture/frontend` and `mzizi_get_doctrine`. Cloudflare Workers is the deployment default. The pnpm `vite` override moves to ^8. (#269, #271, #273)
- **Fixed:** the plugin manifest described MCP tools that did not exist (#268), and "Five African Minerals" survived in seventeen places, two of them rendered (`signup-03`, `chart-radial-shape`) and six served in `registry.json`; the palette is seven per family (#265).

### Added — `/api/v1/brand` serves all 21 colour families (2026-08-24, #260, #261)

- **The heritage and experimental sevens join the minerals** in `/api/v1/brand`, which served 7 of 21, so `mzizi_get_tokens(family: "heritage")` works. The experimental tones join token generation, and tests assert the counts and the hexes. (#260, #261)

### Changed — the site tells the agentic-web framework story (2026-08-23 to 2026-08-24, #258, #259)

- **Every content surface on mzizi.dev describes Mzizi as a Rust framework for the agentic web**, with the registry as the Phase 0 benchmark corpus and a status note that Phase 0 has no toolchain to install and no benchmark numbers yet. (#258)
- **The "Nyuchi Design Portal" name is retired** everywhere it outlived its guard, including the `/api/v1/stats` title and the rendered `sidebar-01`. (#259)

### Added — Rust ports of N7, N10 and N11 (2026-08-11 to 2026-08-23, #253, #254, #256, #257)

- **`mzizi-shell` (N7) ports 12 of 16 shell components**; `app-switcher`, the header and the sidebar wait on N2 primitives in Rust, and the root layout has no Dioxus equivalent. **`mzizi-docs` completes N10** (4 of 4, including the two Dioxus renderers) and **`mzizi-discovery` completes N11**. Porting fixed a JSON-LD injection in `nyuchi-seo` (`</script` in a field closed the script element) and a PostgREST filter injection in `nyuchi-docs-api`.

### Security — the vulnerability disclosure path (2026-08-12, #255)

- **Every entry point to private vulnerability reporting was broken:** `security.txt`'s Contact, Policy and Acknowledgments, `SECURITY.md` and the issue-template config led to pages that answered 403 or 404, left over from an unfinished repository rename. Contact and Policy now point at working addresses, Acknowledgments is removed (there is no such page, and RFC 9116 makes it optional), and 35 references to the old repository slug are repointed.

### Fixed — installs from the registry were incomplete or wrong (2026-08-10 to 2026-08-11, #233, #244 to #252)

- **`/api/v1/ui` and `/api/v1/ui/{name}` dropped `type` and `registryDependencies`**, so `npx shadcn add` installed components without their dependencies, and the index had nothing to filter on. They carry both, and the index filters on `type`, `node`, `owner` and `collection`. (#244)
- **Only a component's first file had content;** nine files across five components installed empty. (#245)
- **N1 ships as CSS custom properties** (`cssVars`), so an installed component gets the variables it references; 431 components referenced tokens no install delivered. The theme item has a node, so N1 lists it. (#246, #248)
- **`files[].path` is the source location and `target` the destination**, which `shadcn registry validate` rejected on all 574 items. **567 bare `registryDependencies` resolved to shadcn's components** instead of Mzizi's and now name the Mzizi URL. **New `mzizi-base`** (`registry:base`) sets up a project in one `shadcn init`. (#249, #251, #252)
- **111 Tailwind arbitrary values containing spaces generated no CSS** in 39 components, and validation now fails on one. The log prefix is `[mzizi]` everywhere. **Security:** incident titles and error text can no longer forge Markdown structure in fundi issues or postmortems. (#233)

### Added — N8 assurance and N9 fundi in Rust (2026-08-08 to 2026-08-10, #228 to #232)

- **Every N8 and N9 logic component has a Rust core** in the new `mzizi-assurance` and `mzizi-fundi` crates, each against the component's contract rather than a translation, with contract suites. The ports fixed defects the TypeScript still had, among them: fundi's "requires human approval" was overridden by `autoHeal`; one SLO breach fired an alert per escalation tier; recurrence could lower a defect's severity; an empty service list reported "All Systems Operational". (#232)
- **New `mzizi-otel`**, an OTLP exporter for N8's signals, and `pnpm browser:check`, which renders pages and reports each run over OTLP. **Breaking** for `mzizi-rum`: it had no working default endpoint (it posted to a route that never existed), so it now has none and sends nothing until one is set. (#230, #231)
- The `--status-*` tokens N1 declares are defined, and 36 bare hexes use tokens. (#228)

### Security — five XSS sinks and two build-time advisories (2026-08-08, #220)

- **`markdown-renderer` escaped table cells and checked link schemes;** before, a table cell was a raw HTML sink and a `javascript:` link rendered. Three more sinks are closed, 107 broken consumer installs are fixed, and `js-yaml` and `nanoid` are raised past two high-severity advisories.

### Changed — component source, docs and doctrine move from Supabase into the repository (2026-08-02 to 2026-08-08, #193 to #227)

- **All 571 components are files on disk** under `components/registry/n<N>-<label>/`, read through one reader; the database column and its fallback are gone. Moving them let the toolchain see them, and it found files that had never compiled, among them `nyuchi-seo`, `nyuchi-fundi` and the ten login and signup screens. A 13th "component", `accessibility-audit`, was SQL comments and is now documentation. The 249 components the database view had hidden are served. (#195, #197 to #205, #215)
- **Doctrine is MDX in `content/doctrine/`** and component docs live in each item's `meta` block in `registry.json`, so the registry is entirely in git. **The registry goes bilingual:** a cargo workspace (`mzizi-rs/`), the first Dioxus primitives and `/api/v1/rs/{name}`. Nine routes that answered 503 for content in their own bundle answer from files. (#193, #218)
- **The playground renders every component** instead of 23 hand-written demos, against sample data whose shapes match the production collections. (#218, #219, #227)
- **Fixed:** `/api/v1/ui/{name}/versions` answered 500 for every component; 105 components' `registryDependencies` were not resolvable by the shadcn CLI; and CI now validates that every item installs. Chart.js is a runtime dependency. **Security:** every file path built from a non-literal is validated. (#193, #206, #212 to #214)

### Changed — the DNA double helix replaces the axis model (2026-07-31, #191, #192)

- **Breaking:** `/api/v1/architecture/axes`, `/architecture/frontend/axes`, `/architecture/frontend/layers` and `/architecture/layers/{n}` answer **410 Gone** with a `migrated_to` pointer, and `/api/v1/architecture` returns the helix, `{ nodes, rungs, strands }`. The site, `llms.txt`, the OG images and the observability chart speak the helix, and node pages are linked and in the sitemap. (#191, #192)
- **Breaking (MCP):** `list_components` no longer caps `node` at 10, so N11 and N12 are reachable. (#192)
- The portal ships the Mzizi icon and a full favicon set. (#192)

### Added — `mzizi.dev/skills` and `mzizi.dev/cli` (2026-07-29, #190)

- **Two pages for the skills bundle and the CLI:** install routes, the skill list read from the registry, and how to read a skill over HTTP and MCP.

### Changed — skills move to `nyuchi/mzizi-tools` (2026-07-29, #190)

- **The `skills` Supabase collection is now read-only from this repo.** Skill content is authored in git as `mzizi-skills/skills/<name>/SKILL.md` in `nyuchi/mzizi-tools`, published as the public npm package `@nyuchi/mzizi-skills`, and projected into the collection by that repo's `pnpm skills:sync`. The portal continues to serve it at `/api/v1/skills*` and via MCP `get_skill` / `list_skills` — it just never writes it. Documented in `CLAUDE.md` §15.23 (which previously asserted the opposite), §6.1, §3, and the `SkillRow` doc comment in `lib/db/types.ts`.

### Removed — the broken skills sync, the duplicated skill files and the npm publish step (2026-07-29, #190)

- **`scripts/sync-skills.ts` and the `skills:sync` / `skills:verify` scripts.** The script was doubly broken: it wrote to `packages/design-agent-skills/skills/<name>.md`, a directory that left this repo when that package moved to `mzizi-tools` (so `skills:sync` could only throw `ENOENT` and `skills:verify` reported permanent drift), and it pulled **DB → disk** while `mzizi-tools`' `sync-skills.mjs` pushes **disk → DB**. Two writers aimed at one collection from opposite ends meant whichever ran last silently reverted the other — the mechanism behind the drift found across the skill bodies.
- **The three duplicated skill files** — `.claude/skills/{nyuchi-design-system,ecosystem-app-setup,scaffold-component}.md`. All were copies of registry rows and all had drifted: `nyuchi-design-system` is superseded by the bundle's `nyuchi-design` and still taught the retired L1–L10 "3D architecture" axes; `ecosystem-app-setup` pointed at `npx @nyuchi/design-cli init` (a command that never shipped, under a package name that no longer exists) and `nyuchi/design-agent-skills`; `scaffold-component` was a stale fork of a row already updated to the node model. Their content lives on, corrected, in `@nyuchi/mzizi-skills`. `.claude/skills/README.md` now explains where the skills went and how to install them; the directory remains available for skills specific to working on the portal codebase.
- **The npm publish step in `release.yml`.** It ran `pnpm --filter @nyuchi/design-agent-skills publish` and `--filter @nyuchi/design-cli publish` on every version tag. With no `packages/` tree those filters matched nothing, so the step was a silent no-op — and had it ever matched, it would have republished the very names `mzizi-tools` deprecates in favour of `@nyuchi/mzizi-skills` and `@nyuchi/mzizi-cli`. This repo deploys to Vercel and publishes nothing to npm.
- **The broken `skills` array in `.claude-plugin/plugin.json`**, whose three paths under `./packages/design-agent-skills/skills/` did not exist. The skills ship with the `mzizi` plugin in `mzizi-tools`, which symlinks the bundle; this repo's plugin contributes the MCP server registration. Its description also claimed "Five African Minerals" (there are seven) and the retired "open 3D frontend architecture" (it is the DNA double helix).

### Changed — dependency updates (2026-07-28, #189)

- `@modelcontextprotocol/sdk` 1.30.0, `@supabase/supabase-js` 2.110.9, `@types/node` 26.1.2, `shadcn` 4.16.0 and `markdownlint-cli2` 0.23.2, all within their existing ranges.

### Changed — CONTRIBUTING, README and SECURITY match the repository (2026-07-27, #188)

- `CONTRIBUTING.md` no longer describes a `packages/` workspace that does not exist, and the `pnpm check` gate list in the README and `SECURITY.md` matches the real script (with `lint:colors` and `tokens:verify`).

## [1.0.0] - 2026-07-26

The first public release of the Mzizi portal codebase (#183). The code version resets to 1.0.0: the portal is not published to npm, and the 4.x line was its internal pre-1.0 iteration. The design-system doctrine line stays at v5, separate from the code version.

This file was not kept between 4.0.26 and 1.0.0, so this section summarises the period from the release record and the git history. The per-version records for 4.0.27 to 4.2.0 (keyed `4.2.0+doctrine`), and for 1.0.0, are in `content/changelog/releases.json`, served at `/api/v1/changelog`. The full history is `git log v4.0.26..v1.0.0`.

### Added

- **The DNA double helix** as the architecture model (4.1.0), with a 3D helix on `/architecture` (2026-07-24).
- **Node-aware portal surfaces** (4.0.40, 2026-05-24): `/changelog`, `/tools`, `/ubuntu`, `/playground` and the observability panels, and a document-route MCP.
- **The seven-mineral and seven-heritage colour system** (2026-06-29), then the Experimental Seven, the status colours and the surface ladder on `/tokens`, and the 4.2.0 surface tokens `--pitch`, `--void` and `--wash` (#182).
- A shell with a collapsible sidebar and a ⌘K command palette, a larger footer, per-component Open Graph cards, and privacy and terms pages (2026-07-23 to 2026-07-24).
- Skills distribution, the `@nyuchi/design-cli` package and a Claude Code plugin (#65, 2026-04-27).

### Changed

- **The project became Mzizi** (#100, 2026-05-22): the identity moved from the Nyuchi Design Portal, the licence became Apache-2.0, Stytch and the fundi code were removed from this repository, and design.nyuchi.com 308s to mzizi.dev (4.1.8).
- Nextra was replaced by `@next/mdx` with a dashboard shell (#57), and the landing page and docs shell were split and rebuilt (2026-06-30 to 2026-07-01).
- Dependencies refreshed to latest (#181), and the `postcss` override moved past a high-severity advisory (#180).

### Entries written at the time (2026-04, #43)

These were recorded under Unreleased when they merged, and shipped in this release.

#### Added

- **`LICENSE`:** the repo was previously unlicensed. Added the MIT License with a note that `/api/v1/stats` usage metrics remain under CC BY 4.0.
- **`.github/workflows/lint.yml`:** new required-check workflow with four jobs — `actionlint`, `JSON validity`, `prettier`, `markdownlint` — wired to report under the `lint / <tool>` status names the branch protection rules expect.
- **`.markdownlint-cli2.jsonc`:** explicit markdownlint config so the new job runs with the exact same rules locally and in CI. Existing docs were updated to pass them (blank lines around tables, consistent ordered-list numbering) instead of relaxing the rules.
- **`.claude/skills/README.md`:** install instructions for the three skills (symlink from a local portal clone, copy via `curl`, or pair with the MCP server). The skills themselves are now in proper `---`-frontmatter format, addressing the "make them installable" request.

#### Docs

- **Rewrote `CLAUDE.md`** to match the post-v4.0.26 Supabase-first state (issue #30). Supabase is now documented as the single source of truth for components, docs, brand, architecture, AI instructions, changelog, and fundi; `registry.json` is described as a generated snapshot produced by `pnpm registry:sync` and verified in CI by `pnpm registry:verify`. Directory tree, API table, MCP tools list (18), and pre-commit gates all refreshed. Covered the new `/api/v1/{docs,changelog,fundi,search,ai/instructions,ui/[name]/docs,ui/[name]/versions}` endpoints and the `mukoko://ubuntu` resource.
- **Corrected the 3D frontend architecture description** in `CLAUDE.md` and `public/llms.txt` to match `get_layer_counts()` (issue #46): ten layers across **five** axes — X (L2/L3/L6/L7 composition), Y (L1 tokens / L4 safety / L5 resilience), Z (L8 assurance), Outside (L9 fundi), Documentation (L10). The previous "Outside = docs" / "Meta = templates" wording was wrong.
- **`README.md`:** fixed the MCP config example (`nyuchi-design-portal`, matching `.claude/settings.json`), expanded the tool table to all 18 MCP tools, and refreshed the `/api/v1/` endpoint table.
- **`CONTRIBUTING.md`, `.claude/skills/*`, `.github/pull_request_template.md`:** replaced `registry:build` references with the correct `registry:sync` / `registry:verify` flow and the Supabase-first component authoring steps.

#### Security

- **`/security-review` follow-through (fundi edge function):** added Bearer-token auth on `POST /functions/v1/fundi/heal` matching either `SUPABASE_SERVICE_ROLE_KEY` or an optional `FUNDI_HEAL_TOKEN`; `/heal` now returns 401 without one. Also added a strict allowlist regex (`/^[a-z0-9._-]{1,40}$/i`) on the `scope` field at ingest plus a 200-char cap on `symptom`, so attacker-controlled values can't reach the GitHub label / issue-body sinks malformed.
- **CLAUDE.md §15 rule 22 (new policy):** security findings discovered in any review/audit (`/security-review`, manual, CodeQL, Dependabot, `pnpm audit`) must be fixed in the current PR — never deferred. Codified to prevent the "scope creep / file follow-up issue" pattern that leaves vulnerable code in `main`.
- **4 high + 1 moderate transitive CVEs cleared via `pnpm.overrides`** (caught by audit while applying the policy above): bumped `@xmldom/xmldom` floor to `^0.9.10` (xmldom GHSA-2v35-w6hq-6mfw, GHSA-f6ww-3ggp-fr8h, GHSA-x6wf-f3px-wcqx, GHSA-j759-j44w-7fr8 — XML injection / uncontrolled recursion via `nextra → mathjax → speech-rule-engine → @xmldom/xmldom`); added `uuid: "^14.0.0"` (GHSA-w5hq-g745-h8pq — missing buffer bounds check via `nextra → @theguild/remark-mermaid → mermaid → uuid`).
- Added `pnpm.overrides` for `hono` (→^4.12.14), `dompurify` (→^3.4.0), and `sanitize-html` (→^2.17.3) to clear three moderate CVEs that were blocking the Security Audit CI job and the local pre-commit `pnpm audit` gate. `pnpm audit --audit-level=moderate` now returns clean.
- **Workflow permissions hardening:** every job in `.github/workflows/ci.yml` now declares `permissions: contents: read` explicitly, and a top-level default does the same. Resolves six medium CodeQL `actions/missing-workflow-permissions` findings against `main`.
- **`robots.txt`:** removed the stale `/api/v1/db` `Disallow` (the route no longer exists) and expanded the explicit AI-crawler allow-list — `ClaudeBot`, `Claude-Web`, `anthropic-ai`, `GPTBot`, `ChatGPT-User`, `OAI-SearchBot`, `Googlebot`, `Google-Extended`, `GoogleOther`, `PerplexityBot`, `Perplexity-User`, `FacebookBot`, `Meta-ExternalAgent`, `Meta-ExternalFetcher`, `Applebot`, `Applebot-Extended`, `CCBot`, `cohere-ai`, `Diffbot`, `DuckAssistBot`, `Bytespider`, `YouBot`, `Amazonbot`. The design system is built for AI consumption and the robots file now says so clearly.
- **`SECURITY.md` rewritten** with concrete response timelines, scoped surface, safe-harbour clause for good-faith security research, explicit out-of-scope items, and a reference to the live `/api/v1/changelog` endpoint instead of a hardcoded version.
- **`public/llms.txt` refactored** so every count and version points to a live API endpoint. No hardcoded registry totals remain — crawlers / agents are instructed to fetch `/api/v1/stats` for the authoritative numbers.

#### Changed

- Applied latest patch/minor dependency upgrades per the upgrade-first policy: `next` 16.2.3 → 16.2.4, `typescript` 6.0.2 → 6.0.3, `vitest` 4.1.4 → 4.1.5, `tailwindcss` 4.2.2 → 4.2.4, `@supabase/supabase-js` 2.103.0 → 2.104.0, `@base-ui/react` 1.3.0 → 1.4.1, `typescript-eslint` 8.58.2 → 8.59.0, `pagefind` 1.5.0 → 1.5.2, plus prettier, eslint, postcss, autoprefixer, react-hook-form, shadcn CLI. `vite` / `@vitejs/plugin-react` remain pinned pending vitest@5.

## [4.0.26] - 2026-04-14

### Added

- **5 new Supabase tables** — `ai_instructions`, `documentation_pages`, `changelog`, `component_versions`, `fundi_issues`. Types, query functions, and upserts in `lib/db/{types,index}.ts`.
- **Design tokens via `nyuchi-tokens` component** — new `getDesignTokens()` reads tokens from `components.source_code` where `name='nyuchi-tokens'`. Replaces the legacy `brand_*` path.
- **11 new REST API v1 endpoints** — `/ui/[name]/docs`, `/ui/[name]/versions`, `/search`, `/docs`, `/docs/[slug]`, `/changelog`, `/changelog/[version]`, `/fundi`, `/fundi/[id]`, `/fundi/stats`, `/ai/instructions`, `/ai/instructions/[name]`.
- **Layer breakdown** in `/api/v1/stats` — counts of stable components grouped by `architecture_layer`.
- **6 new MCP tools** — `get_layer_summary`, `get_ai_instructions`, `get_component_links`, `get_changelog`, `get_component_versions`, `get_documentation_page`.
- **MCP system prompt loader** — `loadSystemPrompt()` reads the `nyuchi-mcp-system-prompt` row from `ai_instructions` with a 60s TTL cache and passes it via the server's `instructions` option.

### Fixed

- **#28 — `get_design_tokens`/`get_brand_info` broken tools** — now read from the migrated `nyuchi-tokens` payload (with `getBrandSystem()` fallback) instead of the empty legacy `brand_*` tables.
- **#28 — `scaffold_component` dep detection** — `inferDependencies()` treats `@/*`, `./`, `../` imports as local, so `lucide-react` is never surfaced when source uses `@/lib/icons`.
- **GHSA-q4gf-8mx6-v5v3** — bumped Next.js 16.2.2 → 16.2.3.

### Changed

- **Playground `ComponentGallery`** — split into server + client halves; reads from `getAllComponents()` instead of `registry.json`.
- **`/components/[name]` page** — reads metadata + source from Supabase instead of the filesystem.
- **MCP server version** — `4.0.1` → `4.0.26`; `createMukokoMcpServer()` is now async.
- **`__tests__/api/registry-route.test.ts`** — rewritten to mock the DB client and call the route handler directly (no more `registry.json` file-existence assertions).
- **CLAUDE.md, README.md, public/llms.txt, openapi.yaml, `.claude/skills/*`** — updated counts (294 → 545), version (4.0.1 → 4.0.26), architecture narrative (10-layer 3D model).

## [Unreleased-prior]

### Added

- **Architecture v4.0.1 alignment** — three sources of truth (Supabase, ScyllaDB, Web3 Pod), seven data layers, corrected CouchDB to sync protocol, added Cloudflare Edge layer
- **Brand hierarchy** — bundu ecosystem > nyuchi enterprise > mukoko consumer. 17 mini-apps, 4 substrate, 7 enterprise products, sister brands
- **Mukoko Manifesto integration** — four pillars, five Ubuntu questions, seven covenants, tri-mode (Musha/Basa/Nhaka)
- **Site-wide rebrand** — "nyuchi design portal" naming, design.nyuchi.com domain, all 100+ files updated
- **Nyuchi Design Portal** — full developer documentation portal (71 pages)
  - /docs — Getting started, installation, theming, dark mode, CLI, changelog
  - /components/[name] — Dynamic per-component documentation pages
  - /blocks — Dashboard, authentication, sidebar block documentation
  - /charts — 7 chart type guides with mineral-themed examples
  - /foundations — Accessibility, i18n, layout, typography, motion
  - /design — Token reference, icons
  - /content — Writing guidelines, error messages, inclusive language
  - /patterns — Dashboard, auth, mobile-first, resource layouts
  - /registry — Consuming, contributing, schema, MCP docs
- **DB-first architecture** — all API routes read from Supabase
  - 19 database tables (components, brand, architecture, blocks, portal_pages)
  - Zero hardcoded fallbacks — proper 503 when DB not configured
  - Seed script populates DB from lib/brand.ts and lib/architecture.ts
- **MCP server consolidation** — single URL-based server at /mcp
  - Removed duplicate stdio server in mcp/ directory
  - All data read from Supabase
- **87 new UI components** (82 → 169 total)
  - Chat & Messaging: chat-bubble, chat-list, chat-input, chat-layout, typing-indicator, message-thread, reaction-picker
  - AI & Chatbot: ai-chat, prompt-input, streaming-text, ai-feedback, ai-response-card, source-citation, suggested-prompts
  - Forms: phone-input, tag-input, date-range-picker, time-picker, rich-text-editor, code-editor, color-picker, address-input, transfer-list, number-input, mention-input, autocomplete
  - Data Display: tree-view, kanban-board, virtual-list, property-list, json-viewer, schema-viewer, description-list
  - User & Profile: user-card, avatar-group, profile-header, activity-feed, notification-list
  - E-commerce: product-card, price-display, cart-item, order-summary, payment-method-card, subscription-card, invoice-row
  - Calendar: calendar-week-view, calendar-day-view, event-card, time-slot-picker, agenda-view
  - Productivity: todo-item, checklist, note-card, comment-thread, drag-handle, mention-input
  - Developer: api-key-display, webhook-card, env-editor, code-tabs, code-block, endpoint-card, log-viewer
  - Security: permission-badge, role-selector, mfa-setup, session-list, audit-log-entry
  - Content: markdown-renderer, lightbox, video-player, audio-player, file-preview
  - Navigation: stepper, app-switcher, bottom-sheet, mega-menu
  - Layout: page-header, section-header, settings-layout, split-view, masonry-grid, sticky-bar, infinite-scroll, pull-to-refresh
  - Feedback: announcement-bar, cookie-consent, password-strength, onboarding-tour, changelog-entry, maintenance-page
- **70 chart example blocks** — area (10), bar (10), line (10), pie (11), radar (14), radial (6), tooltip (9)
- **35 page blocks** — dashboard, 5 login, 5 signup, 16 sidebar, profile-page, profile-settings, onboarding-flow, error-page, empty-state, notification-center, search-results, command-center
- **Updated header navigation** — Docs, Components, Blocks, Charts, Brand, Foundations, Patterns, Architecture

### Changed

- All API routes now require Supabase — return 503 with setup instructions if not configured
- global-error.tsx uses design system tokens instead of hardcoded hex colors
- Registry items: 94 → 294 (169 UI + 3 hooks + 11 lib + 70 chart blocks + 35 page blocks + 6 standard blocks)
- Updated all packages to latest versions including major bumps:
  - Recharts 2 → 3, Sonner 1 → 2, Zod 3 → 4, TypeScript 5 → 6
  - Lucide-react 0.x → 1.x, shadcn 2 → 4, @hookform/resolvers 3 → 5
  - react-resizable-panels 2 → 4, @vercel/analytics 1 → 2

### Removed

- mcp/ directory (duplicate stdio server package)
- Hardcoded fallback patterns in all API routes
- Filesystem reads (registry.json, fs.readFileSync) from API routes

## [4.0.1] - 2026-03-09

### Added

- **Brand documentation hub** replacing legacy assets.nyuchi.com
  - `/brand` — Ecosystem overview (bundu, nyuchi, mukoko, shamwari, nhimbe)
  - `/brand/colors` — Five African Minerals palette with interactive swatches
  - `/brand/components` — Component visual specifications
  - `/brand/guidelines` — Typography, spacing, accessibility, voice & tone
- **Brand API** at `GET /api/brand` — complete brand system as JSON (v4.0.1)
- **Brand data module** (`lib/brand.ts`) — single source of truth for all brand data
- **Brand components** — ColorSwatch, TokenTable, MineralStrip, BrandCard, TypeScale, SpacingScale
- **Skeleton loading states** for brand pages
- **Test infrastructure** — Vitest with 67 tests across 6 test files
  - Brand data integrity tests (minerals, ecosystem, accessibility)
  - API route tests (brand API, registry validation)
  - Component rendering tests (BrandCard, MineralStrip, ColorSwatch, etc.)
  - Navigation tests (header links)
- **GitHub Actions CI** — lint, typecheck, test, build on PRs and pushes
- **GitHub Actions Claude Review** — AI code review on every PR using `anthropics/claude-code-action@v1`
- **GitHub Actions Release** — automated releases on version tags
- **ESLint configuration** — flat config (`eslint.config.mjs`) with typescript-eslint
- **Repository documentation** — README, CONTRIBUTING, SECURITY, CHANGELOG, issue templates

### Changed

- Header navigation — added "Brand" link
- Footer — added Brand section links, bumped version to v4.0.1
- Wordmark sizing — increased from `text-sm` to `text-xl` to match icon height
- Package name — `my-project` → `design-portal`
- Package version — `0.1.0` → `4.0.1`
- CLAUDE.md — comprehensive update with testing, CI/CD, versioning, brand documentation sections

### Design Standards

- Touch targets: 48px minimum (up from 44px)
- Accessibility: APCA 3.0 AAA (replacing WCAG AAA 7:1)
- Mineral strip replaces the legacy flag strip
- Noto Sans (not Plus Jakarta Sans) as the canonical body font

## [6.0.0] - Prior

Legacy version served from assets.nyuchi.com. Brand documentation only, no component registry.
