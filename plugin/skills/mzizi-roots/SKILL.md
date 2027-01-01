---
name: mzizi-roots
description: "Use this skill for anything involving Mzizi's components: using them, starting an app on them, or contributing one. Mzizi Roots is Mzizi's own components in Rust (UI and server components) from mzizi-dev/mzizi-registry. Covers `mz add`, the first way to add a component to any project, when to use a package instead (`@bundu/ui`, `cargo add mzizi-roots`), what mzizi_execute get_component returns (Rust first), the node-to-crate map, `pub const CONTRACT`, the contracts in the registry's contracts/ for the Dashboard Standard (app/) and the Discover Standard (discover/; no script, server-filled shells): read one before building or changing a @bundu/ui component. Also no-JS fallback, density and floors (45px touch and 24px desktop hit regions, 17px body, 14px captions, spacing layers, number rule) and brand-overlay rules, the frontend paths (pure .astro, Astro with Roots, pure Rust; Next.js adopts the .tsx), reuse before build, and adding a component (node, .rs, .tsx, registry.json, the gates)."
---

# Mzizi Roots — the Rust build of Mzizi's components

**Mzizi Roots** is Mzizi's own components in Rust: UI components, and server components as
host-agnostic Rust. Write no new code against a third-party UI framework (owner, 2026-11-04,
mzizi-registry#635). What renders a Roots UI component is the
registry's decision, so this skill names no rendering target. They are built to support the Mzizi language (the
`mzizi-language` skill) as its component model, the way React is JavaScript's; they are not
the language. They live in
[`mzizi-dev/mzizi-registry`](https://github.com/mzizi-dev/mzizi-registry) and are compiled by
the crates in its `mzizi-rs/` workspace. The plan is `docs/roots/RFC-roots.md` there.

**Rust first.** Where a Rust implementation exists, present it and use it first. The React/TSX
components are **the React build**: they keep working for existing React apps, and they are
deprioritised, so no new work goes into them.

Versions and counts move with every registry release, so this skill does not pin them: the
`list_crates` operation of the Mzizi MCP gives each crate's current version, `cargo add` takes the
newest, and the registry's `contracts/index.json` lists every component contract (four families,
`app/`, `ui/`, `discover/` and `site/`, beside `lib/`). The text was written from registry v4.18.0 (2026-11-01) and is newer only where it
names a later version, so where the two could differ, read the live source. `BottomNavItem`
gained `icon` and `active_icon` in 0.20.0 and `aside` in 0.21.0: end each item in `..BottomNavItem::default()`.
This skill replaces three earlier ones: `scaffold-component` (now "Contributing a component"), `simplify` (now "Reuse before build")
and the frontend half of `ecosystem-app-setup` (now "Starting an app"). Tokens, brand and the
Ubuntu constraints are in the `mzizi-design` skill.

## Install: `mz add` first

`mz` is the Mzizi CLI, and `mz add` is the first way to put a Mzizi component into any project. It
works the way shadcn does: the source lands in the person's own project, with every registry part
it needs, and no account is asked for. Run it from the project's root:

```sh
npx @nyuchi/mzizi-cli add button --dry-run   # shows the files and packages, writes nothing
npx @nyuchi/mzizi-cli add button             # writes them
```

`npm i -g @nyuchi/mzizi-cli`, `cargo install mzizi-cli --locked` or `brew install mzizi-dev/tap/mz`
installs it as `mz`; the rest of this skill writes `mz add`. It takes several names at once.

| The project has                           | `mz add button` does                                                      |
| ----------------------------------------- | ------------------------------------------------------------------------- |
| `astro` (with or without React islands)   | writes pure `.astro` into `src/components/mzizi/`                         |
| `react` or `next`, or a `components.json` | writes `.tsx` into `components/ui/`, and helpers into `lib/` and `hooks/` |
| only a `Cargo.toml`                       | writes no file: names the crate and prints the `cargo add` line to run    |
| anything else                             | asks for `--type mzizi`, `tsx` or `astro` instead of guessing             |

On iPhone and Android the registry has the tokens today: `mz add mzizi-tokens-swift` and
`mz add mzizi-tokens-kotlin`.

Four things it leaves to you:

- **The packages.** It prints the `npm install` or `cargo add` line under "Still to do" and does not
  run it.
- **The stylesheet.** A component reads tokens, so load them once per app. In Astro, take them from
  `@bundu/ui/styles/`. In Next.js, `mz add mzizi-tokens-globals` writes `app/globals.css`; it
  leaves one that is there alone unless you pass `--overwrite`.
- **Updates.** A file that exists is skipped. `--overwrite` replaces it with the registry's newest, so
  commit first and read the diff.
- **A component with no build for the project.** It names the types there are. Pass `--type` only if
  that build can run there, and otherwise raise it upstream.

`mz add resilience`, `mz add chaos` and `mz add harness` each add a whole library in one word, for
the project's language. `harness` has no Astro build.

### When to depend on a package instead

`mz add` gives a project its own copy. A package keeps many projects on one version, so use it for
what every product shares and should change together:

- **`@bundu/ui`:** the stylesheets, the brand overlays, and the shared shell, header, phone menu and
  Profile of the Bundu products (the `mzizi-architecture` skill). A product that already depends on
  it imports a part from there instead of adding a second copy.
- **The crates:** Rust is always a dependency. `mz add <name>` names the crate of one component; the
  umbrellas below bring a whole side.

Two umbrella crates with no code of their own re-export the node crates behind features:

```sh
cargo add mzizi-roots           # UI: tokens + ui + brand + shell (all default features)
cargo add mzizi-roots-server    # server: assurance + fundi + docs + discovery
```

Take only what you use. `cargo add` writes the newest version into `Cargo.toml`, so there is no
version to copy from here:

```sh
cargo add mzizi-roots --no-default-features --features brand
```

To follow `main`, or pin a commit, install from git. Cargo finds a crate by name anywhere in the
repository's workspace:

```sh
cargo add mzizi-roots --git https://github.com/mzizi-dev/mzizi-registry
```

```toml
mzizi-brand = { git = "https://github.com/mzizi-dev/mzizi-registry", rev = "<commit>" }
```

Ask the person before you run an install command, here and below, unless they already asked for
that package: it downloads code and changes their project.

A single node crate works too (`cargo add mzizi-ui`). Read a crate's own `Cargo.toml` at the
commit you pin for what it depends on; this skill does not restate it.

`mz add` never copies a `.rs` file into your project: a copied component is a fork of a crate
module.

## What the MCP returns

The Mzizi MCP has three tools (`mzizi-mcp` 0.22.0): `mzizi_search` finds things and the
operations that act on them, `mzizi_execute {operation, arguments}` runs one, and
`mzizi_feedback` files an issue. Below, `mzizi_execute get_component` means
`mzizi_execute {"operation": "get_component", "arguments": {"name": "button"}}`. `mzizi_search
"crates"` and the `list_crates` operation list every crate with its version, dependencies and
components.

`mzizi_execute get_component` on `https://mcp.mzizi.dev/mcp` (free, no account; Rust first since `mzizi-mcp` 0.11.0) is
Rust first. It returns `{name, renamedFrom?, lead, note, rust, react, docs?, versions?}`:

- `lead` is `"rust"` when the component has a Roots implementation, else `"react"`; `note`
  says which build to use.
- `rust` is the registry's `/v1/rs/<name>` answer with the install first: `crate`
  (`{name, registry, git}`), `install.cargo` (`cargo add <crate>`), `install.pinned`
  (`cargo add <crate> --git https://github.com/mzizi-dev/mzizi-registry --rev <pin>`, which
  builds exactly the source shown), `module` (e.g. `mzizi_brand`), `contract` (the
  `contract … end` text, or `null`), and `files[]` with the `.rs` source inline. With no Rust
  it is `null`.
