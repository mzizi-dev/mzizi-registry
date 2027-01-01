---
name: mzizi-architecture
description: "Use this skill before you start a new Mzizi app, site, console or page, before you add a page to one, and whenever you decide where code, data or a component belongs. Design architecture is the DNA helix (8 nodes, 5 rungs, 6 strands), read live from api.mzizi.dev/v1/architecture or mzizi_execute get_architecture, with what each placement obliges. App architecture puts the shell first: every app or page mounts exactly one shell before anything else (AppShell for a signed-in app, the Dashboard Standard; DiscoverShell for a public browse site, the Discover Standard), then the page patterns, the five application layers, and the rule that a missing component goes upstream. System architecture covers Rust first, Astro as the default UI, Cloudflare Workers, the four API gateways, files as the registry's data layer at a pinned commit, one service per domain database, and what is decided versus built. Use it when an app lacks a shell, a page invents its own chrome, or someone asks how the pieces fit."
---

# Mzizi architecture: design, app and system

Three questions, in this order, before anything is built:

1. **Design architecture.** Where on the helix does this belong, and what does that placement
   oblige it to do?
2. **App architecture.** Which shell frames it? The shell is installed **first**, before the
   first page.
3. **System architecture.** Which service owns the data, which gateway serves it, and what runs
   where?

The rule behind all three is **upstream first**. If the registry lacks a component, a shell or a
pattern that you need, or has one that is wrong, change it in `mzizi-dev/mzizi-registry`, its
contract in `contracts/` and its build in `@bundu/ui`. Keep a local copy only while that pull
request is open, marked `TODO(mzizi): <PR URL>`. Never fork the shell or restyle it locally.

This skill was written against registry v4.70.0 (`05249f9`, 2026-12-26). Versions and counts move, so
read the live sources below rather than this text: `mzizi_execute list_crates` for the Roots crates,
and `npm view @bundu/ui version` for the package that the Bundu products share.

## Design architecture: the DNA helix

The design system is a double helix. Read it live, not from memory:

```bash
curl -s https://api.mzizi.dev/v1/architecture          # nodes, rungs, strands
curl -s https://api.mzizi.dev/v1/architecture/nodes/7  # one node, with its rules
```

On the MCP, call `mzizi_execute get_architecture`, or `mzizi_execute get_architecture node=7` for one node. The
node number is uncapped, so never assume a range.

**Eight nodes.** These are the backbone, and each owns one kind of thing:

| Node | Name             | Owns                                                            | Strand         |
| ---- | ---------------- | --------------------------------------------------------------- | -------------- |
| N1   | Design tokens    | the only node allowed to define CSS values                      | swappable      |
| N2   | Primitives       | the smallest composable unit of UI                              | core-guarantee |
| N3   | Brand components | primitives wrapped in Ubuntu, the only consumers of the harness | shipped        |
| N4   | Safety rails     | input validation, output sanitisation, AI guardrails            | core-guarantee |
| N5   | Resilience       | circuit breakers, retries, timeouts, fallback chains            | core-guarantee |
| N6   | Pages            | composition of N2 and N3, implementing nothing                  | shipped        |
| N7   | Shell            | the app chrome: header, footer, navigation, theme, mounted once | shipped        |
| N8   | Assurance        | observability, health monitoring, SLO tracking                  | core-guarantee |

