# Mzizi

> The canonical component registry, brand system, and DNA-helix frontend architecture for the Bundu ecosystem — an open-architecture project of the Bundu Foundation, owned and operated by Mzizi.

[![CI](https://github.com/mzizi-dev/mzizi-registry/actions/workflows/ci.yml/badge.svg)](https://github.com/mzizi-dev/mzizi-registry/actions/workflows/ci.yml)
[![Release](https://github.com/mzizi-dev/mzizi-registry/actions/workflows/release.yml/badge.svg)](https://github.com/mzizi-dev/mzizi-registry/actions/workflows/release.yml)
[![CodeQL](https://github.com/mzizi-dev/mzizi-registry/actions/workflows/github-code-scanning/codeql/badge.svg)](https://github.com/mzizi-dev/mzizi-registry/security/code-scanning)
[![License: Apache 2.0](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://www.apache.org/licenses/LICENSE-2.0)

**Releases:** [latest](https://github.com/mzizi-dev/mzizi-registry/releases/latest) | **API:** [api.mzizi.dev](https://api.mzizi.dev/v1/ui) | **Console:** [app.mzizi.dev](https://app.mzizi.dev) | **MCP:** `mcp.mzizi.dev/mcp` | **Docs:** [docs.mzizi.dev](https://docs.mzizi.dev)

> **This repo serves no website and no API.** It is the registry's source: `registry.json`, the
> component files, the token pipeline, the Rust crates and the generators that check them. The
> public hosts are served by other repos, which read this one — see
> [Where each host is served from](#where-each-host-is-served-from).

---

## What is Mzizi?

**Mzizi** (Swahili for _root_) installs like any shadcn registry, one command, into any
project — but underneath the install command is a bet most registries don't make: **the
same component, verified twice, in two languages.** Every primitive with a Rust sibling
ships a `.tsx` and a `.rs` version that a contract test asserts agree on variants,
`data-slot` names, and classes — not two implementations that happen to look similar, one
source of truth checked from both directions.

```bash
npx shadcn@latest add https://api.mzizi.dev/v1/ui/button
```

**748 registry items** (`registry.json`: 538 `registry:ui`, 105 `registry:block` and 105 libraries, hooks and other items) across 8 architectural nodes and 5 rungs, served from disk —
`registry.json` and the component files in this repo are the source of truth, not a
database. **21 colour families.** **One MCP server** (served from `mzizi-dev/agent-tools`) any AI
client can install against.
`registry.json` lists one file for each item, its React or TypeScript source, because that is the file the
shadcn CLI installs. The Astro, Rust and Mzizi builds of the same component are the files beside it with the
same name (`.astro`, `.rs`, `.mz`), and its contract names them under `implementations`.
Nothing here is a Nyuchi product: it's a Mzizi-governed standard the whole Bundu ecosystem
(Mukoko's consumer apps, Nyuchi's enterprise products, the other projects in the Bundu ecosystem) installs from the same
place.

Install several at once:

```bash
npx shadcn@latest add \
  https://api.mzizi.dev/v1/ui/card \
  https://api.mzizi.dev/v1/ui/dialog \
  https://api.mzizi.dev/v1/ui/data-table
```

Every install carries the canonical typography (Noto Sans / Noto Serif / JetBrains Mono),
the 21-family palette, the DNA-helix architecture, the pill-button identity, and the 56px
touch-target floor.

---

## Where each host is served from

The Next.js app that used to live here (the `mzizi.dev` portal, the `/api/v1` routes and the
`mzizi-api` Worker generated from them) has been removed. Every public host is now served by
its own repo:

| Host                                           | Served by                                                                                                                                                                                                         |
| ---------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`mzizi.dev`](https://mzizi.dev)               | [`mzizi-dev/mzizi-site`](https://github.com/mzizi-dev/mzizi-site) (Astro)                                                                                                                                         |
| [`app.mzizi.dev`](https://app.mzizi.dev)       | [`mzizi-dev/mzizi-console`](https://github.com/mzizi-dev/mzizi-console) (Astro)                                                                                                                                   |
| [`api.mzizi.dev`](https://api.mzizi.dev/v1/ui) | [`mzizi-dev/mzizi-api`](https://github.com/mzizi-dev/mzizi-api) (formerly `mzizi-api-gateway`; a Hono TypeScript Cloudflare Worker), built from this repo's `registry.json` and `lib/` readers at a pinned commit |
| `mcp.mzizi.dev`                                | The `mzizi-mcp` Worker in `mzizi-dev/agent-tools` (private)                                                                                                                                                       |
| [`docs.mzizi.dev`](https://docs.mzizi.dev)     | [`mzizi-dev/mzizi-docs`](https://github.com/mzizi-dev/mzizi-docs) (Mintlify)                                                                                                                                      |
| [`ui.mzizi.dev`](https://ui.mzizi.dev)         | `mzizi-ui/` in this repo — a domain-proxy Worker in front of `mzizi.dev` for the viewable strand (tokens, primitives, brand, pages, shell)                                                                        |
| `plus.mzizi.dev`                               | `mzizi-plus/` in this repo — the same proxy for the toolchain nodes (safety, resilience, assurance, fundi, documentation, discovery)                                                                              |

`mzizi-rs/` is the Rust half of the bet above: a Cargo workspace whose `mzizi-ui` crate
(N2 primitives) and `mzizi-tokens` crate (generated from the same palette source as the
CSS custom properties) are compiled and contract-tested in CI, not just committed as text.
`mzizi-roots` is the Dioxus-free core (step 1 of [#710](https://github.com/mzizi-dev/mzizi-registry/issues/710)):
an element tree (`mzizi_roots::node`) whose serialiser escapes every text node and attribute, and the
eight components that already render through it, unstyled: alert, badge, card, chart, progress,
separator, safe-area-frame and markdown-renderer. The other Rust components still use Dioxus, in
`mzizi-ui`, `mzizi-brand` and `mzizi-shell`, until they move onto the core (see
[`docs/roots/RFC-roots-renderer.md`](docs/roots/RFC-roots-renderer.md)).

A part is built once, in Rust. `mzizi-core` is what is under it and is not drawing: its rules, for every host, Swift and
Kotlin included. `mzizi-roots` draws it, for a Rust app and, through `mzizi-part.ts`, for an Astro or a React page. The
ticket card (`mzizi-registration-card`) is the first part done this way. `mzizi-core-host` puts both behind a WebAssembly
module and a C interface, and is not published.

The server crates are host-agnostic and are meant for three build targets: Cloudflare Workers,
containers and bare metal (owner decision, 2026-10-20). Every Rust crate builds and tests natively
today. No Workers, container or bare-metal host adapter is built yet; the container and bare-metal work is
designed and waits for the Phase 0 gate (see
[`docs/roots/RFC-roots.md`](docs/roots/RFC-roots.md) §2.2).

`contracts/` holds a versioned, machine-readable contract for each `@bundu/ui` app
component of the Mzizi Dashboard Standard: 60 in `contracts/app/`, in the format
`contracts/schema/component-contract.schema.json` defines, listed in `contracts/index.json`.
[`contracts/README.md`](./contracts/README.md) has the coverage table; see
[docs.mzizi.dev/registry/contracts](https://docs.mzizi.dev/registry/contracts).

---

## AI-Native: MCP server and plugin

There is **one** Mzizi MCP server: `https://mcp.mzizi.dev/mcp` (Streamable HTTP), the
`mzizi-mcp` Worker in `mzizi-dev/agent-tools` (a private repo), also published as the stdio
bin `@nyuchi/mzizi-mcp`. It is **free with no account**. Every tool works anonymously
(rate-limited per IP) except `mzizi_fundi` and `mzizi_report_issue`, which act as your Mzizi
console user: connect to `https://mcp.mzizi.dev/mcp/signin` instead to sign in up front.
`api.mzizi.dev/v1` stays open and unauthenticated too.

```json
{
  "mcpServers": {
    "mzizi": {
      "type": "http",
      "url": "https://mcp.mzizi.dev/mcp"
    }
  }
}
```

Ask the server what it offers rather than trusting a list here: `tools/list`, or
[`catalogue.json`](https://mcp.mzizi.dev/catalogue.json) over plain HTTP. The `mzizi_*` tools
answer from this registry at the commit the server pins; the `docs_*` tools are forwarded to
docs.mzizi.dev. `mzizi_get_skills` serves the agent skills (`category` `dev`, `design`,
`language` or `build`), so a client that cannot install skills can fetch them over MCP.

### The `mzizi` plugin: Claude Code and Codex

The plugins live in [`mzizi-dev/mzizi-plugin`](https://github.com/mzizi-dev/mzizi-plugin). `mzizi`
carries the seven public agent skills and connects the MCP server above; it runs nothing on your
machine. `mzizi-dev` carries the dev workflow skills and the house-rules hooks, for Claude Code
only.

```text
# Claude Code
/plugin marketplace add mzizi-dev/mzizi-plugin
/plugin install mzizi@mzizi

# Codex
codex plugin marketplace add mzizi-dev/mzizi-plugin
codex plugin add mzizi@mzizi
```

Until 2026-12-22 people installed them from this repository, so `.claude-plugin/marketplace.json`
and `.agents/plugins/marketplace.json` stay here and point there: those installs keep updating.
Never remove the two files or rename the marketplace `mzizi`. `plugin/` and `plugin-dev/` are the
last copies from before the move. Nothing here installs them; they go once the Claude plugin
directory's submission, which is tied to `plugin/`, has been replaced.

How to connect every other client (Claude.ai, Claude Desktop, the Claude API, ChatGPT,
Cursor, VS Code, Gemini CLI, OpenCode and more) is on
[docs.mzizi.dev/toolchain/connect](https://docs.mzizi.dev/toolchain/connect).

The fundi agent, the CLI, the `mzizi-skills` bundle and the MCP Worker all live in
**`mzizi-dev/agent-tools`**, a private repo, not this one.

---

## The palette — 21 colour families

Seven African minerals, seven heritage tones, seven experimental. Values are generated from
`lib/tokens/palette.source.ts` in this repo (`pnpm tokens:sync`) — not from a database; the
live values are served at [`GET /v1/brand`](https://api.mzizi.dev/v1/brand).

| Mineral    | Role         | Family     | CSS Variable         |
| ---------- | ------------ | ---------- | -------------------- |
| Cobalt     | Knowledge    | deep-earth | `--color-cobalt`     |
| Tanzanite  | Identity     | deep-earth | `--color-tanzanite`  |
| Malachite  | Growth       | deep-earth | `--color-malachite`  |
| Sodalite   | Intelligence | deep-earth | `--color-sodalite`   |
| Gold       | Value        | hand       | `--color-gold`       |
| Terracotta | Community    | hand       | `--color-terracotta` |
| Copper     | Stewardship  | hand       | `--color-copper`     |

Alongside the minerals: the seven heritage tones (indigo, savanna, baobab, sunset, river,
hematite, kalahari), the status set (success/warning/info/error/neutral/offline/syncing),
and the experimental seven (ember, acacia, fern, lagoon, storm, dusk, protea) — 21 families
in all. See [`GET /v1/brand`](https://api.mzizi.dev/v1/brand) for the full, live palette.

**Buttons are always pill-shaped (`rounded-full`)** — a brand identity decision, not a
radius scale value.

---

## API

`api.mzizi.dev` is served by
[`mzizi-dev/mzizi-api`](https://github.com/mzizi-dev/mzizi-api) (formerly `mzizi-api-gateway`), not by
this repo. The gateway bundles this repo's files — `registry.json`, the component sources
and the `lib/` readers (`lib/registry`, `lib/db`, `lib/skills`, `lib/tokens`, …) — at a
pinned commit. The spec stays here in [`openapi.yaml`](openapi.yaml) (inlined into
`lib/openapi.generated.ts`, which the gateway serves at `GET /openapi`).

Resource paths serve under both `/v1/` (canonical) and `/api/v1/`. The registry holds no
database: every route answers from those files. The one route marked **503** is data this
API does not hold.

| Endpoint                                                               | Method   | Description                                                                                   |
| ---------------------------------------------------------------------- | -------- | --------------------------------------------------------------------------------------------- |
| `/api/v1`                                                              | GET      | Discovery document                                                                            |
| `/api/v1/ui`                                                           | GET      | Component registry index                                                                      |
| `/api/v1/ui/{name}`                                                    | GET      | Component source + metadata (shadcn format)                                                   |
| `/api/v1/ui/{name}/docs`                                               | GET      | Structured docs from the item's `meta` block in `registry.json`                               |
| `/api/v1/ui/{name}/versions`                                           | GET      | Component version history — **503**; the history is console data, not the registry's          |
| `/api/v1/brand`                                                        | GET      | Brand system (minerals, typography, spacing)                                                  |
| `/api/v1/architecture`                                                 | GET      | Full architecture snapshot                                                                    |
| `/api/v1/architecture/nodes/{n}`                                       | GET      | One node or rung of the helix (`n` is uncapped)                                               |
| `/api/v1/architecture/axes`, `/layers/{n}`, `/frontend/{axes\|layers}` | GET      | **410 Gone** — retired models                                                                 |
| `/api/v1/ubuntu/pillars`, `/ubuntu/principles`                         | GET      | The Five Ubuntu Pillars / Principles                                                          |
| `/api/v1/docs`, `/docs/{slug}`                                         | GET      | **410 Gone** — long-form docs moved to docs.mzizi.dev                                         |
| `/api/v1/changelog`, `/changelog/{version}`                            | GET      | Release history                                                                               |
| `/api/v1/ai/instructions{,/{name}}`                                    | GET      | AI instruction sets; `{name}` matches a set's name, then its target                           |
| `/api/v1/skills{,/{name},/summary}`                                    | GET      | Published agent skills                                                                        |
| `/api/v1/search?q=&node=&category=`                                    | GET      | Component search; `?layer=` is a deprecated alias of `?node=`                                 |
| `/api/v1/ecosystem`                                                    | GET      | Architecture principles + framework decision                                                  |
| `/api/v1/data-layer`                                                   | GET      | Local-first + cloud layer specification                                                       |
| `/api/v1/pipeline`                                                     | GET      | Open data pipeline (Redpanda, Flink, Doris)                                                   |
| `/api/v1/sovereignty`                                                  | GET      | Technology sovereignty assessments                                                            |
| `/api/v1/stats?days=`                                                  | GET      | Usage metrics shape (CC BY 4.0, `?days=7\|30\|90`) — always zeroed; telemetry is console data |
| `/api/v1/health`                                                       | GET      | Service health check                                                                          |
| `/mcp`                                                                 | POST/GET | **308** → `mcp.mzizi.dev/mcp` (the one MCP server)                                            |

---

## Open Data & Observability

Usage metrics are public by design. The `/observability` dashboard left with the Next.js
portal. Raw data:
`GET https://api.mzizi.dev/v1/stats` — licensed CC BY 4.0.

---

## Tech Stack

| Layer                | Technology                                                                                                                                       | Version        |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ | -------------- |
| Language             | TypeScript (strict mode)                                                                                                                         | 6.0.3          |
| Styling              | Tailwind CSS 4 + CSS custom properties                                                                                                           | 4.2.4          |
| Component Primitives | Radix UI + Base UI                                                                                                                               | radix-ui 1.4.3 |
| Variant Management   | class-variance-authority (CVA)                                                                                                                   | 0.7.1          |
| Charts               | Recharts                                                                                                                                         | 3.8.1          |
| Forms                | react-hook-form + zod                                                                                                                            | 7.73.1 / 4.3.6 |
| Registry storage     | `registry.json` + component files on disk — no database                                                                                          | —              |
| Rust                 | `mzizi-rs/` workspace — `mzizi-ui` (its third-party UI framework is being replaced by Mzizi's own render path, #635), `mzizi-tokens` (generated) | —              |
| Testing              | Vitest, `cargo test` for the Rust half                                                                                                           | 5.0.2          |
| CI/CD                | GitHub Actions — this repo deploys no app                                                                                                        | —              |

See [`AGENTS.md`](./AGENTS.md) for the full command reference, the CI gate list, and what an
agent working in this repo needs to know before pushing.

---

## Ecosystem

| Repository                                                                                       | URL                                                | Role                                                                                                        |
| ------------------------------------------------------------------------------------------------ | -------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| **[mzizi-dev/mzizi-registry](https://github.com/mzizi-dev/mzizi-registry)** (this repo)          | —                                                  | Component registry source, tokens, Rust crates, DNA-helix doctrine                                          |
| **[mzizi-dev/mzizi](https://github.com/mzizi-dev/mzizi)**                                        | —                                                  | Mzizi **the language** — the Rust compiler research project. Not the registry                               |
| **[mzizi-dev/mzizi-console](https://github.com/mzizi-dev/mzizi-console)**                        | [app.mzizi.dev](https://app.mzizi.dev)             | The Mzizi console                                                                                           |
| **[mzizi-dev/mzizi-api](https://github.com/mzizi-dev/mzizi-api)** (formerly `mzizi-api-gateway`) | [api.mzizi.dev](https://api.mzizi.dev/v1/health)   | The Mzizi API: the registry API as a Hono (TypeScript) Cloudflare Worker                                    |
| **[mzizi-dev/mzizi-docs](https://github.com/mzizi-dev/mzizi-docs)**                              | [docs.mzizi.dev](https://docs.mzizi.dev)           | Mzizi's documentation — the one home for Mzizi docs (Mintlify)                                              |
| **mzizi-dev/agent-tools** (private)                                                              | npm packages                                       | Mzizi tooling — `mzizi-mcp` worker, `mzizi-sdk` (with the Fundi agent), `mzizi-skills`, `mzizi-console-app` |
| **nyuchi/nyuchi-platform** (private)                                                             | [platform.nyuchi.com](https://platform.nyuchi.com) | Nyuchi Console — B2B platform                                                                               |
| **bundu-labs/bundu-docs** (private)                                                              | [docs.bundu.org](https://docs.bundu.org)           | Bundu's own product documentation (not Mzizi's docs)                                                        |
| **nyuchi/nyuchi-docs**                                                                           | [docs.nyuchi.com](https://docs.nyuchi.com)         | Nyuchi engineering documentation (not Mzizi's docs)                                                         |
| Mukoko                                                                                           | [mukoko.com](https://mukoko.com)                   | Africa's super app                                                                                          |
| Mukoko Weather                                                                                   | [weather.mukoko.com](https://weather.mukoko.com)   | Hyperlocal forecasts, farming intelligence                                                                  |
| Mukoko News                                                                                      | [news.mukoko.com](https://news.mukoko.com)         | Pan-African news aggregation                                                                                |
| Mukoko Events                                                                                    | [events.mukoko.com](https://events.mukoko.com)     | Events and cultural gatherings                                                                              |
| Shamwari                                                                                         | [shamwari.ai](https://shamwari.ai)                 | AI companion with open weights                                                                              |
| Nyuchi                                                                                           | [nyuchi.com](https://www.nyuchi.com)               | Enterprise layer                                                                                            |
| Bundu                                                                                            | [bundu.family](https://bundu.family)               | The ecosystem                                                                                               |

---

### The four API gateways

There are four API gateways across the Bundu ecosystem. This repo describes the registry, and
only the first is served from it. The other three are named so the picture is complete. Private
repositories are named, not linked.

| Gateway                           | Repository                                                            | Host                                   | Today                                                       | Decided (owner, 2026-10-20), not built                                                                                                                                            |
| --------------------------------- | --------------------------------------------------------------------- | -------------------------------------- | ----------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Mzizi API**                     | `mzizi-dev/mzizi-api` (formerly `mzizi-api-gateway`), public          | `api.mzizi.dev`                        | Free, public registry API. A Hono (TypeScript) Worker.      | No change decided.                                                                                                                                                                |
| **Nyuchi API (B2B)**              | `nyuchi/nyuchi-api` (formerly `nyuchi/api-gateway`), private          | `api.nyuchi.com`                       | External customers with scoped `nyk_` keys. FastAPI on Fly. | Rebuilt in Rust, with the async-writes data gateway in it.                                                                                                                        |
| **Mukoko API (consumer)**         | `mukoko-dev/mukoko-api`, private                                      | `api.mukoko.com` (no DNS yet)          | Person-facing app surfaces, being built on Workers.         | Switch to a Rust build.                                                                                                                                                           |
| **Nyuchi Servers API (internal)** | `nyuchi/nyuchi-servers-api` (formerly `nyuchi/data-gateway`), private | `api.nyuchiservers.com`, internal only | Not built.                                                  | Admin, pay, pipeline, api-keys, agents, entitlements, licences, organization, workspaces and `/internal/*`, behind a private Cloudflare Tunnel on a Fly origin with no public IP. |

---

## Releases

Every merge to `main` that bumps `package.json`'s version triggers an automatic GitHub
release — see [`.github/workflows/release.yml`](.github/workflows/release.yml). See
[`CHANGELOG.md`](CHANGELOG.md) for release history.

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md) for development guidelines and the PR process, and
[`AGENTS.md`](AGENTS.md) for the full command reference and CI gates. For questions and
ideas, use [GitHub Discussions](https://github.com/mzizi-dev/mzizi-registry/discussions).

## Code of Conduct

See [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md). Built on Ubuntu: _umuntu ngumuntu
ngabantu_ — a person is a person through other persons.

## Security

See [`SECURITY.md`](SECURITY.md) or report privately via
[GitHub Security Advisories](https://github.com/mzizi-dev/mzizi-registry/security/advisories/new).

## Governance & License

Mzizi is an **open-architecture project of the Bundu Foundation**. Mzizi owns and operates
the registry, the design system and the API. It is **not** a Nyuchi product: Nyuchi
operates only the [Mzizi console](https://app.mzizi.dev) and the revenue products. Anyone in
the Bundu ecosystem can consume the registry; contribution and direction-setting flow
through Mzizi.

Licensed under the [Apache License 2.0](LICENSE). © Bundu Foundation, the copyright holder.
See [NOTICE](NOTICE) for attribution.