- `react` is the React build: `build: "react"`, `status: "deprioritised"`, `install` (the
  `mz add` line; `shadcn` holds the same install through the shadcn CLI), then the `/v1/ui/<name>`
  body. It is no longer under a `component` key (that was 0.10.x).

`mzizi_execute list_components` rows carry `rustCrate` when a component has Rust, the response carries
`withRust`, and `rust: true` lists only those. `mzizi_search` hits carry `rustCrate` too. For
`mzizi-hero-stat` the answer is `lead: "rust"`, crate `mzizi-brand`, and the four-clause
contract shown under "Contracts" below.

## The crates

One crate per registry node that has Rust. The map is `mzizi-rs/crate-for-node.json`, and
`pnpm rust:generate` refuses a node with Rust in it that no crate claims.

| Node directory      | Crate             | Umbrella                           | What it holds                                                                                                                                                                                              |
| ------------------- | ----------------- | ---------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `n1-tokens`         | `mzizi-tokens`    | `mzizi-roots` (always on)          | the 21-family palette and scales as Rust consts, generated from `lib/tokens/palette.source.ts`                                                                                                             |
| `n2-primitives`     | `mzizi-ui`        | `mzizi-roots` (`ui`)               | alert, avatar, badge, button, card, chart, device code, input, label, markdown renderer, Mzizi's icons, progress, safe-area frame, separator, skeleton, status badge                                       |
| `n3-brand`          | `mzizi-brand`     | `mzizi-roots` (`brand`)            | alert banner, avatar stack, cover header, empty state, escalation card, gauge card, hero stat, meta tile, stats row, success screen, suitability card, user card (all `mzizi-*`)                           |
| `n7-shell`          | `mzizi-shell`     | `mzizi-roots` (`shell`)            | bottom nav, command palette, connectivity bar, deep-link handler, docs shell, footer, mini-app runtime, notification center, persistent player, route guard, theme provider, toast provider, update prompt |
| `n8-assurance`      | `mzizi-assurance` | `mzizi-roots-server` (`assurance`) | probes, telemetry, the OTLP exporter, a11y and RTL conformity checks, alert and incident engines                                                                                                           |
| `n9-fundi`          | `mzizi-fundi`     | `mzizi-roots-server` (`fundi`)     | the Fundi reporter and learning loop (client side)                                                                                                                                                         |
| `n10-documentation` | `mzizi-docs`      | `mzizi-roots-server` (`docs`)      | the docs API and routing, AI context, the changelog and docs renderers                                                                                                                                     |
| `n11-discovery`     | `mzizi-discovery` | `mzizi-roots-server` (`discovery`) | page metadata and Schema.org JSON-LD                                                                                                                                                                       |

N5 resilience has a crate since 0.7.0: `mzizi-resilience` (circuit breaker, retry backoff,
bulkhead, rate limiter, fallback chain and deadline, each a sans-IO state machine with a
`contracts/lib/` contract). Since 0.27.0 a fallback chain can also be awaited (`Chain`), and
a set of breakers (`BreakerSet`) and a store for the last good answer (`LastGood`) are there
too. Depend on it directly; no umbrella re-exports it yet. `mzizi-chaos-engine` (N8, a
seeded deterministic fault schedule for chaos tests that refuses to run in production) is the
same. N4 safety and N6 pages have no crate (N6 never will: a page implements nothing). A Workers adapter
(`mzizi-worker`) is planned for `mzizi-roots-server` and is not on crates.io: do not add a
crate of that name.

The markdown renderer is not in `mzizi-ui`: it moved to `mzizi-roots` in mzizi-registry #710, so read it from there and not from the `n2-primitives` row.

For a current count of items or of `.rs` files, cite `GET https://api.mzizi.dev/v1/ui` or `/v1/stats`. To find a component's crate, read
`rust.crate` from `mzizi_execute get_component`, or take its node directory and read the table above.
`https://api.mzizi.dev/v1/rs/<name>` also serves a `crate` field, derived from the same map on
registry `main`; the API serves the registry at a pinned commit, and until the gateway's pin
moves past the map it names `mzizi-ui` for every component. Trust the map, or the MCP.

## The renderer