**Five rungs.** These bridge both backbones: N9 Fundi (self-healing: it consumes N8 signals and
files structured issues for people, and never auto-merges), N10 Documentation, N11 Discovery
(SEO and AIO, preview images, structured data, agent-readiness), N12 Skills (this bundle) and N13
Identity (a person's own pages, Profile and Settings, and the rules behind them; registry 4.57.0).

**Six strands.** Four belong to the engineering backbone: `core-guarantee` (travels unchanged
and cannot be turned off), `shipped` (in the box, but free to evolve), `swappable` (the only fork
seams: tokens, icons and the framework) and `spine`. Two belong to the meaning backbone:
`genetic-code` and `transcription` ("Doctrine is data, not tribal knowledge").

What a placement obliges, from the nodes' own implementation rules:

- **N1 only defines values.** No hex, `rgba()` or inline style outside N1. Everything else reads
  `var(--…)` or its platform equivalent.
- **N6 composes and implements nothing.** A page imports from N2 and N3, never defines a
  primitive, and pulls a spinner or skeleton from N2 rather than inlining one. Pages render on
  the server by default (Astro, no client JavaScript).
- **N7 is singular.** There is one shell per app. It is the only place that holds sticky
  positioning, backdrop blur and theme-provider wiring. It surfaces auth state and never
  implements auth logic. It is responsive from 320px up.
- **N4, N5 and N8 are core guarantees.** You cannot configure accessibility, safety,
  resilience or observability away.
- **N13 belongs to the person.** Profile and Settings are the same pages in every app. An app changes
  its colour, its mark and its own tab, and nothing else. A child's profile is never public. No
  sign-in secret, token or person's data is stored in a component: the app passes values in and gets
  a callback back.

Do not confuse the helix with the five application layers below. They are two models with two
numberings, so never quote a count from one while describing the other.

## App architecture: the shell comes first

The failure this section exists to stop is apps built page by page with no shell installed. Each
one then hand-rolls its own header, nav and footer, drifts from every other app, and loses the
no-JS, density, accessibility and brand-overlay guarantees the shell's contract carries.
**Step one of any new app is the shell.** Step one of any new page in an existing app is to
confirm the page renders inside it.

### 1. Pick the shell from the kind of surface

| Surface                                              | Shell                                    | Standard                                                                   | Contract                            |
| ---------------------------------------------------- | ---------------------------------------- | -------------------------------------------------------------------------- | ----------------------------------- |
| A signed-in app, console or admin surface            | `@bundu/ui/app/AppShell.astro`           | Mzizi Dashboard Standard (docs.mzizi.dev/patterns/dashboard-standard)      | `contracts/app/app-shell`           |
| A public discover or browse site (the Mukoko family) | `@bundu/ui/discover/DiscoverShell.astro` | Mzizi Discover Standard (docs.mzizi.dev/patterns/discover-standard)        | `contracts/discover/discover-shell` |
| A marketing site                                     | none yet: see "Gaps" below               | the `site/` components (`Hero`, `Section`, `Container`, `MineralStrip`, …) | no shell contract                   |

Read the shell's contract before you wire it. The props, slots, `noJs`, `density` and `theming`
there are the specification. On the MCP that is `mzizi_execute get_component app-shell`, and in the
package, `@bundu/ui/contracts/app/*`.

### 2. Install it (Astro, the default)

Ask the person before you install it, unless they already asked for it. `mz add` is the first way:
it writes the shell and every part it needs into `src/components/mzizi/`, and `--dry-run` shows the
files first (the `mzizi-roots` skill says how `mz` works).

```bash
npx @nyuchi/mzizi-cli add app-shell          # a signed-in app
npx @nyuchi/mzizi-cli add discover-shell     # a public discover site
npm install @bundu/ui                        # the stylesheets and brand overlays both read
```

**A Bundu product** (News, Weather, Events, Bundu Family and the consoles) imports the shell, header,
phone menu, Profile and Settings from `@bundu/ui` itself, so that all of them change together. It
needs no copy of its own. Everything that only one app uses still comes in with `mz add`.

Import the tokens and your brand's overlay (colour and mark only) in your global stylesheet, as
the `mzizi-design` skill says. Then describe the navigation as data and wrap **every**
signed-in page in one layout that mounts `AppShell`:

```astro
---
// src/layouts/App.astro: the one layout every signed-in page uses
import AppShell from "../components/mzizi/app-shell.astro";
// A Bundu product: import AppShell from "@bundu/ui/app/AppShell.astro";
import { nav } from "../nav";                      // navigation as data, not markup
const { title } = Astro.props;
---
<AppShell nav={nav} accent="gold" footerLinks={[{ label: "Status", href: "/status" }]}>
  <slot />
</AppShell>
```

A public discover page puts `DiscoverMeta` in `<head>` and `DiscoverShell` in `<body>`, then
`DiscoverHero`. The Discover Standard page has the full order.

Then build pages from the patterns, never from scratch. For a dashboard, that means
`PageHeader` first, then `Toolbar` or `FilterBar`, then `StatTiles`, then content in `Card`,
`DataTable`, `FormLayout`, `EmptyState` or `DetailPanel`. For discover pages, that means
`DiscoverSection`, `ResultGrid`, `DetailHero` and `RelatedRail`. Each has a registry name to add, such
as `mz add app-page-header app-data-table`.

### 3. Check that the shell is there

Run this before you add a page, and in review. An app passes when each line holds:

```bash
# The shell is there: added with mz, or from the package.
ls src/components/mzizi/app-shell.astro src/components/mzizi/discover-shell.astro 2>/dev/null
grep -E '"@bundu/ui"' package.json
# Exactly one layout mounts it.
grep -rlE 'AppShell|DiscoverShell' src/layouts
# Every page uses that layout. List the pages that do not:
grep -rL -E 'layouts/(App|Discover)' src/pages --include='*.astro'
# No page hand-rolls chrome the shell owns.
grep -rnE '<(header|nav|footer)[ >]' src/pages
```

Any page the third command prints, and any match from the fourth, is a page outside the shell.
Move it into the layout. A shell that is missing entirely means step 2 was skipped, so install
the shell before anything else.

### 4. Structure the app's own code: five layers, imports flow down

These layers are local to one application (docs.mzizi.dev/patterns/architecture). They are not
the helix:

| Layer | What it holds                                                                                     |
| ----- | ------------------------------------------------------------------------------------------------- |
| L1    | Shared primitives, installed from the registry and never edited in place                          |
| L2    | Domain composites built only from L1, the first layer that knows what the app is about            |
| L3    | Page sections that arrange L2. They arrange and do not implement                                  |
| L4    | Error boundaries and loading states around every L3 section, so one failure never blanks the page |
| L5    | Routes: data fetching and composition, inside the shell. This is where the network lives          |

A component imports from the layer below, never sideways or upward.

### 5. A React or Rust app

- **React (Next.js) adopts through the registry's `.tsx` builds.** AppShell and DiscoverShell
  have `.tsx` siblings that implement the same contract, and `mz add app-shell` writes them in a React
  project. A project that uses the shadcn CLI gives it the full URL,
  `https://api.mzizi.dev/v1/ui/app-shell`: a bare name installs shadcn's own component and reports
  success.
- **A Bundu product in React** (News, Weather, Events, Bundu Family) mounts
  `mzizi-dashboard-layout` as its one shell (`mz add mzizi-dashboard-layout`). See "Every product looks
  the same around its content".
- **Rust.** `mzizi-shell` (in `mzizi-roots`) carries N7 parts such as the bottom nav, footer,
  command palette, connectivity bar, theme provider, route guard and deep links. **It has no
  AppShell or DiscoverShell.** Both contracts have `rs: null`. A Rust or Astro-with-Roots app
  takes the shell's Astro build and renders Roots components inside it. Do not write a Rust
  shell in an app. See the gaps below.

### 6. Every product looks the same around its content (React since registry 4.56.0, Astro since 4.63.0)

Every Bundu product has the same header, the same floating menu on a phone and the same sidebar
(mzizi-registry#866).

- **In React**, `mzizi-dashboard-layout` puts the three together.
- **In Astro**, put `Header` from `@bundu/ui/app/Header.astro` in `AppShell`'s `header` slot, where it
  takes the place of the top bar, and add `@bundu/ui/app/BottomNav.astro`. An `AppShell` with no
  `header` looks as it did. The two carry no class: `styles/pattern/mzizi-shell.css`, which
  `globals.css` brings in, draws them.

The parts, by their registry names:

- **`mzizi-header`:** the mineral strip, the sidebar button, the mark and name, the sections, and an
  icon group that never changes order: search, the product's own action, profile. Pass
  `icons={{ search, action, profile }}`, and leave out any the product doesn't have; `pillActions` is
  deprecated. Pass your own `navItems` too, because the header has no links of its own.
- **`mzizi-bottom-nav`:** floats over the page on a phone. **Up to five places share the pill evenly**,
  each a full button with its icon and its name (owner, 2026-12-26; registry 4.70.0). Give it four, or
  five when each is a main part of the app. A place with `aside: true` stands to the right as its own
  round button, showing its icon only: use it for something apart, such as search. Until 4.70.0 a fifth
  place stood there by itself. Keep each name to nine letters or fewer, so that it fits on the smallest
  phone. `inFlow` stands it below the page for a screen that fills the window, such as a chat.
  `BOTTOM_NAV_CLEARANCE` keeps the last row clear of it.
- **`mzizi-bottom-nav` in Rust (breaking in the crates' 0.20.0):** `BottomNavItem` has an `icon`, a path
  such as `icon_path("home")` from `mzizi-roots`. End each item in `..BottomNavItem::default()`,
  which also covers `aside`, new in 0.21.0.
- **`app-account-panel` and `app-tab-nav`** (Astro and React, registry 4.63.0): the panel that the header's
  profile button opens, and the views of one page as links.
- **`mzizi-update-prompt`:** tells people that a new version is ready, as a card or a small badge. It has an
  Astro build, `@bundu/ui/app/UpdatePrompt.astro` (`@bundu/ui` 1.3.0); the page opens it with an
  `update-prompt:show` event.
- **`mzizi-sidebar`:** always there, opened from the header. On a phone it slides over the page.
- **The mark follows `brand`:** `nyuchi`, `mukoko`, `kweli`, `bundu` or `bundu-family`. Never redraw it.
- **A long page** (a guide, privacy, a form) takes `mzizi-reading-page`, or `MziziPageBody` inside a shell.
- **A television** takes `mzizi-tv-nav` for the menu, `mzizi-tv-settings` for Settings and
  `use-remote-navigation` for the arrow keys.

### 7. Profile and Settings come from N13, never from the app

Do not build a profile or settings page. Install the module and pass it values:

| Component                   | What it is                                                                                                                                     |
| --------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| `mzizi-identity`            | the rules as plain functions: the shared name, who can see a profile, a child's privacy, saving one choice                                     |
| `mzizi-profile-card`        | the top of both pages: photo, name, and the button between Profile and Settings. Pass `signIn` when nobody is signed in                        |
| `mzizi-profile-tabs`        | the tab bar: You, Interests, Activities and the app's own tab, or General, Notifications, Privacy and Security                                 |
| `mzizi-profile-parts`       | what goes inside: `ThemeChoice`, `DeviceList`, `OrganizationList`, `InterestPicker`, `ActivityPicker`, `AddressForm`, `AppList`, `WelcomeStep` |
| `mzizi-profile-page-layout` | the page around them, inside `mzizi-dashboard-layout`; pass `card`                                                                             |
| `mzizi-tv-settings`         | Settings on a television, holding the same parts                                                                                               |

- **Load the stylesheet.** These parts, `mzizi-tv-nav` and `mzizi-reading-page` carry no class. Load
  `mzizi-profile.css`, `mzizi-tv-settings.css`, `mzizi-tv-nav.css` or `mzizi-reading-page.css` once,
  from the registry's `styles/pattern/`. Without it they are plain. Each sheet opens with the tokens
  it reads.
- **Interests and Activities are tabs**, never a pop-up, and work the same in every app.
- **A change saves by itself** and says when it is saving, saved or not saved. A callback may return a
  promise, and the part waits for it.
- `mzizi-profile-settings` is deprecated: it holds sample data.
- **In Astro** (registry 4.63.0, `@bundu/ui` 1.2.0): `ProfilePage`, `ProfileCard`, `ProfileTabs`,
  `SettingsGroup` and `SettingsRow` from `@bundu/ui/app/`. They need no script: the tabs are links with
  their own address, and the camera and the pencil lead to a form. Import
  `@bundu/ui/styles/pattern/mzizi-profile.css` on those pages; `globals.css` does not carry it.
- There is no Rust build yet.

### Gaps: report them upstream, do not paper over them

These were found in the registry at v4.18.0, still hold at v4.65.0, and are tracked in mzizi-registry#589:

- AppShell and DiscoverShell have no Rust build (`rs: null`), and `mzizi-shell` documents that
  `mzizi-header` and `mzizi-sidebar` wait on N2 ports.
- No shell contract exists for marketing sites (`site/` has no `site-shell`). The N6 doctrine
  names a "Site Standard", but docs.mzizi.dev has no page for it.

When you hit one of these, the answer is a registry issue, not a local shell. An issue or a
comment is public and goes out under the person's name: show them the text and ask before you
open or post it.

## System architecture

What runs where, and who owns what. **Decided** and **built** are different words. Say which one
applies.

- **Rust first, Astro for the UI.** Astro is the default web UI. Underneath, the code is Rust
  first and TypeScript second, and Mzizi's own surfaces have no third UI framework. Components
  are Mzizi Roots (Rust) where a Rust build exists and the React build otherwise, with React
  deprioritised. No third-party UI framework in new work. The one the Roots UI crates were first built on was removed across every Mzizi
  repository on 2026-11-04 (mzizi-registry#635); the Roots rendering target is the registry's decision.
- **Cloudflare Workers** run the services: `api.mzizi.dev` (`mzizi-dev/mzizi-api`, a Hono
  Worker), `mcp.mzizi.dev` (`mzizi-mcp`) and fundi. Containers and bare metal are decided as
  further targets and are not built. The `mzizi-backend` skill has the patterns.
- **Four API gateways.** The Mzizi API (`api.mzizi.dev`, Hono, built), the Nyuchi API (B2B), the
  Mukoko API (consumer) and the Nyuchi Servers API (internal). It is decided that the last three
  are Rust. An app reads through its gateway and never opens a database connection of its own
  for a read the gateway serves. Add the endpoint to the gateway instead.
- **The registry's files are its data layer.** `registry.json`, `components/`, `contracts/` and
  `content/doctrine/` are bundled into the API and the MCP at a pinned registry commit (the
  `x-mzizi-source` header and `catalogue.json` name it). Nothing is read from a database at
  request time. Only the console keeps state, and its move to Cloudflare D1 is decided, not
  built.
- **One owner per domain.** Platform data lives in domain-separated databases (news,
  engagement, identity, entity, places, …). Each is written only by the service that owns it,
  and other services reference its records by id rather than copying them. Doctrine is data:
  read `mzizi_execute get_doctrine`, never a copy in a prompt.
- **Trust is two things.** Assurance levels and attestations come from the one access decision
  in nyuchi-api `gateway/lib/assurance.py`. Read that decision rather than deriving your own,
  and draw them with the `--assurance-*` and `--attestation-*` roles in `mzizi-design`.
- **Every surface is free by default.** Gate only what acts as a person: WorkOS sign-in, with
  401 for a missing token and 403 for a token that lacks the scope.
- **Failures become issues.** N8 signals feed fundi (N9), which files deduplicated GitHub
  issues for people and never merges a fix itself.

## Checklist for a new app or page

- [ ] Helix placement decided, and its node's rules read live.
- [ ] Shell chosen from the surface table, its contract read, and the shell added with `mz add` (or from `@bundu/ui` in a Bundu product).
- [ ] One layout mounts the shell, and every page uses it (the check in step 3 prints nothing).
- [ ] Profile and Settings are the N13 module, not pages of the app's own.
- [ ] Pages built from the Standard's patterns, with no hand-rolled header, nav or footer.
- [ ] Tokens and brand overlay from `mzizi-design`. No local colour, radius, spacing or type. Nothing under the spacing layers' default floors (or below their dense floors): the layer tokens (`--space-control-*`, `--space-label-gap`, `--space-card-*`, `--space-chip-x`, `--space-pill-*`, `--space-container-*`, `--space-page-x`, `--space-section`), 1.5 leading, hit regions of 45px on touch and 24px on a desktop, buttons at 42px on touch with 49px kept for a hero button or call to action, page margins of 17, 28, 35 and 42; `mz floor` passes.
- [ ] Icons from Mzizi's own set (`@/lib/icons`, or `site-icon` in Astro), not from Lucide.
- [ ] Data read through the owning gateway. No new direct database read.
- [ ] Anything missing or wrong in the registry raised upstream, with any local stopgap marked
      `TODO(mzizi): <PR URL>`.

## See also

- `mzizi-design`: tokens, brand overlays, Apple HIG and where Mzizi overrides it, and the Bundu
  floor (17px body and a 45px hit region on touch, 15px body and a 24px hit region on a desktop, 14px captions, the spacing layers with a default and a dense floor each, the number rule, and 1.5 leading) with the desktop density layer.
- `mzizi-roots`: the components, Rust first. "Starting an app" covers project setup, and
  "Contributing a component" covers adding one upstream.
- `mzizi-backend`: Workers and MCP servers.
- `discoverability`: N11 in practice, covering OG images, structured data and agent-readiness.
