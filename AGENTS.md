# AGENTS.md — mzizi-registry

> Vendor-neutral instructions for any AI agent working in this repository. See
> [`CONTRIBUTING.md`](./CONTRIBUTING.md) for the PR process and code standards.

## What this repo is

The canonical Mzizi component registry, brand system, and DNA-helix frontend
architecture. `registry.json` and the component files on disk are the source of truth (no
database). This repo serves no website and no API: the Next.js app that used to live here
was removed, and every public host is served by its own repo (`mzizi.dev` →
`mzizi-dev/mzizi-site`, `app.mzizi.dev` → `mzizi-dev/mzizi-console`, `api.mzizi.dev` →
`mzizi-dev/mzizi-api` (formerly `mzizi-api-gateway`), `mcp.mzizi.dev` → `mzizi-mcp` in `mzizi-dev/agent-tools`).
What it ships is the registry, the token pipeline, the Rust crates (`mzizi-rs/`), the
generators and their checks, and the `lib/` readers the
gateway bundles at a pinned commit. It is a **Mzizi**-governed standard; Nyuchi
operates it. It is **not** Mzizi-the-language (`mzizi-dev/mzizi`) — that's a different
research project that happens to share the org and a name fragment.

`contracts/` holds a versioned, machine-readable contract for each `@bundu/ui` app
component of the Mzizi Dashboard Standard: 60 in `contracts/app/`, in the format
`contracts/schema/component-contract.schema.json` defines, listed in `contracts/index.json`,
with the coverage table in [`contracts/README.md`](./contracts/README.md) and the reference
at [docs.mzizi.dev/registry/contracts](https://docs.mzizi.dev/registry/contracts). Change a
contract here, never the copy in `mzizi-dev/bundu-sdk`; `__tests__/contracts/contracts.test.tsx`
keeps the index and the coverage table honest.

**One contract per component, whatever the language** (owner, 2026-10-05; #427). The contract
file is the only place a component's clauses, checks and density are written, and every format
is held to it. A `.rs` whose `identity` is `contract` is rendered in every state and evaluated
in full by `mzizi-rs/crates/mzizi-roots/tests/contracts.rs` (with `contracts_styled.rs` for the classes); its `pub const CONTRACT` is a
copy written by `pnpm contracts:sync` (never edit it by hand; `pnpm contracts:sync:check` fails
CI on drift). A new component, or a new format of one, starts from its contract.

Local checks use **Vite+** (`vp`), as the org CI does: `vp run test` runs the test script the
`vite-plus / test` job runs, `vp run ci:check` the lint and type check, and `pnpm check` (or
`vp run check`) every gate in order.

### Every component, every format, one place (owner decision 2026-10-04)

This registry is the single source of every component in every format. The order is Mzizi first,
then TypeScript, with native builds (Swift, Kotlin) where they exist (owner, 2026-11-04): `.mz` (the Mzizi
language, from the owner's work in progress), `.rs` (Mzizi Roots, on
Mzizi's own runtime), `.tsx` (React) and `.astro` (pure Astro). `mz add` (the Mzizi CLI, 0.14.1) serves every type (owner direction, not yet built).
One component has one name and one contract; each format is a
sibling file `components/registry/n<N>-*/<name>.<ext>`. CI checks every `.mz` with the language at the commit in
`scripts/mz-commit`. `registry.json` lists one file for each item, the React or TypeScript source (the Rust one
where a part is only in Rust, as `docs-shell` is): the other formats are its siblings on disk and the contract's `implementations`. A `.rs` file with no
`.tsx` beside it is server code (such as `n8-assurance`), has a plain `.ts` sibling (`money`, `site-icons`) or is not
built in React yet (`docs-shell`).

**No third-party Rust UI framework (Dioxus, Leptos, Yew) and no Svelte, anywhere** (owner, 2026-10-20 and 2026-11-04:
"dioxus is out!!!"). Every Rust component runs on Mzizi's own runtime, `mzizi-roots` (#710): `node` is the element tree and
serialiser, `render(&props) -> String` and `node(&props) -> Node` draw a component, a control names its action in the
markup and the module's `Action::read` says what it means, and the `client` feature runs that in a browser. CI fails
when any crate depends on Dioxus. The guards that refuse Svelte imports stay.

**Astro is the default web UI; other stacks get the same component** (owner, 2026-10-05: "Astro
is our default web ui but other may not use Astro"). Mzizi's own sites and apps are built in
Astro, so a component's Astro build is its default build. But consumers in the Bundu ecosystem
may use React (Next.js), Rust (Mzizi Roots) or another stack, so every other build must be complete
and must be the same component, not a fallback or a different design:

- Where builds disagree, the Astro design is the contract and the others follow it, unless the
  owner decides otherwise for that component. For example, `ui/native-select` follows the React
  markup by the owner's choice.
- A non-Astro build matches the Astro build's markup, behaviour and no-JS story. Where Astro uses
  an inline enhancement script, the React build does the same thing in code: `toaster.tsx`
  exports `toast()` and sets `window.toast`, as `toaster.astro`'s script does.
- Never leave a non-Astro build as a different component under the same name. Bring it to the
  contract, or say in the contract's `gaps` why it can't be brought there yet.

**One Mzizi component for each part, and no copy of it** (owner, 2027-01-01: "if the Rust option works fully by itself, I
would drop the Astro version"; "if we can't build it in our own, we build it in Rust with a note to say once the language has
caught up to switch it"). A new part is built once, in Rust, and every other host asks for it:

- **Its rules**, where it has any (a limit, a total, a choice that changes what else can be done), go in
  `mzizi-rs/crates/mzizi-core`, in its family: plain data in, what to show and what the app should hear out, with no browser
  and no HTML in them, so Swift and Kotlin use the same ones. Its README says how to add one.
- **Its markup** is the `.rs` beside it, in `mzizi-roots`. `read` takes the props by the names the contract gives them, and
  the part has a line in `PARTS` (`mzizi-rs/crates/mzizi-roots/src/draw.rs`), which is how another host finds it.
- **In Astro** it is an `.astro` of a few lines with no markup in it: the types of its props, and `draw(...)` from
  `mzizi-part.ts`. Copy `mzizi-registration-card.astro`.
- **In React** it is `<MziziPart name="…" props={…}>` from `mzizi-part-react.tsx`, in a server component. A component marked
  "use client" can't draw one yet, so a React build that such components use stays.
- **Where the language can say it, the part is its `.mz`**, and the `.rs` beside it only gives it the names the other parts
  have: copy `switch.mz` and `switch.rs`. `MZ=… pnpm mz:build` writes the crate `mzizi-written` from every `.mz` whose
  `.rs` uses it, and CI holds the crate to them. An `.mz` with no such `.rs` is a third build of the same contract. Get
  `mz` as the header of `scripts/check-mz.mjs` says. A page that answers taps gets its rules from the same file:
  `WRITTEN` in `scripts/build-core.mjs`.
- **The note to switch it** is the last line of the file's opening comment: `//! Mzizi next, once the language has: …`, with
  what the language still lacks for this part (mzizi-dev/mzizi#153). It takes the names
  that `lib/mzizi-next.json` has, with a semicolon
  between them, and a test reads every one. `pnpm mzizi:next` lists the parts still to
  switch and what each waits for; when the language gains something, its release goes in that file and no note changes.
- `pnpm core:build` builds what a server draws with and what a page loads. It fails where a family is heavier than
  `scripts/build-core.mjs` allows.
- The Astro builds that are here already stay until the owner says which go.

- **Astro (#397).** A `.astro` is pure Astro: no React or any framework under it, no client
  JavaScript unless its contract allows one enhancement script. Registry `.astro` files and
  the framework-free `.ts` modules they use (`ui-utils`, `ui-variants`, `app-nav`,
  `site-icons`, `server-*`) import each other **flat**, the way `mz add --target astro`
  installs them into one directory (`./button.astro`, `./ui-utils`, `./server-cookies.js`); a
  brand asset is `./assets/<file>` under the node's `assets/` directory.
  `vitest.astro.config.ts` resolves flat imports across node directories, tsconfig's
  `rootDirs` does the same for `tsc`, and `pnpm registry:validate` rejects a framework import
  or a flat import that does not resolve. `lib/astro.ts` builds the `/v1/astro/{name}`
  document the gateway serves.
- **Contracts test every format that exists.** `__tests__/astro/contracts.test.ts` renders
  every `.astro` in every contract state (Astro container, no renderer); `__tests__/contracts/
tsx-contracts.test.tsx` renders every `.tsx` whose contract `identity` is `contract` and
  holds it to the whole contract with the same runner (`contracts/runner.ts`);
  `__tests__/contracts/contracts.test.tsx` and the crates' `tests/contract.rs` hold the
  identity of the `.rs` siblings.
- **Packages are built from here.** `mzizi-dev/bundu-sdk` builds `@bundu/ui`'s `.astro`
  components and modules, `@bundu/server`'s helpers (the TypeScript mirror of
  `mzizi-roots-server`, in `n4-safety/server-*.ts`), the brand assets and the contract runner
  from this repo at a pinned commit (`pnpm registry:sync`), and its CI fails on any drift
  (`pnpm registry:check`). Never fix a component there: fix it here and bump the pin.

### A naming collision worth knowing before you grep

**`mzizi-ui` names two different things in this repo**, and confusing them will send you
to the wrong file:

- `mzizi-ui/` at the repo root — a small Cloudflare Worker (`src/index.ts`) that proxies
  `ui.mzizi.dev`, one of two domain-proxy Workers in this repo alongside `mzizi-plus/`.
- `mzizi-rs/crates/mzizi-ui` — the first name of the **Rust primitives**. The components are in
  `mzizi-rs/crates/mzizi-roots` (#710) and this crate re-exports them, as `mzizi-brand` and
  `mzizi-shell` do for theirs.

If an instruction says "mzizi-ui" without a path, ask which one before touching either.

## The two domain-proxy Workers

`lib/domain-proxy.ts` implements a shared proxy handler in front of `https://mzizi.dev`;
each Worker below configures it for a different subdomain and a different subset of the
DNA-helix's 8 nodes / 5 rungs:

| Worker        | Subdomain        | Nodes served                                                                 |
| ------------- | ---------------- | ---------------------------------------------------------------------------- |
| `mzizi-ui/`   | `ui.mzizi.dev`   | N1 tokens, N2 primitives, N3 brand, N6 pages, N7 shell — the viewable strand |
| `mzizi-plus/` | `plus.mzizi.dev` | N4 safety, N5 resilience, N8 assurance — the toolchain                       |

`api.mzizi.dev` is not one of them: the `mzizi-api/` Worker that was generated from the
removed `app/api/` routes was replaced by `mzizi-dev/mzizi-api` (formerly `mzizi-api-gateway`)
on 2026-09-29.

**`mzizi-plus` is slated to move to its own repository, outside this one — make sure any
change to it stays self-contained (no imports reaching back into this repo's `lib/` beyond
`lib/domain-proxy.ts`, which the eventual split needs to either vendor or depend on
explicitly) so that move is a clean extraction, not an untangling exercise.**

## What `mzizi-api` reads from here (formerly `mzizi-api-gateway`)

The gateway's `scripts/extract.ts` bundles these modules at its pinned registry commit:
`lib/registry`, `lib/registry-source`, `lib/db`, `lib/skills`, `lib/samples/data`,
`lib/tokens/palette.generated`, `lib/tokens/brand.source`, `lib/openapi.generated`,
`lib/component-renames` and `lib/rust-crates`, plus `registry.json` and the files those
read. They are a public contract with that repo: renaming or removing one breaks the
gateway's next pin bump.

## Build targets and the four API gateways

Owner decisions, 2026-10-20. These are direction, not built, unless a line says otherwise.

- **Three build targets for Roots and the server crates:** Cloudflare Workers (wasm32),
  containers (a standard OCI image, built with Docker by default and run by any OCI runtime, for example on Fly machines) and bare metal (a native Linux binary).
  Today every Rust crate builds and tests natively, and `mzizi-roots-server`'s dependency-free
  features pass a `wasm32-unknown-unknown` `cargo check`. No Workers adapter, container image or
  axum adapter exists yet; `mzizi-worker` and the axum adapter are designed (`docs/roots/RFC-roots.md` §2.2); the container and bare-metal work waits for the Phase 0 gate (the language's RFC-0016 is approved as design only, owner 2026-10-21).
- **Four API gateways** across the estate. This registry describes only the first; the others
  are named here so that docs do not present one as the whole:
  - **Mzizi API** (`mzizi-dev/mzizi-api`, formerly `mzizi-api-gateway`; `api.mzizi.dev`): the
    free public registry API. Today a Hono (TypeScript) Worker that serves this repo's files.
  - **Nyuchi API (B2B)** (`nyuchi/nyuchi-api`, formerly `nyuchi/api-gateway`; `api.nyuchi.com`):
    external customers with scoped keys. Today FastAPI on Fly. Decided: rebuilt in Rust, with
    the async-writes data gateway as part of that rebuild.
  - **Mukoko API** (`mukoko-dev/mukoko-api`; `api.mukoko.com`, no DNS yet): consumer app
    surfaces. Being built on Workers. Decided: switch to a Rust build.
  - **Nyuchi Servers API** (`nyuchi/nyuchi-servers-api`, formerly `nyuchi/data-gateway`;
    `api.nyuchiservers.com`): internal only, not built. Admin, pay, pipeline, api-keys, agents,
    entitlements, licences, organization, workspaces and `/internal/*`.

  Private repositories are named here, never linked from this public repo.

## Build, test, run

```bash
git clone https://github.com/mzizi-dev/mzizi-registry.git && cd mzizi-registry
pnpm install
```

There is no dev server: nothing here renders a page. `pnpm build` runs every generator in
write mode; CI's `Build` job then fails if that changed a committed file.

**`pnpm check` runs every gate CI runs, in order** — run it before every push:

```bash
pnpm check
# = format:check && lint && lint:colors && lint:md && lint:json && typecheck && test
#   && audit:check && registry:validate && registry:verify && tokens:verify
#   && changelog:generate:check && node-map:generate:check && rust:generate:check && build
```

If `pnpm check` is green, CI will be too.

### The generate/check pattern

Most content in this repo (`registry.json`'s index, the changelog, the OpenAPI spec, the
Rust component copies, the node map, agent skills, brand tokens) is **generated from a
single source and committed**, not read live at request time. Every generator ships a
`--check` twin that fails if the committed output has drifted from its source:

```bash
pnpm registry:normalize   # rewrite registry.json canonically (it's authored, not generated — this just normalizes form)
pnpm registry:verify      # non-mutating: fails if registry.json isn't canonical
pnpm tokens:sync          # regenerate globals.css + palette.generated.ts from lib/tokens/palette.source.ts
pnpm tokens:verify         # non-mutating token-drift check
pnpm rust:generate         # regenerate mzizi-rs's crates/*/src/generated/ Rust component copies
pnpm rust:generate:check   # non-mutating check
pnpm plugin:skills          # copy @nyuchi/mzizi-skills into plugin/skills/ (public plugin) and plugin-dev/skills/ (dev plugin)
pnpm plugin:skills:check    # non-mutating check
```

If you touch a source file that one of these reads, run its generator (or its `--check`,
to confirm you already did) before committing — CI runs the `--check` half of every pair,
and a stale generated artifact is a merge-blocking defect, not a style nit.

The Rust workspace (`mzizi-rs/`) has its own gate, run from that directory:

```bash
cargo fmt --manifest-path mzizi-rs/Cargo.toml --all -- --check
cargo clippy --manifest-path mzizi-rs/Cargo.toml --workspace --all-targets -- -D warnings
cargo test --manifest-path mzizi-rs/Cargo.toml --workspace   # contract tests against the .tsx siblings
```

## Honesty rules — facts that drift, and the rule that catches it

This registry's own docs have shipped stale counts and retired terminology before (see the
git history of this file's predecessor content in README.md). Four facts worth checking
against the live API rather than trusting a prior write-up:

- **The component count moves.** Cite `GET /v1/ui` or `GET /v1/stats` and date the snapshot
  rather than repeating a number from memory.
- **21 colour families, not a five-mineral count.** Seven minerals, seven heritage
  tones, seven experimental — three groups of seven; the older five-mineral phrasing is
  retired.
- **The DNA helix — 8 nodes, 5 rungs, 6 strands — not "axes" or "layers."**
  `/api/v1/architecture/axes` and `/layers/{n}` answer **410 Gone**, deliberately: those are
  retired models, not undocumented ones.
- **File-based, no database at all.** `registry.json` plus files on disk. The registry holds
  no Supabase client, credential or query — the Mzizi console (`mzizi-dev/mzizi-console`) is
  the only thing in the estate that talks to Supabase, and `__tests__/db/no-source-in-database.test.ts`
  fails the build if an `@supabase/*` import or a `SUPABASE_*` read comes back.
  The API (served by `mzizi-dev/mzizi-api`) answers from these files; its
  `/v1/ui/{name}/versions` answers `503` naming the console as the owner of version
  history. Do not "fix" that by adding a database.
- **`/api/v1/search` filters on `node`, not `layer`.** `?layer=` survives only as a
  deprecated alias of `?node=` (it adds `meta.deprecation` and a `Deprecation: true`
  header). Don't document it as anything else, and don't add another `layer` anywhere.

## Site, docs and skills freshness (hard rule)

Owner's rule, 2026-09-30: **mzizi.dev (`mzizi-dev/mzizi-site`), docs.mzizi.dev
(`mzizi-dev/mzizi-docs`) and the agent skills (`@nyuchi/mzizi-skills`) must never lag this
repo.** In the owner's words: "if the skills are outdated, AI and LLMs fail immediately."

- Any change to the components, the Mzizi Roots crates (`mzizi-rs/crates/`), the API data
  (`registry.json`, the `lib/` readers `mzizi-api` bundles, `openapi.yaml`), or the npm packages and
  MCP tools that read this registry changes what the site, the docs and the skills must say.
- `@nyuchi/mzizi-skills` (in agent-tools, `mzizi-skills/`) tracks every language and
  component change as closely as the site and docs do. All three copies serve the same
  current version: npm, `mzizi_get_skills` on mcp.mzizi.dev, and `/v1/skills` on
  api.mzizi.dev, which reads the skills through this repo's `@nyuchi/mzizi-skills`
  dependency and the gateway's registry pin.
- Three standing freshness agents, one each for the site, the docs and the skills, check
  upstream state against what those surfaces say, and open PRs whenever anything drifts.
- **A PR here that changes something user-visible must say so in its body, under a
  `Site/docs/skills impact` heading**, so the freshness agents pick it up. Name what changed
  and which pages, sections or skills it affects. If nothing user-visible changed, write
  "None".

## Changelog (hard rule)

Owner's rule, 2026-09-30: "changelogs are super important".

- **Every PR that changes behaviour, shipped content, an API response, a published package
  or crate, a default, a dependency or a documented fact adds an entry under
  `## [Unreleased]` in `CHANGELOG.md`**, in the same PR. Use a
  `### <Kind> — <what changed> (<date>, #<PR>)` heading, where Kind is a Keep a Changelog
  heading (Added, Changed, Deprecated, Removed, Fixed, Security), mark breaking changes
  **Breaking**, and say what changed for a consumer of the registry or the API, not the
  commit text.
- The `changelog / entry required` check (`.github/workflows/changelog.yml`) fails a PR
  without one. PRs that touch only `.github/`, lockfiles or lint config pass, and pure CI,
  lint or typo PRs can carry the `no-changelog` label instead.
- The logic is `scripts/changelog-gate.sh`, tested by `scripts/changelog-gate.test.sh`.
  Keep both identical to the copies in the other Mzizi repositories.
- `CHANGELOG.md` is the human narrative. A release also adds its machine-readable record to
  `content/changelog/releases.json`, which `/v1/changelog` on api.mzizi.dev serves (through
  the gateway's registry pin).

## Upstream first (hard rule)

Owner's rule, 2026-10-04: "anything new that is not in Mzizi, or altered from the Mzizi
ones, we need to adjust Mzizi so the design is always updating so we maintain consistency."

- **A component an app needs that Mzizi does not have, or a change to one Mzizi has (a
  prop, a variant, a state, a fix), goes upstream to Mzizi immediately**: its contract in
  this registry (`contracts/`), its build in `@bundu/ui` (`mzizi-dev/bundu-sdk`), and
  its page on docs.mzizi.dev, in the same piece of work.
- **An app keeps a local copy only while that upstream PR is open**, marked at the top of
  the file with `TODO(mzizi): <upstream PR URL>`, and deletes it when the release that
  carries the change is installed. A local fork, restyle or wrapper with no open upstream
  PR is a bug, whoever wrote it.
- The standards this protects: the Dashboard Standard (`contracts/app/`, #404) and the
  Discover Standard (`contracts/discover/`, #413). Both say "do not fork; fix upstream".

## A link this file replaces

`README.md` used to point to `CLAUDE.md §14` for "the version-bump propagation surfaces" —
that file does not exist in this repository (checked: no `CLAUDE.md` anywhere in the tree).
Whatever that section said has not been reconstructed here; if you know what it should say,
add it as its own section rather than re-creating a dead link.

## Naming and ownership

- Mzizi is owned and governed by **Mzizi**; **Nyuchi** operates and develops it. It is not
  a Nyuchi product — anyone in the Bundu ecosystem consumes it, direction-setting flows
  through Mzizi.
- Brand wordmarks take an initial capital in prose (owner decision, 2026-11-23): Mzizi, Bundu,
  Nyuchi, Fundi, Mukoko, Shamwari, Kweli. Code identifiers keep their own spelling: package
  names, repository names, domains, slugs and anything in backticks stay lowercase.
- There are no "sister brands" (owner decision, 2026-11-23). The Bundu ecosystem has pillars
  (Bundu Labs, Nyuchi Africa, Mukoko, Shamwari AI), and under them initiatives and projects;
  Mzizi is a shared foundation, and Kweli, Mukoko Events, Lingo and Circles are Mukoko apps.
  Shamwari is "open-weight AI" or "AI with open weights", never "sovereign AI".
- `mzizi-dev/agent-tools` is **private** — do not link it in anything public-facing; name
  it in prose instead.

## Further reading

- [`CONTRIBUTING.md`](./CONTRIBUTING.md) — PR process, code standards.
- [`SECURITY.md`](./SECURITY.md) — vulnerability reporting.
- [`CHANGELOG.md`](./CHANGELOG.md) — the change history, written by hand in every PR (see
  "Changelog" above). [`.github/workflows/release.yml`](./.github/workflows/release.yml)
  tags a GitHub release when `package.json`'s version is new; it does not write the
  changelog. [`.github/workflows/publish-crates.yml`](./.github/workflows/publish-crates.yml)
  publishes any crate version not yet on crates.io and tags it `mzizi-rs-vX.Y.Z`. Both run
  on merge to `main` with `RELEASE_BUMP_TOKEN`; nobody pushes a tag by hand.
  [`.github/workflows/notify-pin-bots.yml`](./.github/workflows/notify-pin-bots.yml) also
  runs on every push to `main`: it sends `registry-main-moved` to the registry pin bots in
  mzizi-api (formerly mzizi-api-gateway) and agent-tools, so api.mzizi.dev and mcp.mzizi.dev follow `main`
  without waiting for the bots' hourly run.

## Release notes (hard rule)

Owner, 2026-11-04: "Every release should have release notes too with a changelog."

- **Every GitHub release carries notes built from `CHANGELOG.md`**, never GitHub's auto text:
  the entries added since the previous release (`.github/scripts/release_notes.py`) and a "Full
  changelog" compare link. That covers the minor release `release.yml` makes on `main` and the
  pre-release for each staging patch tag (`staging-version.yml` tags with the org workflow's
  `create-release: false`, then its `release` job writes the notes).
- **A release with no changelog content fails its job.** A minor release builds its notes
  before it pushes the tag, so a failure tags nothing. A staging patch whose merge added no
  entry (the changelog gate exempts CI, lockfiles, lint config and typos) says so in its notes.
- **Notes are set when the release is created.** `.github/scripts/publish-release.sh` makes a
  draft with the notes and publishes it once. Never `gh release edit` a published release
  (immutable releases); a re-run leaves a published release alone.
- **A release PR's body carries the same notes.** Before merging a `release/` PR into `main`,
  paste the notes it will release (the `release notes / release PR` job prints them in its run
  summary) into the PR body, so they exist before publish.
- `.github/scripts/release_notes.py`, `publish-release.sh` and their tests are identical in
  every Mzizi repository that carries them (mzizi-api, mzizi-docs, mzizi-site, mzizi-registry,
  agent-tools). Change them everywhere together.

## Track big work in GitHub issues

Any substantial build, migration, investigation or multi-step task gets a GitHub issue in the repo that owns it — before or as work starts — so another session, agent or person can pick it up.

- The issue holds the goal, the owner's decisions (verbatim where given), the plan, acceptance criteria, owner-only steps and links.
- Every PR references its issue (`Refs #n`; `Fixes #n` only when the merge completes it).
- Post progress, decisions and a hand-off note (what's done, what's left, branch names) as issue comments — at each merge and before a session or agent finishes.
- Work spanning repos gets a tracking issue that links the per-repo issues.
- Never put secrets, credential status or exploitable detail in issues on public repos.

## Merge convention

Read off the repo rulesets on 2026-11-03 (`gh api repos/mzizi-dev/<repo>/rulesets`); the rulesets are the authority if this drifts.

- **Merge method.** Squash merges through the merge queue: `gh pr merge <n> --squash --auto`. Never `--admin`. Rebase and merge commits are not how PRs land. Org admins can bypass the rulesets; agents never do.
- **The `staging` queue.** Target config: `merge_method` `SQUASH`, `min_entries_to_merge_wait_minutes` `0`, up to 5 entries built and merged together, grouping `ALLGREEN`, check timeout 60 minutes. The owner applies it in the repo rulesets (agents cannot write them). Until `merge-queue-staging` reads `SQUASH` and `0`, it still rebases and waits 5 minutes: keep every branch **linear** (no merge commits), because a rebase queue drops a branch that carries one with `MERGE_CONFLICT`. `staging` keeps `required_linear_history`, non-fast-forward blocking, 0 required approvals and required thread resolution.
- **The `main` queue.** `MERGE`, no wait. Leave it: a release lands as one squash commit and the trees match.
- **Enqueue as soon as the gate is met** (complete, CI green, verified at runtime, `/code-review` run with findings resolved; see "Dev skills, progress reports and the merge gate" below). Do not park a green PR.
- **Every PR body carries one issue line** for the `issue attached` check: `Refs #n`, `Closes #n` or `No issue: <reason>`. Re-running that check needs the PR closed and reopened or the body edited.
- **Releases.** `main` is released from `staging` by a `release/` branch made of `main` plus `staging`'s exact tree, squashed. The owner approves **major** releases only. Minor and patch releases (every merge to `main`, tagged from its PR title), and merges of green PRs that have passed review, are done by agents following the repo's playbook, without asking the owner (owner, 2026-11-02).
- **Forward-port before you release.** The release-version-check gate fails a release PR while `main` has commits `staging` lacks (the registry-pin bot's commits, usually). Forward-port them to `staging` first, then cut the release. Do not push to the pin bot's branch (`bot/registry-pin`) unless you are taking the bump over.
- **Sync back after a release.** The squash commit on `main` is never in `staging`'s history. If the trees differ, open a sync PR into `staging` from a branch off `staging` with `origin/main` merged in, squashed. Compare trees (`git diff origin/main origin/staging`), not commit counts.

## Dev skills, progress reports and the merge gate

Load the Mzizi **dev skills** before starting work: `mzizi_get_skills category=dev` on the Mzizi MCP (`mcp.mzizi.dev`), or `@nyuchi/mzizi-skills` from npm. They are `digital-hygiene`, `progress-report`, `ship-release`, `registry-propagation` and `pr-gates`.

- **Digital hygiene.** Check free disk before starting, clone only under `$TMPDIR`, share build caches, and audit, then delete, your clones once the work merges (`digital-hygiene` skill).
- **Clone isolation.** Clone only into a directory unique to you; never touch another agent's.
- **Progress reports.** All dev work runs on a 10-minute progress-report loop (`progress-report` skill): measured bars, what changed, and a final "Needs you:" line. Report ticks never release a major without the owner's go-ahead. The owner approves major releases only. Minor and patch releases (every merge to `main`, tagged from its PR title), and merges of green PRs that have passed review, are done by agents following the repo's playbook, without asking the owner (owner, 2026-11-02).
- **Merge gate.** Merge only when the work is complete, CI is green, it's verified at runtime, and `/code-review` has run with findings resolved.