Mzizi components are built in-house, not borrowed from another framework. The owner removed the
framework the Roots UI crates were first built on (2026-11-04, across every Mzizi repository,
[mzizi-registry#635](https://github.com/mzizi-dev/mzizi-registry/issues/635)).

- **Built so far.** Seven components render with Mzizi's own `render(props) -> String`: the
  skeleton and six static primitives, merged in `mzizi-dev/mzizi-registry`
  ([#506](https://github.com/mzizi-dev/mzizi-registry/pull/506) and
  [#510](https://github.com/mzizi-dev/mzizi-registry/pull/510)).
- **Not yet.** Some published crate versions still depend on a framework that is being
  removed; the registry tracks that migration in #635. The rendering target that replaces it is
  not decided, and this skill does not name one.
- **Direction.** No third-party UI framework in new work. Astro renders HTML on the server, static
  components ship zero WASM, there is at most one WASM module per page, and Tokio runs
  server-side only.
- **The order components are served in** (owner, 2026-11-04): Mzizi first, TypeScript second,
  native (Swift, Kotlin) where the registry has them. `mz add` serves every type.

## Using a UI component

Ask the registry for the component and read what it returns: `mzizi_execute get_component` gives the
crate, the install lines, the contract and the `.rs` source, and `mz add <name> --type mzizi`
names the crate to add. How a host mounts or renders the component depends on the rendering target
the registry has not yet decided, so there is no host example here: do not copy one from an
older version of this skill.

The same component also exists as pure `.astro` (`mz add <name> --type astro`) and as the
`.tsx`. Its Rust build and those carry the same `data-slot`, `data-portal` and classes, so one
stylesheet styles all of them.

What a Roots UI component looks like:

- **Same contract as the React build:** the same registry name, `data-slot`, `data-portal`,
  variant names and Tailwind classes over the same `var(--…)` tokens. No colour literals.
- **Variants are enums**, and a `match` replaces `class-variance-authority`
  (`n2-primitives/badge.rs`, `button.rs`).
- **Browser facilities are props.** Where the `.tsx` reads `useMziziHarness`, the Rust takes the
  one bit it branches on, usually `prefers_reduced_motion: bool`. Logging is the host's.
- **Icons are slots:** an `Element` the host renders, where the `.tsx` takes an icon component from
  `@/lib/icons` (Mzizi's own set, under the names Lucide uses). The same glyphs in Rust are
  `mzizi_roots::components::site_icon`, in the crates from 0.13.0.
- **Each file is self-contained.** No helpers shared between components.

## The two frontend paths

The frontend is either **Astro** (pure `.astro` components, or Roots rendered underneath) or
**pure Rust end to end**.

- **Pure Rust.** An app depends on the crates and mounts the components itself. The rendering
  target is not decided (mzizi-registry#635), so this skill gives no mounting example.
- **Astro, static.** Render the Roots component to HTML at build time or in a Worker, and let
  Astro place the fragment. It ships no JavaScript and suits display components. The renderer
  that produces the fragment is the registry's decision; use the pure `.astro` component
  where you need a working path today.
- **Astro, interactive islands.** Compile the behaviour to one wasm module per page and wrap it
  as a custom element. **Not packaged yet**: the wrapper crate (`mzizi-islands`) is proposed for
  batch 2 of the RFC and is not on crates.io: do not add a crate of that name.

- **Astro, pure `.astro` components** (mzizi-registry #397, owner decision 2026-10-04). The
  registry is the single source of every component in every format: `.tsx`, `.rs`, `.astro`
  (and `.mz`, the Mzizi language, as it lands). A component's `.astro` sits beside its `.tsx`
  and `.rs` (`components/registry/n<N>-*/<name>.astro`), pure Astro with no React or
  Vue under it and no client JavaScript unless its contract allows one enhancement script.
  Install with `mz add <name> --type astro` (inferred in an Astro project, even one with
  React islands): it reads `api.mzizi.dev/v1/astro/<name>` and writes the component,
  its flat-imported siblings (`./button.astro`, `./ui-utils`, `./server-table`) and any brand
  asset into `src/components/mzizi/`. A component with no `.astro` is refused by name, never
  replaced by its `.tsx`. `mzizi_execute get_component` returns the Astro block too.

The Mzizi Dashboard Standard's app components (`app-*`, plus the primitives `button`, `badge`,
`card`, `alert`, `input`, `label`, `skeleton`), the Mzizi Discover Standard's components
(`discover-*`, including the detail pattern) and the marketing-site components (`site-*`) all
have an `.astro` AND a `.tsx` in the registry (the `ui/` family's Astro ports keep the
registry's own `.tsx`, which share only what their contract's `identity` says), each held to
its contract ("The Dashboard and Discover Standards' contracts" below). `@bundu/ui`
(`@bundu/ui/app/*`, `@bundu/ui/discover/*`) is BUILT from these files at a pinned registry
commit, and its CI fails on drift; a Next.js app adopts the same design through the registry's
`.tsx` (`mz add app-data-table`, which infers it). Use them as they are: do not
fork, restyle or wrap the shell or a component; fix it upstream in the registry (contract,
`.astro` and `.tsx` together), in the same change.

## Starting an app

**Install the shell first.** Before the first page, mount the app's one shell: `AppShell` for a
signed-in app or console (`mz add app-shell`), `DiscoverShell` for a public discover site
(`mz add discover-shell`). A Bundu product takes both from `@bundu/ui`.
Then check that every page renders inside it. The `mzizi-architecture` skill has the choice, the
install and the check. Apps built page by page without a shell are the failure it exists to
stop. Neither shell has a Rust build yet (`rs: null`), so a Rust or Astro-with-Roots app still
takes the shell's Astro build.

For a new Mzizi-ecosystem app, or any app that consumes the design system. Pick the path
first (above); these steps are the Astro one, with the pure-Rust differences noted.

### 1. Create the project (Astro)

```bash
pnpm create astro@latest my-app -- --template minimal --typescript strict
cd my-app
pnpm astro add tailwind cloudflare
```

Astro renders HTML by default, which is what makes a new app indexable by N11 and paintable on
a low-end device without opting in to either. For a pure-Rust app, start from
`cargo new my-app` and skip to step 3.

### 2. Wire the tokens

Copy the generated stylesheet rather than retyping hexes: `skills/mzizi-design/tokens/palette.css`
in `@nyuchi/mzizi-skills` (all 21 families, light and dark, generated from
`palette.canonical.json` at the package root). Import it from your global stylesheet (in Astro,
`src/styles/global.css`) and register the properties in the Tailwind 4 `@theme` block so
utilities generate. In Rust the same palette is the `mzizi-tokens` crate, always on in
`mzizi-roots`. How the 21 families are meant to be used, the radius scale and the Bundu floor (17px body and a 45px hit region on touch, 15px body and a 24px hit region on a desktop, 14px captions), the spacing layers with a default and a dense floor each, and the number rule
are in the `mzizi-design` skill.

Pick the app's accent through `--brand-accent` rather than hardcoding a mineral hex: nyuchi =
gold, mukoko = tanzanite, and a Mzizi surface = hematite (a Heritage tone, not a mineral; see the
constellation in `mzizi-design`).

### 3. Add the components

```bash
mz add app-page-header app-data-table card badge   # Astro: into src/components/mzizi/
```

Then run the `npm install` line it prints. In a pure-Rust app the same command names the crates, or
take them all at once:

```bash
cargo add mzizi-roots        # tokens, primitives, brand components, shell parts (no AppShell yet)
```

To put a Rust component under Astro, a small Rust crate (a build step, or a `workers-rs` Worker for request-time
rendering) renders each component to HTML, and Astro places the fragment. The fragment carries
the same Tailwind classes as the React build, so the stylesheet from step 2 styles it, and it
ships no JavaScript. Which renderer that crate calls is undecided (mzizi-registry#635), so use
the pure `.astro` components for a working path. Interactive islands (Roots compiled to wasm
and wrapped as custom elements) are proposed and not packaged yet.

Never copy component source from one app to another. Run `mz add` in each app, or depend on the
crate or the package, so that each one starts from the registry's newest.

### 4. Give the app's AI assistants the doctrine

Install the published skills bundle so any assistant working in the repo has the design system,
the language and the components on hand:

```bash
npm install -D @nyuchi/mzizi-skills
npx skills experimental_sync          # links the bundled skills into .agents/skills/
```

`npx skills add @nyuchi/mzizi-skills` does **not** work: the `skills` CLI reads that argument
as a GitHub repository and fails to clone it. `experimental_sync` is the CLI's route for skills
that ship in `node_modules`, and it is marked experimental. The same skills are served with no
install at all by the MCP's `mzizi_execute get_skills`.

The public Claude Code plugin installs these skills and the MCP in one step:

```
/plugin marketplace add mzizi-dev/mzizi-plugin
/plugin install mzizi@mzizi
```

To wire the MCP directly instead, add it to `.mcp.json` or your client config. It is free with
no account; only the Fundi tools need sign-in:

```json
{
  "mcpServers": {
    "mzizi": { "type": "http", "url": "https://mcp.mzizi.dev/mcp" }
  }
}
```

### 5. Let fundi read the project

`@nyuchi/mzizi-cli` ships the **fundi** agent, which reads the project off disk and plans the
wiring against the registry:

```bash
pnpm add -D @nyuchi/mzizi-cli
pnpm exec mz explore                 # offline — snapshot the project
pnpm exec mz plan "wire up Mzizi tokens"
pnpm exec mz floor src               # fails on spacing under the floor
```

Run the bins from the installed package (`pnpm exec`, or `npx` inside the project). A bare
`npx fundi` outside it fetches an unrelated npm package called `fundi`. None of them needs a key:
without `ANTHROPIC_API_KEY`, `plan` prints the project's snapshot and the skills that match, for
you to plan from. A plan writes nothing.

### 6. Verify

```bash
pnpm dev
```

Confirm the tokens resolve in light and dark, a rendered Roots fragment picks up the styles,
and the page is readable with JavaScript off.

### 7. An existing React app

If the app is already React, `mz add` finds that out and writes the `.tsx`:

```bash
mz add mzizi-theme-provider button
```

Do not start a new app this way. A project that installs everything through the shadcn CLI can use
it here too, always by absolute URL: `npx shadcn@latest add https://api.mzizi.dev/v1/ui/button`. A
bare name installs shadcn's own component and reports success.

## Server components

A Roots server component is a **sans-IO core**: typed request in, typed response out, every
external facility (a store, a clock, an outbound fetch, a secret) behind a trait. The host owns
I/O and credentials. `n10-documentation/mzizi-docs-api.rs` is the model: it parses a path into a
typed `Route`, asks a `DocsStore` trait for data and returns an `ApiResponse`. `mzizi-assurance`,
`mzizi-fundi` and `mzizi-discovery` have no dependencies at all. The RFC records a passing
`wasm32-unknown-unknown` `cargo check` for those three and `mzizi-docs`; CI does not run a
wasm32 job yet.

A host adapter mounts the core: a `workers-rs` adapter for Cloudflare Workers, an axum adapter
for containers. Neither adapter crate exists yet. Until then the host writes the few lines that
turn its request into the core's request (see the `mzizi-backend` skill).

## Contracts

Every Roots component carries a contract, in two parts:

1. **The registry contract:** one registry name, description, dependencies and variants shared
   by both builds, and the same `data-slot`, `data-portal` and tokens. Each crate's
   `tests/contract.rs` reads the `.tsx` sibling and asserts that the slot, the portal and every
   variant value the Rust emits appear there too. A deliberate divergence, such as a touch
   target raised to the 45px hit region, is asserted from both sides, so the test fails when the
   React build is fixed.
2. **Checkable clauses** in the Mzizi language's `contract … end` grammar (RFC-0006; the
   `mzizi-language` skill), exported as `pub const CONTRACT: &str`. From
   `n3-brand/mzizi-hero-stat.rs`:

   ```rust
   pub const CONTRACT: &str = r#"contract
     slot is "mzizi-hero-stat"
     role is "region"
     label not_empty
     button "Share" min_height 48
   end"#;
   ```

   `min_height 48` is that component's own clause, quoted as the registry has it: a minimum
   **drawn** height. It is not the floor. The floor is the hit region: a **45px hit region** on touch
   (`BUNDU_FLOOR.hitAreaPx`) and a **24px hit region** on a desktop (`BUNDU_FLOOR.pointerFine.hitAreaPx`),
   both in `lib/tokens/roles.source.ts` in mzizi-registry; on touch a control keeps it however tall it
   is drawn.

   `mzizi-brand`'s contract suite renders each component in named states and
   evaluates every clause against the markup it emits. **A clause it cannot evaluate fails.**
   `mzizi_roots::brand::CONTRACTS` lists every brand component with its contract.

Today the twelve `mzizi-brand` components export `CONTRACT`. The other crates check the
registry contract against the `.tsx`, and their `CONTRACT` clauses arrive batch by batch.
Server-component clauses (status per route, CORS and cache headers, no credential in the core)
wait on the language's contracts-everywhere RFC (RFC-0010). Until then their tests assert those
properties against an in-memory implementation of the traits. The language's own `service`
contracts (`example` and `ensure`, RFC-0011) apply to a Mzizi `service`, not to these Rust
crates. No component lowers to Rust yet (only a Mzizi `service` does, to a local axum
package), so `mz contract` does not read a Roots `CONTRACT`.

### The Dashboard and Discover Standards' contracts

The registry's
[`contracts/`](https://github.com/mzizi-dev/mzizi-registry/tree/main/contracts) holds a
machine-readable, versioned contract for every component of `@bundu/ui` (built in
`mzizi-dev/bundu-sdk`), in two families of one format:

- **`app/`, the Mzizi Dashboard Standard** (since registry `a298a4e`, 2026-10-04,
  mzizi-registry #404): the one dashboard design for every product in the Bundu ecosystem,
  with each brand's mineral as an overlay (docs.mzizi.dev/patterns/dashboard-standard). Its 45
  contracts are the server-rendered app components (`@bundu/ui/app/*.astro`): the shell, the
  page and data patterns, and seven primitives.
- **`discover/`, the Mzizi Discover Standard** (since registry `0bea10c`, 2026-10-04,
  mzizi-registry #415, tracking issue #413): one design for every public discover and browse
  page in the Mukoko family (docs.mzizi.dev/patterns/discover-standard). Its 16 contracts are
  the Discover components (`@bundu/ui/discover/*.astro`). "The Discover Standard" below says
  what is different.

| File                                              | What it is                                                                         |
| ------------------------------------------------- | ---------------------------------------------------------------------------------- |
| `contracts/schema/component-contract.schema.json` | the format, one for both families                                                  |
| `contracts/app/<name>.contract.json`              | one Dashboard Standard component's contract                                        |
| `contracts/discover/<name>.contract.json`         | one Discover Standard component's contract                                         |
| `contracts/site/<name>.contract.json`             | one marketing-site component's contract                                            |
| `contracts/ui/<name>.contract.json`               | one Astro port of a registry primitive (native select, segmented control, …)       |
| `contracts/index.json`                            | every component contract with its version and `.astro`, `.tsx`, `.rs` items        |
| `contracts/README.md`                             | the coverage tables, the recorded gaps, the shared rules, how to change a contract |

**Read the contract before you build or change a `@bundu/ui` component, in any language.** It is
the specification: `props` and `slots` (types, required, defaults, closed `values`; the
`.astro` file's props and slots must be exactly these), `behaviour`, `states` (named fixtures,
`default` required; every runner renders every state), `accessibility` (roles, keyboard,
focus, ARIA, WCAG 2.2 criteria), `density`, `theming`, `noJs`, `responsive`, the `contract`
block and `checks` (selector assertions on the rendered markup). `implementations` names the
Astro export and the `.tsx` and `.rs` siblings, with what they share (`identity`: `slot`,
`slot+role` or `slot+variants`) and their `divergences`; items under `related` look similar
and have a different contract, so they are not implementations. `implementations.astro`
gives the package, the export and `since`: the `@bundu/ui` release that first shipped it, 0.3.0
for the original two families (mzizi-registry #419) and 0.6.0 for the components added since
(money, plan summary, tier status, confirm action, the markdown renderer, and the trust and
address primitives).
`npm view @bundu/ui version` gives the release on npm (1.3.0 on 2026-12-25). `gaps` records where the current build falls short.

**Every new build starts from its contract, library or component** (owner, 2026-10-31). Write or
change the contract first, then the builds. A fifth family, `lib/`, holds
contracts for non-visual libraries: the N5 resilience primitives (circuit breaker, retry,
bulkhead, rate limiter, fallback chain, deadline) and the N8 chaos engine, in their own format
(`schema/lib-contract.schema.json`), each invariant held by a test in the implementing crate
(mzizi-registry #585, released in v4.18.0).

Four fields are requirements. bundu-sdk's contract test evaluates the first three on the
rendered Astro build; the responsive rules are prose. The values below are the Dashboard
Standard's; the Discover Standard's differ (below):

- **No-JS fallback.** `noJs.script` is `none` (no script) or `enhancement` (one script, and
  everything in `noJs.without` works when it does not run). Only AppShell and CommandPalette
  are `enhancement`; every other app component ships no script.
- **Density.** Each row gives a part's height in px for a fine pointer and a coarse one
  (touch), read from the rendered classes (`h-N`, `min-h-N`, `size-N` = N×4;
  `pointer-coarse:` for touch). Dashboards are drawn dense on a mouse and at the floor on touch:
  the app Button's `md` row reads 36px fine and 42px coarse as the **drawn** height (its
  `button.contract.json` density rows), as a pill since registry 4.63.0; a button is a `hit-area` element,
  so its **hit region is 45px** on touch and 24px on a mouse, the floor of each tier, and its `sm` link row is a pinned gap, and nav rows
  are drawn 32 on a mouse. The registry primitives read the same density from the size roles
  (`h-control`: 42px coarse with a 45px hit region through `hit-area`, 36px drawn at desktop density, where the drawn box is the hit region), which the
  runner and `mzizi-rs/contract-eval` understand (`ROLE_HEIGHTS`). Since the Bundu floor (registry
  4.23.0) both fail a density row whose interactive control has a hit region under the floor of its
  pointer (45px on touch, 24px on a mouse), or a button-like control whose hit region is under that; on touch they
  count the 45px hit region only where the
  token layer's `hit-area` rule provably applies (`contracts/hit-region-cases.json`). Rows that
  predate the floor are pinned in `HIT_AREA_GAPS` and listed in `gaps`, not hidden.
- **Theming.** A brand overlay changes colour only: `--primary`, `--ring`, AppShell's
  `--app-accent` and the brand mark. Layout never varies by brand. A mineral may be named only
  as one of the component's declared `statusColours`; any other mineral class, or any colour
  value, fails (the `mzizi-design` skill).
- **Responsive.** Each contract's rules from 320px up.

In both families the tests also fail **any inline `style` attribute** on a rendered element, so
a page's Content-Security-Policy can keep `style-src 'self'` with no
`style-src-attr 'unsafe-inline'`: custom properties go through classes or data attributes
(AppShell's `data-accent`), sizes through classes or SVG geometry (BarChart). JSON-LD
(`type="application/ld+json"`) is data and does not count as a script.

**How they relate to `CONTRACT` and the language.** The `contract` field is a
`contract … end` block in the same clause grammar as a Roots `pub const CONTRACT` (RFC-0006
and RFC-0010), restricted to what applies to rendered markup: subjects `slot`, `role`,
`label`, `class`, `portal`, `<element> "<text>"`, `uses <data-slot>` and `when <state> …`;
predicates `is`, `contains`, `not_empty`, `in`, `uses "--token"`, `min_height` and `shows`. As
in the language, **a clause, check or density row a runner cannot evaluate fails** (FM-12).
The registry's own suites evaluate them: `__tests__/astro/contracts.test.ts` renders every
`.astro` in every state (Astro's container, no renderer), `__tests__/contracts/
tsx-contracts.test.tsx` renders every `contract`-identity `.tsx` with the same runner
(`contracts/runner.ts`), and `__tests__/contracts/contracts.test.tsx` validates every contract
against the schema and the grammar and checks each identity-only sibling. bundu-sdk's
`src/app/contracts.test.ts` runs the same contracts again on the built package. A crate's own `CONTRACT`
and `tests/contract.rs` still run as before.

Every contract has an `.astro` (`implementations.astro.registry`). The seven app primitives'
`.tsx` are the registry's own `button`, `badge`, `card`, `alert`, `input`, `label` and
`skeleton`, which share only their identity (the contract lists the divergences), as do the
`ui/` family's; every other `.tsx` (`app-*`, `discover-*`, `site-*`) has
`identity: "contract"`, held to the whole contract exactly as the Astro build is. A `.rs`
exists in `mzizi-ui` for `button`, `badge`, `card`, `input`, `label` and `safe-area-frame`;
mzizi-registry #401 tracks Rust ports of the rest, done when each passes the contract.

### The Discover Standard

The 11 Discover Standard list-page contracts in `discover/` and the node each declares (the detail pattern below adds five more). DiscoverShell's `kind` is `shell`;
the other ten are `pattern`s.

| Contract                    | Component       | Node | What it is                                                                                    |
| --------------------------- | --------------- | ---- | --------------------------------------------------------------------------------------------- |
| `discover/discover-shell`   | DiscoverShell   | N7   | the frame: skip link, mineral strip, header (brand, "Main" nav, one action), `<main>`, footer |
| `discover/discover-meta`    | DiscoverMeta    | N6   | the `<head>` tags: title, description, robots, canonical, Open Graph, the X card, JSON-LD     |
| `discover/discover-hero`    | DiscoverHero    | N6   | breadcrumbs, eyebrow, the page's one `<h1>`, lead, the search box and actions                 |
| `discover/discover-search`  | DiscoverSearch  | N6   | the one search box: a `role="search"` GET form, so every search is a URL                      |
| `discover/category-chips`   | CategoryChips   | N6   | the category links as a named navigation landmark; chips wrap                                 |
| `discover/category-chip`    | CategoryChip    | N6   | one category link, with an optional count; a link, never a button                             |
| `discover/discover-section` | DiscoverSection | N6   | one band: eyebrow, heading, description and "See all" over its content                        |
| `discover/result-grid`      | ResultGrid      | N6   | a polite status line, the cards, the empty state and "load more"; `grid`, `list` or `rail`    |
| `discover/discover-card`    | DiscoverCard    | N6   | one card for every page, variants `article`, `event`, `circle`, `place`                       |
| `discover/load-more`        | LoadMore        | N6   | cursor pagination: one `rel="next"` link to `?cursor=…`                                       |
| `discover/open-in-app`      | OpenInApp       | N6   | "Open in Mukoko": an https link into the super-app, with one line saying what happens         |

Same format, schema, clause grammar and runners as the Dashboard Standard. What the Discover
contracts state differently:

- **What it is for.** Public discover and browse pages in the Mukoko family (circles, news,
  events, weather, and the super-app on the web), not admin or operator dashboards. It reuses
  the Dashboard Standard where they overlap: ResultGrid's `empty` slot takes `app/empty-state`
  or `app/state-message`, and `related` names `app/filter-bar` and `app/pagination` as similar
  components with a different contract.
- **No script at all.** Every Discover contract's `noJs.script` is `none`; there is no
  `enhancement` like AppShell's or CommandPalette's. Views are URLs, not client state: search
  is a GET form (`?q=`, with no `cursor`, so a new search starts at the first page), a category
  is a link, and paging is LoadMore's `rel="next"` link to `?cursor=`.
- **Sizes come from the size roles, with gaps still pinned.** Discover's search field is 45px on
  touch and 36px on a mouse and its submit button 36px drawn on a mouse and 42px on touch (the size roles,
  mzizi-registry#597). "See all", LoadMore, OpenInApp, DiscoverCard's app link, the category
  chips, the navigation links and the home link are pinned in the registry's `HIT_AREA_GAPS`
  (links, or literal `h-11`/`h-12` classes) until they move onto a size role or take `hit-area`;
  do not copy their heights. Until 2026-11-01 Discover was the same size on every pointer; the
  Bundu floor replaced that.
- **Theming.** The brand-overlay rule is the same (colour only, no colour values, a mineral
  only as a declared status colour), but there is no AppShell `--app-accent`. A brand shows in
  DiscoverShell's `brand` slot (its mark) and in whatever primary action its `action` slot
  holds; the frame, header, navigation and footer are identical in every brand. `--primary` reaches only
  DiscoverHero's wash (`gradient-showcase`), DiscoverCard's monogram and `brand` badge tone,
  and OpenInApp's `primary` variant. Chips, sections and LoadMore are neutral in every brand,
  and DiscoverSearch follows the brand only in its focus ring (`--ring`). Only DiscoverCard
  declares status colours (`cobalt`, `malachite`, `gold`, `terracotta`), for its badge tones.
- **Server-filled shells.** Every Discover component also works in an Astro page built once
  with `{{placeholders}}` and filled by a server, as circles.mukoko.com's Rust Worker does:
  text props are plain strings, text that fills to `""` hides itself, and state switches are
  attributes styled by classes (ResultGrid, DiscoverSection and LoadMore `state`, DiscoverCard
  `badgeTone`, CategoryChip `current`). CategoryChip, DiscoverCard, DiscoverHero, LoadMore and
  ResultGrid have a `template` state with placeholders, rendered like every other state.
  DiscoverCard and CategoryChip render their own `<li>`, so they repeat as fragments.
- **One card.** DiscoverCard's `variant` changes emphasis, never structure. Its title is the
  one primary link, stretched over the card; other actions stay separately focusable.
- **OpenInApp's `href` is https** (a universal link or a server redirect), never a bare
  `mukoko://` link, which does nothing without the app.
- **No siblings and no gaps yet.** No `.tsx` or `.rs` implements a Discover contract, and none
  records `gaps`. A React or Rust port is done when it passes the same contract.

**Upstream first** (registry `CONTRIBUTING.md`, from #415, for both families): a component an
app needs that Mzizi does not have, or a change to one it has, goes upstream immediately: its
contract in the registry, its build in `@bundu/ui` and its page on docs.mzizi.dev. An app keeps
a local copy only while that upstream pull request is open, marked at the top of the file with
`TODO(mzizi): <upstream PR URL>`. Ask the person before you open an issue or a pull request, or
comment on one: it is public and goes out under their name.

### Changing a contract

1. Edit `contracts/<family>/<name>.contract.json` in the registry and bump its `version`:
   major when a clause, prop, slot or state is removed or narrowed, minor when one is added,
   patch for prose. A new family also needs its directory in `FAMILIES` in
   `__tests__/contracts/contracts.test.tsx` and in bundu-sdk's `scripts/contract-paths.mjs`.
2. Update `contracts/index.json` and the README's coverage table for that family. The test
   fails if either disagrees.
3. Run `pnpm test` in the registry, then `pnpm contracts:fetch <branch>` and `pnpm test` in
   bundu-sdk. The Astro build must pass the new contract before either side merges. Never
   edit the copy in bundu-sdk.

**The detail pattern** (mzizi-registry #429; docs.mzizi.dev/patterns/discover-detail): the
page for one item reached from a discover page uses five more `discover/` contracts, each an
`.astro` and a `.tsx`: `detail-hero` (the page's only `<h1>`, when/where, lead, image or media
slot), `breadcrumb` (named `<nav>`, `aria-current="page"`, BreadcrumbList JSON-LD), `meta-list`
(a `<dl>` of facts), `detail-actions` (Open in Mukoko first, then secondary and share links; no
script) and `related-rail` (DiscoverCards; a scroll-snap row on phones, a grid from 48rem;
hidden when empty).

**Open in Mukoko** is one canonical https universal link, `mukoko.com/open/<service>/<id>`
(`openInMukokoUrl` in `discover-open-link.ts`; `@bundu/ui/discover/open`). `open-in-app` 1.1.0
and `detail-actions` take `service` (`news`, `events`, `weather`, `circles`) and `id`; `href` is
only an override. The apps claim `mukoko.com/open/*` as universal and app links; on the web a
resolver (mukoko-dev/super-app-web `/open/*`) sends the reader to the service's page. Never a
bare `mukoko://` link.

## Reuse before build

**The simplest change is the one you don't write.** Reuse before you build, compose before you
implement, and let one source own each decision. Use this before adding a component, a style or
a page, and during any refactor.

1. **Reuse before build.** Search the registry first: `mzizi_search` or
   `mzizi_execute list_components` over the MCP (`https://mcp.mzizi.dev/mcp`, free), or
   `GET https://api.mzizi.dev/v1/ui`. Then `mz add <name>`: it picks the build for the project, and
   in Rust it names the crate. Never reimplement a primitive that already exists.
2. **Styles are tokens.** Never hardcode a colour, radius, spacing, or motion value —
   consume `var(--…)` (or the `mzizi-tokens` consts in Rust). N1 is the only layer allowed to
   define values, so a rebrand is one edit. A new colour goes in the registry's
   `lib/tokens/palette.source.ts`, and `pnpm tokens:sync` regenerates `styles/globals.css`, the Rust
   tokens and the other emitters from it.
3. **Compose, don't implement.** A page (N6) is a composition of N2 primitives and N3 brand
   components — never inline a `<button>`, a card, or an SVG. Pull spinners, skeletons, and
   badges from N2.
4. **Variants over copies.** Collapse near-duplicate components into one variant table: an
   enum with a `match` in Rust, an `enum` table in Mzizi source, one `cva()` in the React
   build. Express differences as `variant` / `size` props, not new files.
5. **One composition path.** In the React build, compose class names through `cn()` and
   extract shared logic into `lib/` or a hook. In Rust, a pure function beside the component.
   No logic duplicated across files.
6. **Right altitude.** Keep each component self-contained, importing only from the layer
   below on its strand. A primitive that reaches up into page code can't be installed on its
   own.
7. **Delete first.** Prefer removing over adding — dead code, unused props, redundant
   wrappers, commented-out blocks. Less code is less to break, read, and keep true.
8. **Live data, not copies.** Read counts, tokens and doctrine from their source
   (`https://api.mzizi.dev/v1/stats`, `palette.canonical.json`, `mzizi_execute get_tokens`,
   `mzizi_execute get_doctrine`). A baked-in number or duplicated token guarantees drift.

### Checklist

- [ ] Searched the registry before building, and used the Rust build where one exists?
- [ ] All styles are tokens (`var(--…)`), zero hardcoded values outside N1?
- [ ] Page is pure composition of N2/N3, no inlined primitives?
- [ ] Variation expressed as one variant table, not near-duplicate files?
- [ ] One composition path, shared logic extracted once?
- [ ] Each file self-contained and installable, importing only downward?
- [ ] Deleted more than you added where you could?
- [ ] Counts, tokens, and doctrine read live, not hardcoded?

## Contributing a component

**A component is a real file.** `components/registry/n<N>-<label>/<name>.rs` (Rust, compiled by
the node's crate in `mzizi-rs/`) and, for the React build, `<name>.tsx` beside it, which
`pnpm typecheck` (`tsc --noEmit`) and `pnpm lint` check. An error in either fails CI. The
registry has no app to build: CI's `Rust` job runs `cargo fmt`, `check`, `clippy` and the
contract tests, and its `Build` job runs `pnpm build`, which runs every generator in write mode
and fails if that changes a committed file.

| File                                          | What it is                                                        |
| --------------------------------------------- | ----------------------------------------------------------------- |
| `components/registry/n<N>-<label>/<name>.rs`  | the Roots component (a UI component, or a sans-IO server core)    |
| `components/registry/n<N>-<label>/<name>.tsx` | the React build of the same contract                              |
| `registry.json`                               | the manifest `/v1/ui/<name>` and `npx shadcn add` resolve against |

`registry.json` carries the install contract (description, dependencies,
`registryDependencies`, target paths) and **never the source**. The node is derived from the
directory the component lives in, so it cannot disagree with where the file is.

**There is no database.** The registry's files are its data layer (mzizi-registry PR #368), and
a test fails the build if a Supabase import or a `SUPABASE_*` read comes back. Nothing about a
component, including its source, status or history, is written to a table. If you find
instructions anywhere telling you to `INSERT` a component or read a `component_documents` row,
they are stale.

### Step 1 — Decide the node

The architecture is the **Mzizi DNA double helix**: eight nodes (N1–N8) on the engineering
backbone, five rungs (N9–N13) that bridge both backbones, and six strands. The N-numbers are
**labels, not a sequence**.

The node decides the **directory**, the directory decides the **crate** that compiles the Rust
(`mzizi-rs/crate-for-node.json`), and the directory is what the build reads. Choosing the node
and choosing where the file goes are the same decision.

| Node              | Directory            | Crate              | What belongs there                                                          |
| ----------------- | -------------------- | ------------------ | --------------------------------------------------------------------------- |
| N1 tokens         | `n1-tokens/`         | `mzizi-tokens`     | A token value or emitter (colour, spacing, motion, radius), not a component |
| N2 primitive      | `n2-primitives/`     | `mzizi-ui`         | Generic UI: button, card, input, dialog, toolbar, bento-grid                |
| N3 brand          | `n3-brand/`          | `mzizi-brand`      | A branded composition with the mineral palette                              |
| N4 safety         | `n4-safety/`         | none yet           | A conditional-rendering gate: permission, geo, rate limit                   |
| N5 resilience     | `n5-resilience/`     | `mzizi-resilience` | Error boundary, skeleton, offline banner, fallback chain                    |
| N6 pages          | `n6-pages/`          | none yet           | Full-screen layout composition                                              |
| N7 shell          | `n7-shell/`          | `mzizi-shell`      | App container: navigation, routing, lifecycle                               |
| N8 assurance      | `n8-assurance/`      | `mzizi-assurance`  | Instrumentation, a11y audit, RTL conformity, probes                         |
| N9 fundi          | `n9-fundi/`          | `mzizi-fundi`      | Automated healing (a rung)                                                  |
| N10 documentation | `n10-documentation/` | `mzizi-docs`       | Docs, AI instructions, docs infrastructure (a rung)                         |
| N11 discovery     | `n11-discovery/`     | `mzizi-discovery`  | SEO / AIO surfaces: if the machine can't see it, it doesn't exist (a rung)  |
| N12 skills        | none in the registry | none               | Agent skills (a rung), authored in `mzizi-dev/agent-tools/mzizi-skills/`    |
| N13 identity      | `n13-identity/`      | none yet           | A person's Profile and Settings, and the rules behind them (a rung)         |

A node with no crate yet (N4, N6, N13) takes a `.tsx` today. Adding its first `.rs` means adding
its crate and its `crate-for-node.json` entry in the same pull request; `pnpm rust:generate`
refuses Rust that no crate claims.

If you are unsure where something belongs, ask the MCP (`https://mcp.mzizi.dev/mcp`, free, no
account): `mzizi_execute list_components` with `node: N` shows what already lives in a node, and
`mzizi_execute get_architecture` returns the node, rung and strand model with live counts. Never
hardcode counts.

### Step 2 — Write the file

Create it in the directory the node names:

```
components/registry/n3-brand/mzizi-your-component.rs     # the Roots component
components/registry/n3-brand/mzizi-your-component.tsx    # the React build, same contract
```

The Rust file carries `pub const CONTRACT: &str` and follows the rules in "Using a UI component" above: variants as enums, tokens by reference, browser facilities as props, icons as slots,
no helpers shared between components. `.ts` is for a non-rendering module.

That is the authoring step. There is no row to insert and no registration to perform before
writing code: the file _is_ the component, and `cargo test` (for the `.rs`), `pnpm typecheck`
and `pnpm lint` (for the `.tsx`) and `pnpm build` (every derived artifact regenerated, with no
diff) are what tell you it is real.

Naming: N3 brand components take a `mzizi-` prefix. (Components formerly named `nyuchi-*` are
`mzizi-*`, and the old names redirect.) Everything else is the bare name, matching what a
consumer will type in `mz add` or `npx shadcn add`.

### Wiring the Rust into its crate

`pnpm rust:generate` writes the committed copy to `mzizi-rs/crates/<crate>/src/generated/`. Add
the `#[path = "generated/<name>.rs"] pub mod <name_snake>;` line and the `pub use` to the
crate's `src/lib.rs` by hand, and add the component to the crate's `tests/contract.rs`. Edit
the registry file, never the copy. The workspace lints forbid `unsafe_code` and warn on
`missing_docs`; clippy turns the warning into a failure. Cap parallel builds on a small machine
(`CARGO_BUILD_JOBS=2`).

A release is a version bump in `mzizi-rs/Cargo.toml`. On merge to `main`,
`.github/workflows/publish-crates.yml` re-runs the Rust gate and publishes each crate in
dependency order, skipping any version already on crates.io. A published crate name is
permanent. Say in the PR body that components changed, so the site, docs and skills are
updated to match.

### Step 3 — Declare it in `registry.json`

One item, carrying the install contract. `meta` is the part you author; four other fields are
**derived from it** and must not be hand-written.

```jsonc
{
  "name": "your-component-name",
  "type": "registry:ui",
  "description": "Short description of what it does.",
  "dependencies": [],
  "registryDependencies": [],
  "files": [
    {
      "path": "components/registry/n2-primitives/your-component-name.tsx",
      "target": "components/ui/your-component-name.tsx",
      "type": "registry:ui"
    }
  ],
  "meta": {
    "collection": "primitives",
    "owner": "mzizi",
    "useCases": ["Use case 1", "Use case 2"],
    "variants": ["default", "sm", "lg"],
    "sizes": ["default", "sm", "lg"],
    "features": ["cn() for className composition", "data-slot attribute"],
    "a11y": ["ARIA attributes", "Keyboard accessible"],
    "hasDemo": true
  }
}
```

`files[]` lists the `.tsx`: it is the shadcn install contract for the React build. The `.rs`
beside it is not listed; the node's crate compiles it, and `/v1/rs/<name>` serves it with the
crate's name.

**Do not write `title`, `categories`, `docs` or `author`.** `pnpm registry:metadata` derives all
four from `meta` and the repo. `docs` in particular is what the shadcn CLI prints _after_
installing, so it is generated from your `useCases` / `variants` / `sizes` / `features` / `a11y`
rather than duplicated by hand — and an item with no `meta` deliberately gets no `docs`, because
a stub reads as documentation and says nothing.

Then run the generators and let the gates check you:

```bash
pnpm registry:paths        # fill file paths from what is on disk
pnpm registry:metadata     # derive title, categories, docs, author
pnpm registry:normalize    # canonical ordering
pnpm registry:validate     # every item resolves on disk; every dependency addressable
pnpm registry:verify       # the CI drift gate
pnpm typecheck && pnpm lint && pnpm build   # build: every generator; commit what it writes
```

Follow the criteria for the chosen node.

#### Every node: the Rust file

- `pub const CONTRACT: &str` with the clauses the rendered markup must meet (slot, role, touch
  floors, variant tables), evaluated by the crate's `tests/contract.rs` on the rendered markup
- The same `data-slot`, `data-portal` and variant values as the `.tsx`, asserted by the same
  suite; a deliberate divergence is asserted from both sides
- `prefers_reduced_motion: bool` as a prop where the `.tsx` reads the harness's motion
- Icons as `Element` slots, not an icon crate
- Doc comments on every public item (`missing_docs` is a warning, and clippy runs with
  `-D warnings`); no `unsafe`

#### N2 primitive checklist

- No `useMziziHarness` import in the `.tsx`
- `data-slot` attribute on the root element
- `data-portal` attribute pointing at `https://mzizi.dev/components/<name>`
- `cn()` for className composition in the `.tsx`
- No raw Tailwind colours: use semantic tokens (`bg-primary`, `text-foreground`, …)
- Icons from `@/lib/icons` in the `.tsx` (Mzizi's own glyphs), never `lucide-react` directly. A glyph
  Mzizi has not drawn is added in `site-icons.ts` and `lib/icon-names.source.ts`, then
  `pnpm icons:sync`; `__tests__/icons.test.tsx` fails on one that is missing
- **The Bundu floor has two tiers, with a 45px touch hit region and a 24px desktop hit region** (owner, 2026-11-02 and 2026-11-12 for the tiers; the hit floors are the owner's ruling of 2026-11-19, which replaces the 49px touch and 28px desktop hit floors). On touch (a coarse pointer, or a window under 64rem) every interactive control has a 45px hit region and body text is 17px. On a desktop (a fine pointer with hover, 64rem and up, and no coarse pointer anywhere) the desktop hit region is 24px and body text is 15px, with body-large 17px. Captions are 14px on both; nothing readable is under 14px, so use `text-sm` (14px), never `text-[10px]`. Buttons and inputs take their height from the size roles, never `h-12`, `h-14` or `min-h-[44px]`: `h-control` (42px drawn on touch, 36px at desktop density), `h-control-sm`, `size-control-icon`, `h-control-lg` (49px on touch, for hero buttons and calls to action only; owner, 2026-12-22), `h-control-xl` (56px, used by nothing by default), `h-field` (45px drawn on touch and 36px on a mouse, because a native field cannot carry a pseudo-element), as `button.tsx`, `button.astro` and `button.rs` state. Dense controls keep the full hit region: on touch the token layer's `hit-area` rule gives a control a transparent `::after` of `max(100%, var(--target-floor))`, 45px on touch and 24px on a desktop. The rule steps aside for an element with its own `after:` utility, for menu and listbox rows (they take `min-height: var(--target-floor)`), for a calendar day and for an element with `overflow: hidden`; a standalone link that is a target takes `hit-area`, and so does any link drawn as a button that is not a `Button`, because 42px is under the hit region. A smaller visual box, such as a badge, is not a touch target; if it becomes one, give it `min-h-touch-min`. `data-mzizi-sizes="legacy"` on the root is the compatibility alias that restores the pre-2026-11-01 sizes (and steps out of the floor); it is planned for removal in the next major, so set it only to buy time. Contrast floors beside it: body 7:1, non-body 4.5:1, UI 3:1, with five button-label roles held at 4.5:1 (`primary-foreground`, `brand-accent-foreground`, `app-accent-foreground`, `sidebar-primary-foreground`, `destructive-foreground`). `text-base` can collide with `--color-base`: write `text-body` (details in `mzizi-design`).
- **The spacing layers: a default floor and a dense floor for each layer** (owner, 2026-11-19; replaces the 2026-11-04 spacing floor of 14px inset and 7px gaps). Each layer has a default value (the floor at default density) and a dense value (the absolute floor, which nothing goes below). Layers: layout (`--space-page-x` 17, `--space-page-x-wide` 28 or dense 21, then `--space-page-x-lg` 35 and `--space-page-x-xl` 42 on wider screens, `--space-section` 49 or dense 28), containers (`--space-container` 28 or dense 21, `--space-container-gap` 21 or dense 14), cards (`--space-card` 21 or dense 14, `--space-card-gap` 14 or dense 7, `--space-card-stack` 7), controls (`--space-control-x` 17 or dense 12, `--space-field-x` 17 or dense 12, `--space-control-gap` 9 or dense 7, `--space-control-between` 9, `--space-label-gap` 7 or dense 5), chips (`--space-chip-x` 12 or dense 9) and pills and badges (`--space-pill-x` 9 or dense 5, `--space-pill-gap` 5 or dense 3). Every spacing value is a Mzizi number (a multiple of 3, a multiple of 7, or a prime: the Bundu Order), so never 4, 8, 16, 32 or 40. Sibling items in a list, grid or toolbar take `--space-card-gap`, and the label-to-field gap is `--space-label-gap`; both are derived from the number rule, pending the owner's confirmation. Use the components and the layer tokens, and never `p-0`, `px-0`, `gap-0`, a negative margin, `leading-none`, `leading-tight` or an arbitrary `p-[4px]` on a text container or a row of controls without an exception comment (`mzizi-spacing-exempt: <reason>`); pick dense only for data-heavy screens (tables, toolbars, status pills), and never below the dense value. `mz floor` (`@nyuchi/mzizi-cli`) checks each layer's floor where the line names its layer, the 45px and 24px hit floors, and the number rule (as a warning). A registry or `@bundu/ui` older than the layer tokens has none of the custom properties. Details in `mzizi-design`.
- Pill-shaped categories (button, input, avatar, badge, toggle) use `rounded-full`

#### N3 brand checklist

- `mzizi-` prefix on the name
- `useMziziHarness("<name>")` in the `.tsx` for the motion preference (and `log` or
  `LiveRegion` where the component uses them); `prefers_reduced_motion` as a prop in the `.rs`
- The entrance animation off when motion is reduced
- An ARIA role or `aria-label`, and a region that is named in every state, the loading
  skeleton included
- `data-slot` and `data-portal` attributes, in every state
- `focus-visible` ring on interactive elements, and interactive elements with a 45px hit region
- I18N via `Intl` formatters for dates, numbers and currency
- Semantic tokens for status-bearing colours

#### N6 page checklist

- Pure composition: no inline buttons, cards or SVGs
- Accept children/slots for content
- Semantic CSS vars only (`bg-card`, `text-foreground`, `bg-primary`)
- A loading-state prop
- `role="main"` and an `aria-label`

#### N8 assurance checklist

- A sans-IO Rust core (typed input, typed result, every facility behind a trait) in
  `mzizi-assurance`, with the `.ts` module as the React build
- A banner comment identifying the node and purpose
- A configurable rules array
- Optional `onViolation` / `onComplete` callbacks

### Step 4 — Docs and demos

There is nothing extra to write. Docs come from the `meta` you already authored in Step 3
(`useCases`, `variants`, `sizes`, `features`, `a11y`), and `pnpm registry:metadata` turns them
into the `docs` string the CLI prints after install. Set `meta.hasDemo` when a demo exists.

If a prop table is expected, `pnpm props:extract` derives it from the component's own types and
`pnpm props:verify` is the gate. Props are read from the code, never restated beside it.

### Step 5 — Versions and history

There is no status row and no database. A component's version history is the registry's
changelog (`content/changelog/`, generated, checked by `pnpm changelog:generate:check`) and the
rename map. `mzizi_execute get_component` with `include: ["versions"]` returns it. Read what a component
is through the MCP or `https://api.mzizi.dev/v1/ui/<name>` rather than assuming.

### Step 6 — Validate accessibility

If your component introduces a new colour pair, validate it before shipping. The MCP tool is
computed locally and needs no account:

```
mzizi_execute {"operation": "check_accessibility", "arguments": {"foreground": "#FFFFFF", "background": "#0047AB"}}
```

It returns the WCAG contrast ratio with AA/AAA verdicts and whether the pair clears the floor for
its `role`: `body` text at 7:1 (the default), `non-body` text (captions, timestamps, metadata, and
the five button-label roles) at 4.5:1, and `ui` parts (focus rings, control edges) at 3:1. Pass
`role` for anything that is not body text. The tool does not compute APCA, so read the role values in `mzizi_execute get_tokens` for those.

### Step 7 — Before you open the PR

`pnpm check` runs every registry gate CI runs, in order, including `registry:validate`,
`registry:verify`, `tokens:verify`, `changelog:generate:check`, `rust:generate:check`, the
tests and the build. Then the Rust workspace gate:

```bash
pnpm check
cargo fmt --manifest-path mzizi-rs/Cargo.toml --all -- --check
cargo clippy --manifest-path mzizi-rs/Cargo.toml --workspace --all-targets -- -D warnings
cargo test --manifest-path mzizi-rs/Cargo.toml --workspace
cargo package --manifest-path mzizi-rs/Cargo.toml --workspace
```

If you touched `files[]` or `meta`, run `pnpm registry:paths`, `pnpm registry:metadata` and
`pnpm registry:normalize` first; their `--check` twins fail otherwise.

A green run means the item resolves to real files, every dependency is addressable, the derived
fields match `meta`, the Rust compiles, and its contract holds on rendered markup. Say in the PR
body that a component changed, so the site, the docs and the skills are updated to match.

### What to avoid

- **Never put component source in a database row, a JSON document, or any second place.** The
  file under `components/registry/` is the component; everything else is a representation of
  it, and a representation can drift from the code while still looking correct. That is not
  hypothetical here: a `source_code` column once served stale copies for 571 components.
- Never edit `mzizi-rs/crates/*/src/generated/`. It is overwritten by `pnpm rust:generate`.
- Never hand-write `title`, `categories`, `docs` or `author` in `registry.json`. They are
  derived, and a hand-written value is a second source that the next generator run silently
  overwrites.
- Never hardcode hex colour values (except documented third-party brands like Ethereum,
  Google, EcoCash).
- Never use `lucide-react` directly in a `.tsx`; go through `@/lib/icons`, which draws Mzizi's own icons.
- Never use `margin-left` / `padding-right` / `left`; use logical properties
  (`margin-inline-start`, …) for RTL support.
- Never start new work in the React build alone. If a component has a Rust implementation,
  change the Rust and keep the `.tsx` in step.
- Never bump a major version on your own initiative. That is a maintainers' call.

## The React build

`mz add <name>` installs the `.tsx` in an existing React app, for every item that has one. The shadcn
CLI can read the same registry by absolute URL
(`npx shadcn@latest add https://api.mzizi.dev/v1/ui/<name>`); a bare name resolves against shadcn's
own registry and installs a different component. New work does not go into the React build.

## See also

- `docs/roots/RFC-roots.md` in the registry: the inventory, the conversion batches and what
  the API and site still need for Rust-first serving (`/v1/roots` is proposed, not live).
- The `mzizi-language` skill for the clause grammar and `mz contract`.
- The `mzizi-design` skill for the palette, radius, type and the Ubuntu constraints.
- The `mzizi-backend` skill for mounting a server core on Workers.
