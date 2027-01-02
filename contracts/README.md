# Component contracts

Owner decision, 2026-10-04: "the components should also be updated, same as the mzizi language — every component should have a contract." This directory holds those contracts, one machine-readable file per component. Tracking: [#404](https://github.com/mzizi-dev/mzizi-registry/issues/404).

Four families, all in one format. **One build for each new part** (owner, 2027-01-01): it is written once, in Rust, and an Astro or a React page asks for it by its contract's name and props, with no second copy of the markup. Its rules, where it has any, are in `mzizi-rs/crates/mzizi-core`. `AGENTS.md` says how. The Astro and React builds that were here before stay until the owner says which go. Every contract has an Astro build in this registry, and where builds disagree on the look, the Astro design is the contract unless the owner decides otherwise. Each contract's Astro build sits beside its React build (`components/registry/n<N>-*/<name>.astro` and `.tsx`), and some have a Rust build too:

- `app/`: the 60 server-rendered app components. Together they are the **Mzizi Dashboard Standard**, the one dashboard design for every product in the Bundu ecosystem, with each brand's mineral as an overlay ([docs.mzizi.dev/patterns/dashboard-standard](https://docs.mzizi.dev/patterns/dashboard-standard)).
- `discover/`: the **Mzizi Discover Standard** ([below](#the-discover-standard-discover)), with its detail pattern.
- `site/`: the marketing-site components (hero, sections, container, breadcrumb, head metadata, icons, the mineral strip).
- `lib/`: the non-visual libraries (N5 resilience: circuit breaker, breaker set, retry, bulkhead, rate limiter, fallback chain, last good answer, deadline; N8: the chaos engine), in their own format (`schema/lib-contract.schema.json`): config, operations, and named invariants each held by a test in the implementing crate, plus the shared vectors in `__tests__/fixtures/resilience/`. `mzizi-rs/crates/mzizi-resilience/tests/contract.rs` fails if a contract names a test or fixture that does not exist. **Every new build starts from its contract**, library or component (owner, 2026-10-31).
- `ui/`: registry primitives in every format (button, card, input, label, alert, skeleton, status badge, native select, segmented control, toaster, safe-area frame, markdown renderer, device code), and the Kweli Address primitives (address code, address share card with QR, the "deliver to" address selector, the private-address row), the parts of a pay page (order summary, payment method picker, payment status, payment receipt, saved payment method) and of a plan (plan picker, subscription status, invoice, usage meter), the ticket card of an event (`mzizi-registration-card`), what lies on a map (zoom, time slider, sheet), the trust meter (`mzizi-trust-meter`) and the verified badge (`mzizi-verified-badge`). Where a Dashboard Standard build of the same primitive exists, it is `app-<name>` (`app-button.astro` / `app-button.tsx`) and keeps `app/<name>`; the registry primitive `<name>` keeps `ui/<name>`, and each lists the other under `related`.

**One contract per component, whatever the language** (owner, 2026-10-05; [#427](https://github.com/mzizi-dev/mzizi-registry/issues/427)). The contract is the only place a component's clauses, checks and density are written, and every format is held to that one file. Where a `contract`-identity `.rs` needs the clauses inline (`pub const CONTRACT`, which its crate exports), `pnpm contracts:sync` writes them from here and `pnpm contracts:sync:check` fails CI if the copy drifts; the `.rs` never carries contract text of its own.

`@bundu/ui` (`mzizi-dev/bundu-sdk`) is built from these files at a pinned registry commit (`pnpm registry:sync` there), and its CI fails if the package drifts from the registry.

## What a contract is

`schema/component-contract.schema.json` is the format. Each `<family>/<name>.contract.json` is versioned on its own (`version`, semver: major when a clause, prop, slot or state is removed or narrowed; minor when one is added; patch for prose) and states:

| Field                 | What it holds                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| --------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `props`, `slots`      | Every prop with its TypeScript type, whether it is required, its default and its closed set of values; every slot and what it is for.                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| `behaviour`           | What the component does, in sentences.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| `states`              | Named fixtures: props (`{"$url": "…"}` is a URL) and slot HTML. `default` is required. Every runner renders every state.                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| `accessibility`       | Roles, keyboard, focus and ARIA, and the WCAG 2.2 criteria it is built to meet.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| `density`             | Heights in px for a fine pointer and a coarse one (touch), read from the rendered classes by the spacing scale, or from a size role (`h-control`, `h-field`…: 49px coarse, desktop density fine; every control keeps a 45px touch hit region and a 24px desktop one (owner 2026-11-19), the Bundu floor; the table is `ROLE_HEIGHTS` in `runner.ts`).                                                                                                                                                                                                                 |
| spacing (not a field) | Every contract is also held to the spacing floor (#617), with no field to write: `evaluateSpacing` reads every element of every rendered state and fails a `gap-*` under 7px between two children, padding under 14px on an element with text of its own and an edge, a negative margin on a text container, or a tight `leading-*` on body copy. `SPACING_GAPS` in `runner.ts` pins the exceptions with reasons; `contracts/spacing-cases.json` is the table the Rust evaluator answers identically; `contracts/spacing-geometry.json` specifies the rendered guard. |
| `theming`             | The semantic tokens it reads, what a brand overlay changes (only colour: `--primary`, `--ring`, the shell's `--app-accent`, and the mark), and the status colours it may name.                                                                                                                                                                                                                                                                                                                                                                                        |
| `noJs`                | `none` (no script) or `enhancement` (one script; everything in `without` works when it does not run).                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| `responsive`          | Its rules from 320px up.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| `contract`            | A `contract … end` block in the Mzizi language's clause grammar ([`mzizi-dev/mzizi` RFC-0006 and RFC-0010](https://github.com/mzizi-dev/mzizi/tree/main/design)), the subset that applies to rendered markup.                                                                                                                                                                                                                                                                                                                                                         |
| `checks`              | Assertions on the rendered markup by CSS selector: a count, a minimum, absence, attributes, text.                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| `implementations`     | The Astro export, and the React (`.tsx`) and Rust (`.rs`) registry items that implement the same contract, or `null`. `related` lists items with a similar purpose and a different contract.                                                                                                                                                                                                                                                                                                                                                                          |
| `gaps`                | Where the current build falls short of the standard, recorded rather than hidden.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |

The clause subset: subjects `slot`, `role`, `label`, `class` and `portal` (the root element's attribute), `<element> "<text>"` (with `min_height`), `uses <data-slot>`, and `when <state> …`; predicates `is`, `contains`, `has`, `not_empty`, `in`, `uses "--token"`, `min_height` and `shows`, and `not` before any value predicate. `contains "<s>"` is a substring; `has "<token>"` is one whole whitespace-separated class token, so `class has "line-through"` is not satisfied by `hover:line-through` or `line-through-x`. `not` negates one predicate: `class not contains "line-through"` (no `line-through` anywhere in the class, variants included) or `class not has "uppercase"`. Clauses name behaviour and token roles, never a mineral, a colour value or a size, so a brand that switches N1 tokens keeps passing its contracts. Every operand is quoted, and a predicate takes exactly the operands it names: an unquoted operand (`is a`), an extra one (`is "a" "b"`) or, for `in`, none at all cannot be evaluated. `contracts/runner.ts` and `mzizi-rs/crates/mzizi-roots/src/contract.rs` evaluate the same grammar and give every predicate the same verdict, malformed ones included (`__tests__/contracts/fixtures/predicates.json` holds both to one table), and `not` of a predicate a runner cannot evaluate (or of an attribute the element does not carry) fails rather than passes. As in the language, **a clause, check or density row that a runner cannot evaluate fails**: an unevaluable contract must never read as a passing one (RFC-0006, FM-12).

## How contracts are checked

Every format that exists is tested against the contract, here:

- **Astro (every contract).** `__tests__/astro/contracts.test.ts` (`pnpm test:astro`) renders each contract's `.astro` (`implementations.astro.registry`) in every state through Astro's container API, with no framework renderer registered, and evaluates the clauses, checks, density and the brand-overlay rule, the no-JS rule, and that the `.astro` file's props and slots are exactly the contract's. It also fails if a registry `.astro` implements no contract.
- **React (every contract).** Where `implementations.tsx.identity` is `contract`, `__tests__/contracts/tsx-contracts.test.tsx` renders the `.tsx` in every state (react-dom/server) and holds it to the whole contract with the same runner, `runner.ts`. Its header documents how a contract maps onto React props (`class` → `className`, named slots → camelCase props, `requestUrl` where Astro reads the request). The seven app primitives' `.tsx` are the registry's own `button`, `badge`, `card`, `alert`, `input`, `label` and `skeleton`: they keep the registry's variants and share only the identity their contract names (`slot`, `slot+role` or `slot+variants`), which `__tests__/contracts/contracts.test.tsx` checks.
- **Rust (where it exists).** `contracts.test.tsx` checks each declared `.rs` sibling emits the same `data-slot`, variants and role; the suites in `mzizi-rs/crates/mzizi-roots/tests/` check each `.rs` against its `.tsx`. Where `implementations.rs.identity` is `contract`, `mzizi-rs/crates/mzizi-roots/tests/contracts.rs` (and `contracts_styled.rs`, for the classes) renders the `.rs` in every state (server-side render) and holds it to the whole contract (every clause, check and density row) through the shared evaluator in `mzizi-rs/crates/mzizi-roots/src/contract.rs`.
- **The package.** `mzizi-dev/bundu-sdk` ships a copy of this directory and of `runner.ts` in `@bundu/ui` and runs the same contracts against the built package. Never edit the copies there: change them here and bump that repo's registry pin.

## Coverage

`identity` is what a sibling shares with the contract: the whole `contract`, or only `slot`, `slot+role` or `slot+variants`. `—` means there is no implementation of this contract in that language yet.

| Contract                     | Component            | Node | Version | Astro `.astro`              | React `.tsx`                         | Rust `.rs`                             |
| ---------------------------- | -------------------- | ---- | ------- | --------------------------- | ------------------------------------ | -------------------------------------- |
| `app/app-shell`              | AppShell             | N7   | 1.6.0   | `app-shell`                 | `app-shell` (contract)               | `app-shell` (contract)                 |
| `app/header`                 | Header               | N7   | 1.2.0   | `mzizi-header`              | —                                    | `mzizi-header` (contract)              |
| `app/bottom-nav`             | BottomNav            | N7   | 1.4.0   | `mzizi-bottom-nav`          | —                                    | `mzizi-bottom-nav` (contract)          |
| `app/update-prompt`          | UpdatePrompt         | N7   | 1.2.0   | `mzizi-update-prompt`       | `mzizi-update-prompt` (slot)         | `mzizi-update-prompt` (contract)       |
| `app/side-nav`               | SideNav              | N7   | 1.2.1   | `app-side-nav`              | `app-side-nav` (contract)            | `app-side-nav` (contract)              |
| `app/workspace-switcher`     | WorkspaceSwitcher    | N7   | 1.0.0   | `app-workspace-switcher`    | `app-workspace-switcher` (contract)  | —                                      |
| `app/quick-search`           | QuickSearch          | N7   | 1.2.0   | `app-quick-search`          | `app-quick-search` (contract)        | `app-quick-search` (contract)          |
| `app/command-palette`        | CommandPalette       | N7   | 1.0.0   | `app-command-palette`       | `app-command-palette` (contract)     | —                                      |
| `app/top-bar-action`         | TopBarAction         | N7   | 1.0.0   | `app-top-bar-action`        | `app-top-bar-action` (contract)      | —                                      |
| `app/page-header`            | PageHeader           | N2   | 1.2.0   | `app-page-header`           | `app-page-header` (contract)         | `app-page-header` (contract)           |
| `app/toolbar`                | Toolbar              | N2   | 1.0.0   | `app-toolbar`               | `app-toolbar` (contract)             | —                                      |
| `app/toolbar-menu`           | ToolbarMenu          | N2   | 1.0.0   | `app-toolbar-menu`          | `app-toolbar-menu` (contract)        | —                                      |
| `app/stat-tiles`             | StatTiles            | N2   | 1.0.0   | `app-stat-tiles`            | `app-stat-tiles` (contract)          | —                                      |
| `app/stat-tile`              | StatTile             | N2   | 1.0.1   | `app-stat-tile`             | `app-stat-tile` (contract)           | —                                      |
| `app/info-tip`               | InfoTip              | N2   | 1.0.0   | `app-info-tip`              | `app-info-tip` (contract)            | —                                      |
| `app/empty-state`            | EmptyState           | N2   | 1.1.0   | `app-empty-state`           | `app-empty-state` (contract)         | —                                      |
| `app/brand-mark`             | BrandMark            | N3   | 1.6.0   | `app-brand-mark`            | `app-brand-mark` (contract)          | `app-brand-mark` (contract)            |
| `app/data-table`             | DataTable            | N2   | 1.3.0   | `app-data-table`            | `app-data-table` (contract)          | `app-data-table` (contract)            |
| `app/plan-summary`           | PlanSummary          | N3   | 1.1.0   | `app-plan-summary`          | `app-plan-summary` (contract)        | —                                      |
| `app/tier-status`            | TierStatus           | N3   | 1.2.0   | `app-tier-status`           | `app-tier-status` (contract)         | —                                      |
| `app/confirm-action`         | ConfirmAction        | N2   | 1.0.0   | `app-confirm-action`        | `app-confirm-action` (contract)      | —                                      |
| `app/filter-bar`             | FilterBar            | N2   | 1.1.0   | `app-filter-bar`            | `app-filter-bar` (contract)          | —                                      |
| `app/pagination`             | Pagination           | N2   | 1.1.0   | `app-pagination`            | `app-pagination` (contract)          | `app-pagination` (contract)            |
| `app/detail-panel`           | DetailPanel          | N2   | 1.1.0   | `app-detail-panel`          | `app-detail-panel` (contract)        | `app-detail-panel` (contract)          |
| `app/form-layout`            | FormLayout           | N2   | 1.2.0   | `app-form-layout`           | `app-form-layout` (contract)         | `app-form-layout` (contract)           |
| `app/form-field`             | FormField            | N2   | 1.4.0   | `app-form-field`            | `app-form-field` (contract)          | `app-form-field` (contract)            |
| `app/state-message`          | StateMessage         | N2   | 1.2.0   | `app-state-message`         | `app-state-message` (contract)       | `app-state-message` (contract)         |
| `app/toast`                  | Toast                | N2   | 1.0.0   | `app-toast`                 | `app-toast` (contract)               | —                                      |
| `app/account-menu`           | AccountMenu          | N7   | 1.0.0   | `app-account-menu`          | `app-account-menu` (contract)        | —                                      |
| `app/account-panel`          | AccountPanel         | N7   | 1.0.0   | `app-account-panel`         | `app-account-panel` (contract)       | `app-account-panel` (contract)         |
| `app/tab-nav`                | TabNav               | N7   | 1.2.0   | `app-tab-nav`               | `app-tab-nav` (contract)             | `app-tab-nav` (contract)               |
| `app/notice`                 | Notice               | N7   | 1.0.0   | `app-notice`                | `app-notice` (contract)              | `app-notice` (contract)                |
| `app/bar-chart`              | BarChart             | N2   | 1.4.0   | `app-bar-chart`             | `app-bar-chart` (contract)           | `app-bar-chart` (contract)             |
| `app/button`                 | Button               | N2   | 1.1.1   | `app-button`                | `app-button` (contract)              | —                                      |
| `app/badge`                  | Badge                | N2   | 1.0.0   | `badge`                     | `badge` (slot+variants)              | `badge` (slot+variants)                |
| `app/card`                   | Card                 | N2   | 1.0.0   | `app-card`                  | `app-card` (contract)                | —                                      |
| `app/alert`                  | Alert                | N2   | 1.1.1   | `app-alert`                 | `app-alert` (contract)               | —                                      |
| `app/input`                  | Input                | N2   | 1.0.0   | `app-input`                 | `app-input` (contract)               | —                                      |
| `app/label`                  | Label                | N2   | 1.0.0   | `app-label`                 | `app-label` (contract)               | —                                      |
| `app/skeleton`               | Skeleton             | N2   | 1.0.0   | `app-skeleton`              | `app-skeleton` (contract)            | —                                      |
| `app/money`                  | Money                | N3   | 1.1.0   | `app-money`                 | `app-money` (contract)               | `app-money` (contract)                 |
| `app/profile-card`           | ProfileCard          | N3   | 1.0.0   | `mzizi-profile-card`        | —                                    | `mzizi-profile-card` (contract)        |
| `app/profile-tabs`           | ProfileTabs          | N3   | 1.1.0   | `mzizi-profile-tabs`        | —                                    | `mzizi-profile-tabs` (contract)        |
| `app/profile-page`           | ProfilePage          | N6   | 1.1.0   | `mzizi-profile-page-layout` | —                                    | `mzizi-profile-page-layout` (contract) |
| `app/settings-group`         | SettingsGroup        | N3   | 1.0.0   | `mzizi-settings-group`      | `mzizi-settings-group` (contract)    | `mzizi-settings-group` (contract)      |
| `app/settings-row`           | SettingsRow          | N3   | 1.0.0   | `mzizi-settings-row`        | `mzizi-settings-row` (contract)      | `mzizi-settings-row` (contract)        |
| `app/pick-list`              | PickList             | N2   | 1.0.0   | `mzizi-pick-list`           | `mzizi-pick-list` (contract)         | —                                      |
| `app/plugin-item`            | PluginItem           | N3   | 1.0.0   | `mzizi-plugin-item`         | `mzizi-plugin-item` (contract)       | —                                      |
| `app/chat-message`           | ChatMessage          | N3   | 1.0.0   | `mzizi-chat-message`        | `mzizi-chat-message` (contract)      | `mzizi-chat-message` (contract)        |
| `app/message-box`            | MessageBox           | N3   | 1.0.0   | `mzizi-message-box`         | `mzizi-message-box` (contract)       | —                                      |
| `app/search-field`           | SearchField          | N2   | 1.1.0   | `mzizi-search-field`        | `mzizi-search-field` (contract)      | —                                      |
| `app/task-item`              | TaskItem             | N3   | 1.1.0   | `mzizi-task-item`           | `mzizi-task-item` (contract)         | `mzizi-task-item` (contract)           |
| `app/task-column`            | TaskColumn           | N3   | 1.0.0   | `mzizi-task-column`         | `mzizi-task-column` (contract)       | `mzizi-task-column` (contract)         |
| `app/side-panel`             | SidePanel            | N2   | 1.1.0   | `mzizi-side-panel`          | `mzizi-side-panel` (contract)        | —                                      |
| `app/action-menu`            | ActionMenu           | N2   | 1.1.0   | `mzizi-action-menu`         | `mzizi-action-menu` (contract)       | —                                      |
| `app/icon-picker`            | IconPicker           | N2   | 1.0.0   | `mzizi-icon-picker`         | `mzizi-icon-picker` (contract)       | —                                      |
| `app/copy-button`            | CopyButton           | N2   | 1.0.0   | `mzizi-copy-button`         | `mzizi-copy-button` (contract)       | —                                      |
| `app/error-page`             | ErrorPage            | N6   | 1.0.0   | `mzizi-error-page`          | `mzizi-error-page` (contract)        | `mzizi-error-page` (contract)          |
| `app/connection-notice`      | ConnectionNotice     | N5   | 1.0.0   | `mzizi-connection-notice`   | `mzizi-connection-notice` (contract) | `mzizi-connection-notice` (contract)   |
| `app/section-error-boundary` | SectionErrorBoundary | N5   | 1.1.0   | `section-error-boundary`    | `section-error-boundary` (slot+role) | `section-error-boundary` (contract)    |
| `app/settings-layout`        | SettingsLayout       | N3   | 1.0.0   | `settings-layout`           | —                                    | `settings-layout` (contract)           |
| `app/search-view`            | SearchView           | N3   | 1.0.0   | `mzizi-search-view`         | —                                    | `mzizi-search-view` (contract)         |
| `app/profile-parts`          | ProfileParts         | N3   | 1.0.0   | `mzizi-profile-parts`       | —                                    | `mzizi-profile-parts` (contract)       |
| `app/badge-display`          | BadgeDisplay         | N3   | 1.0.0   | `mzizi-badge-display`       | —                                    | `mzizi-badge-display` (contract)       |
| `app/app-switcher`           | AppSwitcher          | N7   | 1.0.0   | `app-switcher`              | —                                    | `app-switcher` (contract)              |
| `app/footer`                 | MziziFooter          | N7   | 1.0.0   | `mzizi-footer`              | —                                    | `mzizi-footer` (contract)              |

### The Discover Standard (`discover/`)

One design for every public discover and browse page in the Mukoko family (circles, news, events, weather, and the super-app on the web), and for the page of one item reached from them (the detail pattern: DetailHero, DiscoverBreadcrumb, MetaList, DetailActions and RelatedRail). Tracking: [#413](https://github.com/mzizi-dev/mzizi-registry/issues/413). Published at [docs.mzizi.dev/patterns/discover-standard](https://docs.mzizi.dev/patterns/discover-standard) and [docs.mzizi.dev/patterns/discover-detail](https://docs.mzizi.dev/patterns/discover-detail).

| Contract                    | Component          | Node | Version | Astro `.astro`            | React `.tsx`                         | Rust `.rs`                           |
| --------------------------- | ------------------ | ---- | ------- | ------------------------- | ------------------------------------ | ------------------------------------ |
| `discover/discover-shell`   | DiscoverShell      | N7   | 1.2.0   | `discover-shell`          | `discover-shell` (contract)          | —                                    |
| `discover/discover-meta`    | DiscoverMeta       | N3   | 1.0.0   | `discover-meta`           | `discover-meta` (contract)           | `discover-meta` (contract)           |
| `discover/discover-hero`    | DiscoverHero       | N3   | 2.1.0   | `discover-hero`           | `discover-hero` (contract)           | `discover-hero` (contract)           |
| `discover/discover-search`  | DiscoverSearch     | N3   | 1.1.0   | `discover-search`         | `discover-search` (contract)         | `discover-search` (contract)         |
| `discover/category-chips`   | CategoryChips      | N3   | 2.0.0   | `discover-category-chips` | `discover-category-chips` (contract) | `discover-category-chips` (contract) |
| `discover/category-chip`    | CategoryChip       | N3   | 2.0.0   | `discover-category-chip`  | `discover-category-chip` (contract)  | `discover-category-chip` (contract)  |
| `discover/discover-section` | DiscoverSection    | N3   | 1.1.0   | `discover-section`        | `discover-section` (contract)        | `discover-section` (contract)        |
| `discover/result-grid`      | ResultGrid         | N3   | 1.2.0   | `discover-result-grid`    | `discover-result-grid` (contract)    | `discover-result-grid` (contract)    |
| `discover/discover-card`    | DiscoverCard       | N3   | 1.3.0   | `discover-card`           | `discover-card` (contract)           | `discover-card` (contract)           |
| `discover/load-more`        | LoadMore           | N3   | 1.0.0   | `discover-load-more`      | `discover-load-more` (contract)      | —                                    |
| `discover/open-in-app`      | OpenInApp          | N3   | 1.2.0   | `discover-open-in-app`    | `discover-open-in-app` (contract)    | —                                    |
| `discover/breadcrumb`       | DiscoverBreadcrumb | N3   | 1.0.0   | `discover-breadcrumb`     | `discover-breadcrumb` (contract)     | `discover-breadcrumb` (contract)     |
| `discover/detail-actions`   | DetailActions      | N3   | 1.2.0   | `discover-detail-actions` | `discover-detail-actions` (contract) | `discover-detail-actions` (contract) |
| `discover/detail-hero`      | DetailHero         | N3   | 1.2.0   | `discover-detail-hero`    | `discover-detail-hero` (contract)    | `discover-detail-hero` (contract)    |
| `discover/meta-list`        | MetaList           | N3   | 1.2.0   | `discover-meta-list`      | `discover-meta-list` (contract)      | `discover-meta-list` (contract)      |
| `discover/related-rail`     | RelatedRail        | N3   | 1.0.0   | `discover-related-rail`   | `discover-related-rail` (contract)   | —                                    |

Every Discover component also works in a server-filled shell (an Astro page built once with `{{placeholders}}` and filled by a server, as circles.mukoko.com's Rust Worker does): text props are plain strings, empty text hides itself, and state switches are attributes styled by classes. Each contract has a `template` state where that matters.

**Open in Mukoko.** `open-in-app` (1.1.0) and `detail-actions` link to one canonical universal link, `https://mukoko.com/open/<service>/<id>`, built by `discover-open-link.ts` (`openInMukokoUrl`). The Mukoko apps claim `mukoko.com/open/*` through iOS universal links and Android app links; on the web, the `/open/*` resolver in `mukoko-dev/super-app-web` sends the reader to that service's page for the item. An explicit `href` is kept only as an override.

### The marketing-site family (`site/`)

| Contract              | Component     | Node | Version | Astro `.astro`        | React `.tsx`                     | Rust `.rs`                       |
| --------------------- | ------------- | ---- | ------- | --------------------- | -------------------------------- | -------------------------------- |
| `site/breadcrumb`     | Breadcrumb    | N3   | 1.0.0   | `site-breadcrumb`     | `site-breadcrumb` (contract)     | `site-breadcrumb` (contract)     |
| `site/container`      | Container     | N3   | 1.0.1   | `site-container`      | `site-container` (contract)      | —                                |
| `site/head-meta`      | HeadMeta      | N3   | 1.0.0   | `site-head-meta`      | `site-head-meta` (contract)      | `site-head-meta` (contract)      |
| `site/hero`           | Hero          | N3   | 1.0.1   | `site-hero`           | `site-hero` (contract)           | —                                |
| `site/icon`           | Icon          | N1   | 1.1.0   | `site-icon`           | `site-icon` (contract)           | `site-icon` (contract)           |
| `site/mineral-strip`  | MineralStrip  | N3   | 1.2.0   | `site-mineral-strip`  | `site-mineral-strip` (contract)  | `site-mineral-strip` (contract)  |
| `site/section`        | Section       | N3   | 1.0.1   | `site-section`        | `site-section` (contract)        | —                                |
| `site/section-header` | SectionHeader | N3   | 1.0.0   | `site-section-header` | `site-section-header` (contract) | `site-section-header` (contract) |
| `site/social-icon`    | SocialIcon    | N3   | 1.0.0   | `site-social-icon`    | `site-social-icon` (contract)    | `site-social-icon` (contract)    |

### Registry primitives (`ui/`)

Each registry primitive's one contract, for its `.astro`, `.tsx` and `.rs`. Where a build is marked `contract` it keeps the whole contract; the older ports share only what their `identity` says, or nothing yet (`—`), and their contracts list the divergences and gaps.

| Contract                    | Component             | Node | Version | Astro `.astro`              | React `.tsx`                         | Rust `.rs`                             |
| --------------------------- | --------------------- | ---- | ------- | --------------------------- | ------------------------------------ | -------------------------------------- |
| `ui/alert`                  | Alert                 | N2   | 1.0.0   | `alert`                     | `alert` (contract)                   | `alert` (contract)                     |
| `ui/button`                 | Button                | N2   | 1.0.0   | `button`                    | `button` (contract)                  | `button` (contract)                    |
| `ui/card`                   | Card                  | N2   | 1.1.0   | `card`                      | `card` (contract)                    | `card` (contract)                      |
| `ui/device-code`            | DeviceCode            | N3   | 1.1.0   | `device-code`               | `device-code` (contract)             | `device-code` (contract)               |
| `ui/input`                  | Input                 | N2   | 1.0.0   | `input`                     | `input` (contract)                   | `input` (contract)                     |
| `ui/label`                  | Label                 | N2   | 1.0.0   | `label`                     | `label` (contract)                   | `label` (contract)                     |
| `ui/markdown-renderer`      | MarkdownRenderer      | N3   | 1.3.1   | `markdown-renderer`         | `markdown-renderer` (contract)       | `markdown-renderer` (contract)         |
| `ui/native-select`          | NativeSelect          | N2   | 2.0.0   | `native-select`             | `native-select` (contract)           | —                                      |
| `ui/safe-area-frame`        | SafeAreaFrame         | N3   | 1.0.1   | `safe-area-frame`           | `safe-area-frame` (contract)         | `safe-area-frame` (contract)           |
| `ui/segmented-control`      | SegmentedControl      | N2   | 1.1.0   | `segmented-control`         | `segmented-control` (contract)       | —                                      |
| `ui/skeleton`               | Skeleton              | N2   | 1.0.0   | `skeleton`                  | `skeleton` (contract)                | `skeleton` (contract)                  |
| `ui/status-badge`           | StatusBadge           | N2   | 2.0.0   | `status-badge`              | `status-badge` (contract)            | `status-badge` (contract)              |
| `ui/toaster`                | Toaster               | N2   | 1.1.0   | `toaster`                   | `toaster` (contract)                 | —                                      |
| `ui/address-code`           | AddressCode           | N3   | 1.0.0   | `address-code`              | `address-code` (contract)            | —                                      |
| `ui/address-private-row`    | AddressPrivateRow     | N3   | 1.0.0   | `address-private-row`       | `address-private-row` (contract)     | —                                      |
| `ui/address-selector`       | AddressSelector       | N3   | 1.0.0   | `address-selector`          | `address-selector` (contract)        | —                                      |
| `ui/address-share-card`     | AddressShareCard      | N3   | 1.1.0   | `address-share-card`        | `address-share-card` (contract)      | —                                      |
| `ui/mzizi-trust-meter`      | MziziTrustMeter       | N3   | 2.2.0   | `mzizi-trust-meter`         | `mzizi-trust-meter` (contract)       | —                                      |
| `ui/mzizi-verified-badge`   | MziziVerifiedBadge    | N3   | 1.2.0   | `mzizi-verified-badge`      | `mzizi-verified-badge` (contract)    | `mzizi-verified-badge` (contract)      |
| `ui/order-summary`          | OrderSummary          | N3   | 1.1.0   | `order-summary`             | `order-summary` (contract)           | `order-summary` (contract)             |
| `ui/payment-method-picker`  | PaymentMethodPicker   | N3   | 1.1.0   | `payment-method-picker`     | `payment-method-picker` (contract)   | `payment-method-picker` (contract)     |
| `ui/map-zoom`               | MapZoomControls       | N3   | 1.0.0   | `map-zoom`                  | `map-zoom` (contract)                | `map-zoom` (contract)                  |
| `ui/timeline-scrubber`      | TimelineScrubber      | N3   | 1.1.0   | `mzizi-timeline-scrubber`   | `mzizi-timeline-scrubber` (contract) | `mzizi-timeline-scrubber` (contract)   |
| `ui/map-sheet`              | MapSheet              | N3   | 1.0.0   | `mzizi-map-sheet`           | `mzizi-map-sheet` (contract)         | `mzizi-map-sheet` (contract)           |
| `ui/payment-status`         | PaymentStatus         | N3   | 1.0.0   | `payment-status`            | `payment-status` (contract)          | `payment-status` (contract)            |
| `ui/payment-receipt`        | PaymentReceipt        | N3   | 1.1.0   | `payment-receipt`           | `payment-receipt` (contract)         | `payment-receipt` (contract)           |
| `ui/registration-card`      | RegistrationCard      | N3   | 1.1.0   | `mzizi-registration-card`   | —                                    | `mzizi-registration-card` (contract)   |
| `ui/rsvp-button`            | RsvpButton            | N3   | 1.1.0   | `mzizi-rsvp-button`         | —                                    | `mzizi-rsvp-button` (contract)         |
| `ui/ticket-card`            | TicketCard            | N3   | 1.1.0   | `mzizi-ticket-card`         | —                                    | `mzizi-ticket-card` (contract)         |
| `ui/programme-item`         | ProgrammeItem         | N3   | 1.0.0   | `mzizi-programme-item`      | —                                    | `mzizi-programme-item` (contract)      |
| `ui/place-card`             | PlaceCard             | N3   | 1.0.0   | `mzizi-place-card`          | —                                    | `mzizi-place-card` (contract)          |
| `ui/listing-card`           | ListingCard           | N3   | 1.1.0   | `mzizi-listing-card`        | —                                    | `mzizi-listing-card` (contract)        |
| `ui/group-card`             | GroupCard             | N3   | 1.0.0   | `mzizi-group-card`          | —                                    | `mzizi-group-card` (contract)          |
| `ui/review-card`            | ReviewCard            | N3   | 1.0.0   | `mzizi-review-card`         | —                                    | `mzizi-review-card` (contract)         |
| `ui/content-composer`       | ContentComposer       | N3   | 1.0.0   | `mzizi-content-composer`    | —                                    | `mzizi-content-composer` (contract)    |
| `ui/leaderboard-row`        | LeaderboardRow        | N3   | 1.0.0   | `mzizi-leaderboard-row`     | —                                    | `mzizi-leaderboard-row` (contract)     |
| `ui/stats-card`             | StatsCard             | N2   | 1.0.0   | `stats-card`                | —                                    | `stats-card` (contract)                |
| `ui/table`                  | Table                 | N2   | 1.0.0   | `table`                     | —                                    | `table` (contract)                     |
| `ui/timeline`               | Timeline              | N3   | 1.0.0   | `mzizi-timeline`            | —                                    | `mzizi-timeline` (contract)            |
| `ui/qr-code`                | QrCode                | N1   | 1.0.0   | `qr-code`                   | —                                    | `qr-code` (contract)                   |
| `ui/avatar`                 | Avatar                | N2   | 1.0.0   | `avatar`                    | —                                    | `avatar` (contract)                    |
| `ui/avatar-stack`           | AvatarStack           | N3   | 1.0.0   | `mzizi-avatar-stack`        | —                                    | `mzizi-avatar-stack` (contract)        |
| `ui/meta-tile`              | MetaTile              | N3   | 1.0.0   | `mzizi-meta-tile`           | —                                    | `mzizi-meta-tile` (contract)           |
| `ui/dialog`                 | Dialog                | N2   | 1.0.0   | `dialog`                    | —                                    | `dialog` (contract)                    |
| `ui/sheet`                  | Sheet                 | N2   | 1.0.0   | `sheet`                     | —                                    | `sheet` (contract)                     |
| `ui/drawer`                 | Drawer                | N2   | 1.0.0   | `drawer`                    | —                                    | `drawer` (contract)                    |
| `ui/dropdown-menu`          | DropdownMenu          | N2   | 1.0.0   | `dropdown-menu`             | —                                    | `dropdown-menu` (contract)             |
| `ui/action-sheet`           | ActionSheet           | N3   | 1.0.0   | `mzizi-action-sheet`        | —                                    | `mzizi-action-sheet` (contract)        |
| `ui/popover`                | Popover               | N2   | 1.0.0   | `popover`                   | —                                    | `popover` (contract)                   |
| `ui/tooltip`                | Tooltip               | N2   | 1.0.0   | `tooltip`                   | —                                    | `tooltip` (contract)                   |
| `ui/separator`              | Separator             | N2   | 1.0.0   | `separator`                 | —                                    | `separator` (contract)                 |
| `ui/lazy-section`           | LazySection           | N2   | 1.0.0   | `lazy-section`              | —                                    | `lazy-section` (contract)              |
| `ui/cover-wash-header`      | CoverWashHeader       | N3   | 1.0.0   | `mzizi-cover-wash-header`   | —                                    | `mzizi-cover-wash-header` (contract)   |
| `ui/card-deck`              | CardDeck              | N2   | 1.0.0   | `card-deck`                 | —                                    | `card-deck` (contract)                 |
| `ui/toggle`                 | Toggle                | N2   | 1.0.0   | `toggle`                    | —                                    | `toggle` (contract)                    |
| `ui/toggle-group`           | ToggleGroup           | N2   | 1.0.0   | `toggle-group`              | —                                    | `toggle-group` (contract)              |
| `ui/theme-toggle`           | ThemeToggle           | N7   | 1.0.0   | `theme-toggle`              | —                                    | `theme-toggle` (contract)              |
| `ui/checkbox`               | Checkbox              | N2   | 1.0.0   | `checkbox`                  | —                                    | `checkbox` (contract)                  |
| `ui/switch`                 | Switch                | N2   | 1.0.0   | `switch`                    | —                                    | `switch` (contract)                    |
| `ui/radio-group`            | RadioGroup            | N2   | 1.0.0   | `radio-group`               | —                                    | `radio-group` (contract)               |
| `ui/select`                 | Select                | N2   | 1.0.0   | `select`                    | —                                    | `select` (contract)                    |
| `ui/textarea`               | Textarea              | N2   | 1.0.0   | `textarea`                  | —                                    | `textarea` (contract)                  |
| `ui/rating`                 | Rating                | N2   | 1.0.0   | `rating`                    | —                                    | `rating` (contract)                    |
| `ui/filter-bar`             | FilterBar             | N2   | 1.0.0   | `filter-bar`                | —                                    | `filter-bar` (contract)                |
| `ui/calendar`               | Calendar              | N2   | 1.0.0   | `calendar`                  | —                                    | `calendar` (contract)                  |
| `ui/mzizi-calendar`         | MziziCalendar         | N3   | 1.0.0   | `mzizi-calendar`            | —                                    | `mzizi-calendar` (contract)            |
| `ui/create-listing`         | CreateListing         | N3   | 1.0.0   | `mzizi-create-listing`      | —                                    | `mzizi-create-listing` (contract)      |
| `ui/spinner`                | Spinner               | N2   | 1.0.0   | `spinner`                   | —                                    | `spinner` (contract)                   |
| `ui/progress`               | Progress              | N2   | 1.0.0   | `progress`                  | —                                    | `progress` (contract)                  |
| `ui/empty`                  | Empty                 | N2   | 1.0.0   | `empty`                     | —                                    | `empty` (contract)                     |
| `ui/empty-state`            | MziziEmptyState       | N3   | 1.0.0   | `mzizi-empty-state`         | —                                    | `mzizi-empty-state` (contract)         |
| `ui/alert-banner`           | MziziAlertBanner      | N3   | 1.0.0   | `mzizi-alert-banner`        | —                                    | `mzizi-alert-banner` (contract)        |
| `ui/notification-item`      | MziziNotificationItem | N3   | 1.0.0   | `mzizi-notification-item`   | —                                    | `mzizi-notification-item` (contract)   |
| `ui/sonner`                 | Sonner                | N2   | 1.0.0   | `sonner`                    | —                                    | `sonner` (contract)                    |
| `ui/dialog`                 | Dialog                | N2   | 1.0.0   | `dialog`                    | —                                    | `dialog` (contract)                    |
| `ui/sheet`                  | Sheet                 | N2   | 1.0.0   | `sheet`                     | —                                    | `sheet` (contract)                     |
| `ui/drawer`                 | Drawer                | N2   | 1.0.0   | `drawer`                    | —                                    | `drawer` (contract)                    |
| `ui/dropdown-menu`          | DropdownMenu          | N2   | 1.0.0   | `dropdown-menu`             | —                                    | `dropdown-menu` (contract)             |
| `ui/action-sheet`           | ActionSheet           | N3   | 1.0.0   | `mzizi-action-sheet`        | —                                    | `mzizi-action-sheet` (contract)        |
| `ui/popover`                | Popover               | N2   | 1.0.0   | `popover`                   | —                                    | `popover` (contract)                   |
| `ui/tooltip`                | Tooltip               | N2   | 1.0.0   | `tooltip`                   | —                                    | `tooltip` (contract)                   |
| `ui/separator`              | Separator             | N2   | 1.0.0   | `separator`                 | —                                    | `separator` (contract)                 |
| `ui/lazy-section`           | LazySection           | N2   | 1.0.0   | `lazy-section`              | —                                    | `lazy-section` (contract)              |
| `ui/cover-wash-header`      | CoverWashHeader       | N3   | 1.0.0   | `mzizi-cover-wash-header`   | —                                    | `mzizi-cover-wash-header` (contract)   |
| `ui/card-deck`              | CardDeck              | N2   | 1.0.0   | `card-deck`                 | —                                    | `card-deck` (contract)                 |
| `ui/tabs`                   | Tabs                  | N2   | 1.0.0   | `tabs`                      | `tabs` (slot)                        | `tabs` (contract)                      |
| `ui/kanban-board`           | KanbanBoard           | N3   | 1.0.0   | `kanban-board`              | —                                    | `kanban-board` (contract)              |
| `ui/task-board`             | TaskBoard             | N3   | 1.0.0   | `task-board`                | —                                    | `task-board` (contract)                |
| `ui/todo-item`              | TodoItem              | N3   | 1.0.0   | `todo-item`                 | —                                    | `todo-item` (contract)                 |
| `ui/time-tracker`           | TimeTracker           | N3   | 1.0.0   | `time-tracker`              | —                                    | `time-tracker` (contract)              |
| `ui/note-card`              | NoteCard              | N3   | 1.0.0   | `note-card`                 | —                                    | `note-card` (contract)                 |
| `ui/note-editor`            | NoteEditor            | N3   | 1.0.0   | `note-editor`               | —                                    | `note-editor` (contract)               |
| `ui/assignee-picker`        | AssigneePicker        | N3   | 1.0.0   | `assignee-picker`           | —                                    | `assignee-picker` (contract)           |
| `ui/job-card`               | JobCard               | N3   | 1.0.0   | `mzizi-job-card`            | —                                    | `mzizi-job-card` (contract)            |
| `ui/application-tracker`    | ApplicationTracker    | N3   | 1.0.0   | `mzizi-application-tracker` | —                                    | `mzizi-application-tracker` (contract) |
| `ui/lesson-card`            | LessonCard            | N3   | 1.0.0   | `mzizi-lesson-card`         | —                                    | `mzizi-lesson-card` (contract)         |
| `ui/phrase-card`            | PhraseCard            | N3   | 1.0.0   | `mzizi-phrase-card`         | —                                    | `mzizi-phrase-card` (contract)         |
| `ui/job-board-page`         | JobBoardPage          | N6   | 1.0.0   | `job-board-page`            | —                                    | `job-board-page` (contract)            |
| `ui/learning-page`          | LearningPage          | N6   | 1.0.0   | `learning-page`             | —                                    | `learning-page` (contract)             |
| `ui/appointment-card`       | AppointmentCard       | N3   | 1.0.0   | `appointment-card`          | —                                    | `appointment-card` (contract)          |
| `ui/vitals-display`         | VitalsDisplay         | N3   | 1.0.0   | `vitals-display`            | —                                    | `vitals-display` (contract)            |
| `ui/health-record-summary`  | HealthRecordSummary   | N3   | 1.0.0   | `health-record-summary`     | —                                    | `health-record-summary` (contract)     |
| `ui/medication-reminder`    | MedicationReminder    | N3   | 1.0.0   | `medication-reminder`       | —                                    | `medication-reminder` (contract)       |
| `ui/health-dashboard`       | HealthDashboard       | N3   | 1.0.0   | `mzizi-health-dashboard`    | —                                    | `mzizi-health-dashboard` (contract)    |
| `ui/symptom-checker`        | SymptomChecker        | N3   | 1.0.0   | `symptom-checker`           | —                                    | `symptom-checker` (contract)           |
| `ui/telemedicine-widget`    | TelemedicineWidget    | N3   | 1.0.0   | `telemedicine-widget`       | —                                    | `telemedicine-widget` (contract)       |
| `ui/health-dashboard-page`  | HealthDashboardPage   | N6   | 1.0.0   | `health-dashboard-page`     | —                                    | `health-dashboard-page` (contract)     |
| `ui/code-block`             | CodeBlock             | N3   | 1.0.0   | `code-block`                | —                                    | `code-block` (contract)                |
| `ui/code-tabs`              | CodeTabs              | N3   | 1.0.0   | `code-tabs`                 | —                                    | `code-tabs` (contract)                 |
| `ui/code-editor`            | CodeEditor            | N3   | 1.0.0   | `code-editor`               | —                                    | `code-editor` (contract)               |
| `ui/api-key-display`        | ApiKeyDisplay         | N3   | 1.0.0   | `api-key-display`           | —                                    | `api-key-display` (contract)           |
| `ui/api-usage-meter`        | ApiUsageMeter         | N3   | 1.0.0   | `api-usage-meter`           | —                                    | `api-usage-meter` (contract)           |
| `ui/audit-log-entry`        | AuditLogEntry         | N3   | 1.0.0   | `audit-log-entry`           | —                                    | `audit-log-entry` (contract)           |
| `ui/deployment-status-card` | DeploymentStatusCard  | N3   | 1.0.0   | `deployment-status-card`    | —                                    | `deployment-status-card` (contract)    |
| `ui/endpoint-card`          | EndpointCard          | N3   | 1.0.0   | `endpoint-card`             | —                                    | `endpoint-card` (contract)             |
| `ui/env-editor`             | EnvEditor             | N3   | 1.0.0   | `env-editor`                | —                                    | `env-editor` (contract)                |
| `ui/feature-flag-toggle`    | FeatureFlagToggle     | N3   | 1.0.0   | `feature-flag-toggle`       | —                                    | `feature-flag-toggle` (contract)       |
| `ui/json-viewer`            | JsonViewer            | N3   | 1.0.0   | `json-viewer`               | —                                    | `json-viewer` (contract)               |
| `ui/log-viewer`             | LogViewer             | N3   | 1.0.0   | `log-viewer`                | —                                    | `log-viewer` (contract)                |
| `ui/node-status-card`       | NodeStatusCard        | N3   | 1.0.0   | `node-status-card`          | —                                    | `node-status-card` (contract)          |
| `ui/schema-viewer`          | SchemaViewer          | N3   | 1.0.0   | `schema-viewer`             | —                                    | `schema-viewer` (contract)             |
| `ui/service-health-card`    | ServiceHealthCard     | N3   | 1.0.0   | `service-health-card`       | —                                    | `service-health-card` (contract)       |
| `ui/webhook-card`           | WebhookCard           | N3   | 1.0.0   | `webhook-card`              | —                                    | `webhook-card` (contract)              |
| `ui/api-explorer-page`      | ApiExplorerPage       | N6   | 1.0.0   | `api-explorer-page`         | —                                    | `api-explorer-page` (contract)         |
| `ui/console-dashboard-page` | ConsoleDashboardPage  | N6   | 1.0.0   | `console-dashboard-page`    | —                                    | `console-dashboard-page` (contract)    |
| `ui/infrastructure-page`    | InfrastructurePage    | N6   | 1.0.0   | `infrastructure-page`       | —                                    | `infrastructure-page` (contract)       |
| `ui/logs-page`              | LogsPage              | N6   | 1.0.0   | `logs-page`                 | —                                    | `logs-page` (contract)                 |
| `ui/payment-method-card`    | PaymentMethodCard     | N3   | 1.0.0   | `payment-method-card`       | `payment-method-card` (contract)     | `payment-method-card` (contract)       |
| `ui/subscription-status`    | SubscriptionStatus    | N3   | 1.0.0   | `subscription-status`       | `subscription-status` (contract)     | `subscription-status` (contract)       |
| `ui/invoice`                | Invoice               | N3   | 1.0.0   | `invoice`                   | `invoice` (contract)                 | `invoice` (contract)                   |
| `ui/plan-picker`            | PlanPicker            | N3   | 1.0.0   | `plan-picker`               | `plan-picker` (contract)             | `plan-picker` (contract)               |
| `ui/usage-meter`            | UsageMeter            | N3   | 1.0.0   | `usage-meter`               | `usage-meter` (contract)             | `usage-meter` (contract)               |
| `ui/diagram`                | Diagram               | N2   | 1.0.0   | `mzizi-diagram`             | —                                    | `mzizi-diagram` (contract)             |
| `ui/seating-plan`           | SeatingPlan           | N3   | 1.0.0   | `mzizi-seating-plan`        | —                                    | `mzizi-seating-plan` (contract)        |
| `ui/artifact`               | Artifact              | N3   | 1.0.0   | `mzizi-artifact`            | —                                    | `mzizi-artifact` (contract)            |

**Follow-ups.** Rust ports of the app, discover and site components ([#401](https://github.com/mzizi-dev/mzizi-registry/issues/401)); each is done when it passes its contract. `button`, `card` and `input` share only their slot with their `.tsx` and `.rs`, which keep the registry's own variants, parts or height (each divergence is listed in the contract).

## Rules every contract's tests enforce

- **No inline `style` attributes** ([#444](https://github.com/mzizi-dev/mzizi-registry/issues/444)), so a page's Content-Security-Policy can keep `style-src 'self'` with no `style-src-attr 'unsafe-inline'`.
  - **The rule is the rendered check.** Every state of every build a contract declares is rendered, and any element with a `style` attribute fails, however it was written: React `style={{…}}` or a spread props object, Astro `{style}` or `<style define:vars>`, a Rust `style:` attribute or a CSS-property attribute such as `background_color:`. `evaluateTheming` in `runner.ts` holds the Astro and React builds (`inlineStyles` lists what it finds). `Case::check` in `mzizi-rs/crates/mzizi-roots/src/contract.rs` holds the Rust builds over the whole SSR output of every state, in every Case-based suite (`contracts_styled.rs`, which also renders the identity-only `badge.rs`, and `brand.rs`).
  - **Recorded gaps.** A brand component that still renders an inline style names the exact properties it may render in its `Case`'s `allowed_styles` (for example `animation` and `stroke` for the gauge card; [#481](https://github.com/mzizi-dev/mzizi-registry/issues/481)). Any other property fails, and so does an allowed property no state renders any more, so each list only shrinks.
  - **The source scan is a backstop, read with real parsers.** `inlineStylesInSource` (`contracts/source-scan.ts`, not part of the synced runner) walks the TypeScript compiler's syntax tree for a `.tsx` and `@astrojs/compiler-rs`'s for an `.astro`, so comments, strings, text, nested objects and component props never read as a style, and a file the parser cannot read fails. It reports a valued `style` attribute on a lowercase element, a spread object literal with a top-level `style` key, `<style define:vars>`, a `style` key in a `createElement`, `cloneElement` or `jsx` call on an element, and `setAttribute("style", …)`. It catches an empty React `style={{}}`, which renders nothing, and a style no contract state renders. A props object spread onto an element is the rendered check's to catch. There is no `.rs` source scan: the rendered check holds Rust, and `contracts_styled.rs` fails when a declared `.rs` is missing or no crate's suite evaluates it.
  - Custom properties go through classes or data attributes (AppShell's `data-accent`, MineralStrip's `data-mineral`), sizes through classes or SVG geometry (BarChart).
- **No colour values, minerals only as declared status colours** (the brand-overlay rule), and **no script beyond the one the contract allows** (JSON-LD, `type="application/ld+json"`, is data and does not count).

## Gaps the contracts record

- **AppShell.** The collapse toggle is 33px on a fine pointer and 45px on touch, the same hit region as the rest of the shell (WCAG 2.5.5 and the Bundu floor are met).
- **PageHeader.** The docs pill is 24px on touch: a known gap against the 45px touch floor the other app controls keep (listed in HIT_AREA_GAPS).
- **InfoTip.** 45px on touch, the same hit region as the other app controls.
- **BrandMark.** Only the Nyuchi mark ships. Mukoko, Bundu, Mzizi and the sub-brands need their registry icon pairs added before their dashboards can adopt the standard.

## Adding or changing a contract

1. Edit or add `<family>/<name>.contract.json`; bump its `version`. Change its `.astro` and its `.tsx` in the same pull request. A new family also needs its directory in `FAMILIES` in `__tests__/contracts/contracts.test.tsx` and in `mzizi-dev/bundu-sdk`'s `scripts/contract-paths.mjs`.
2. Update `index.json` (the test fails if a file or version is missing from it) and the coverage table above (the test fails if a row disagrees).
3. `pnpm test` here (it runs `pnpm test:astro` too): every format must pass the contract before it merges. Then bump `mzizi-dev/bundu-sdk`'s registry pin and run `pnpm registry:sync` and `pnpm contracts:fetch` there.
