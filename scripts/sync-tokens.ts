#!/usr/bin/env -S tsx
/**
 * Project the canonical colour palette into every committed token artifact.
 *
 * THE SOURCE IS `lib/tokens/palette.source.ts`, IN THIS REPO. It is the only
 * place a colour is authored. This script reads it and writes:
 *   - lib/tokens/palette.generated.ts   (typed snapshot consumed by lib/tokens)
 *   - styles/globals.css                   (the marked palette regions only)
 *   - components/registry/n1-tokens/mzizi-tokens-<platform>.<ext>
 *       for swift, kotlin, arkts, react-native, python and rust
 *   - components/registry/n1-tokens/mzizi-tokens-typescript.ts
 *       (the marked palette region only — see below)
 *
 * It used to read Supabase — `component_documents`, collections
 * `styling-minerals`, `styling-heritage-colors` and `styling-experimental` —
 * and that is why this header is worth reading twice. Per
 * `docs/db-contents-rule.md` the database holds NO brand or primitive token
 * data; it exists for version history, node counts, Fundi logging and the issue
 * log. A generator that asked Postgres what colour cobalt is was not merely
 * indirect, it was prohibited, and it made every token artifact in the repo
 * unreproducible without a credential. The direction is now one-way and local:
 * repo source -> artifacts.
 *
 * Two things fall out of that which are worth having. `pnpm tokens:verify` now
 * runs with no network and no secret, so it can gate every CI job rather than
 * only the ones that carry Supabase keys — the difference between a check that
 * is claimed to run and one that does. And `pnpm tokens:sync` is deterministic:
 * the same commit produces the same bytes forever, instead of depending on the
 * state of a table nobody diffs.
 *
 * The platform outputs were once hand-written files stamped "auto-generated …
 * do not edit manually" that nothing generated. They had drifted badly: every
 * one carried FIVE minerals and FIVE heritage tones against a seven-and-seven
 * system (no sodalite, copper, hematite or kalahari), several hexes were stale
 * — Kotlin's baobab was a green where the palette says brown — and they emitted
 * only the dark theme, so a light-theme consumer got dark values.
 *
 * THE EXPERIMENTAL SEVEN (ember, acacia, fern, lagoon, storm, dusk, protea — a
 * heptagon of hues offset 17 degrees, prime saturations, foregrounds solved to
 * P7) go to every target. They did not used to: this script emitted them to
 * `palette.generated.ts` and to the `experimental-light` / `experimental-dark`
 * regions of globals.css, and deliberately withheld them from the six platform
 * files, on the reasoning that "widening a published surface is a separate
 * decision from ending a drift hole". That decision has since been taken — the
 * three distribution surfaces (the MCP, the shadcn registry and the crates
 * registry) are required to carry the same palette — so the withholding is now
 * itself the drift. A Swift consumer and an `/v1/brand` consumer asking for the
 * Mzizi palette must not get different answers about which families exist.
 *
 * `components/registry/n1-tokens/mzizi-tokens-typescript.ts` carries far more
 * than colour — the semantic tier, listing themes, brand overrides, component
 * tokens — so it cannot be emitted whole. Its PALETTE REGION is, between
 * `tokens:generated:ts-palette:start/end` markers, exactly as the palette
 * regions of globals.css are. That file is a published registry item and it was
 * hand-maintained until 2026-09, which is how six families (terracotta, indigo,
 * savanna, baobab, sunset, river) sat on pre-Seven hexes while every generated
 * artifact carried the canonical ones: this `--check` gate could not see the
 * one surface that was wrong, because it only ever looked at the files it
 * writes. The measured pattern across two audits was that every block inside
 * these markers was in perfect sync and every hand-written block had drifted,
 * so the fix is to move the block inside the markers rather than to retype it.
 *
 * All seven emitters are additionally held to the same family set AND to the
 * same hexes by `__tests__/tokens-surface-parity.test.ts`, which reads each one
 * as a consumer would and fails naming whichever surface diverged. That test
 * runs in CI (`pnpm test`); `pnpm tokens:verify` now does too.
 *
 * Every artifact prettier has a parser for is passed through prettier before it
 * is written or compared (see `prettified()`), so `pnpm tokens:sync` leaves the
 * tree formatted rather than needing a format pass afterwards.
 *
 * Modes:
 *   pnpm tokens:sync     regenerate the artifacts from the source module
 *   pnpm tokens:verify   non-mutating CI gate; exits non-zero if an artifact
 *                        has drifted from the source (compared value-wise, so
 *                        formatting differences never trip the gate)
 */

import { readFile, writeFile } from "fs/promises"
import { join } from "path"
import { format, getFileInfo, resolveConfig } from "prettier"
import {
  experimentalColors,
  heritageColors,
  minerals as sourceMinerals,
} from "../lib/tokens/palette.source"
import type {
  ExperimentalToken as Experimental,
  HeritageToken as Heritage,
  MineralToken as Mineral,
} from "../lib/tokens/palette.source"
import { FONTS, RADIUS, ROLES, isColorKind, type Role } from "../lib/tokens/roles.source"
import {
  renderGlobalsCss,
  resolveRoles,
  roleGate,
  roleVar,
  textOnBaseTier,
  type ResolvedRole,
} from "./render-globals-css"

const CHECK = process.argv.includes("--check")

const PALETTE_TS = join(process.cwd(), "lib/tokens/palette.generated.ts")
const GLOBALS_CSS = join(process.cwd(), "styles/globals.css")
const N1 = join(process.cwd(), "components/registry/n1-tokens")
const TOKENS_TS = join(N1, "mzizi-tokens-typescript.ts")

/**
 * Scale constants shared by every platform output.
 *
 * The spacing scale is declared here. The radius ladder and the type stack are
 * READ from the role manifest (`lib/tokens/roles.source.ts`), which reads them
 * from canon (`brandMeta.radii`, `typography`); this file used to carry its own
 * copies of both (CLAUDE.md §7.5: all radii derive from a 7px unit, giving
 * 5/7/12/14/17; the smallest was 4 until 2026-12-22, owner).
 */
const radiusPx = (n: string) => {
  const row = RADIUS.find(([k]) => k === n)
  if (!row) throw new Error(`the radius ladder has no "${n}"`)
  return parseInt(row[1], 10)
}
const SCALE = {
  spacing: { xs: 5, sm: 9, md: 12, base: 17, lg: 24, xl: 35 }, // on the Bundu Order (owner 2026-12-22)
  radius: { xs: radiusPx("xs"), sm: radiusPx("sm"), md: radiusPx("md"), lg: radiusPx("lg"), xl: radiusPx("xl"), full: radiusPx("full") },
  fonts: FONTS,
} as const

function fail(msg: string): never {
  console.error(`✗ ${msg}`)
  process.exit(1)
}

/**
 * Read the palette from the repo and check its shape.
 *
 * Sorting here rather than trusting the module's array order is deliberate:
 * `sortOrder` is the palette's own statement about sequence, and every artifact
 * below renders in array order, so a row appended to the end of the source with
 * `sortOrder: 3` must not land at the end of the Swift file.
 *
 * Seven is the system, not a coincidence — each group is a heptagon. A count
 * that is not seven means a family was added or lost, and the point of this
 * gate is that such a change cannot land silently. If you are genuinely adding
 * an eighth, this is the line to come and change, on purpose, in the same
 * commit.
 */
function readPalette(): {
  minerals: Mineral[]
  heritage: Heritage[]
  experimental: Experimental[]
} {
  const bySort = <T extends { sortOrder: number }>(rows: readonly T[]): T[] =>
    [...rows].sort((a, b) => a.sortOrder - b.sortOrder)

  const minerals = bySort(sourceMinerals)
  const heritage = bySort(heritageColors)
  const experimental = bySort(experimentalColors)

  if (minerals.length !== 7) fail(`expected 7 minerals, got ${minerals.length}`)
  if (heritage.length !== 7) fail(`expected 7 heritage tones, got ${heritage.length}`)
  if (experimental.length !== 7) fail(`expected 7 experimental tones, got ${experimental.length}`)

  const dupes = (names: string[]) => names.filter((n, i) => names.indexOf(n) !== i)
  const all = [...minerals, ...heritage, ...experimental].map((r) => r.name)
  // Every emitter keys on the family name — CSS custom properties, Swift static
  // lets, Rust consts. Two families sharing a name would silently overwrite one
  // another in half the targets and collide in the other half.
  if (dupes(all).length) fail(`duplicate family names in the palette: ${dupes(all).join(", ")}`)

  return { minerals, heritage, experimental }
}

function renderPaletteModule(
  minerals: Mineral[],
  heritage: Heritage[],
  experimental: Experimental[]
): string {
  // The family as text on the page (#316). One map for all 21, as `renderGlobalsCss()` asks for them, so
  // these are the values `--{mineral,heritage,exp}-<name>-text` carries; names are unique (`load()` checks).
  const text = textOnBaseTier([...minerals, ...heritage, ...experimental])
  const pair = (name: string) => {
    const t = text.get(name)
    if (!t) throw new Error(`no text pair for ${name}`)
    return `textDark: ${JSON.stringify(t.dark.hex)},
    textLight: ${JSON.stringify(t.light.hex)},`
  }
  const mineral = (m: Mineral) =>
    `  {
    name: ${JSON.stringify(m.name)},
    role: ${JSON.stringify(m.role)},
    family: ${JSON.stringify(m.family)},
    cssVar: ${JSON.stringify(m.cssVar)},
    darkHex: ${JSON.stringify(m.darkHex)},
    lightHex: ${JSON.stringify(m.lightHex)},
    containerDark: ${JSON.stringify(m.containerDark)},
    containerLight: ${JSON.stringify(m.containerLight)},
    onContainerDark: ${JSON.stringify(m.onContainerDark)},
    onContainerLight: ${JSON.stringify(m.onContainerLight)},
    ${pair(m.name)}
    sortOrder: ${m.sortOrder},
    origin: ${JSON.stringify(m.origin)},
    symbolism: ${JSON.stringify(m.symbolism)},
    usage: ${JSON.stringify(m.usage)},
  },`
  const heri = (h: Heritage) =>
    `  {
    name: ${JSON.stringify(h.name)},
    cssVar: ${JSON.stringify(h.cssVar)},
    darkHex: ${JSON.stringify(h.darkHex)},
    lightHex: ${JSON.stringify(h.lightHex)},
    ${pair(h.name)}
    sortOrder: ${h.sortOrder},
    origin: ${JSON.stringify(h.origin)},
    symbolism: ${JSON.stringify(h.symbolism)},
    usage: ${JSON.stringify(h.usage)},
  },`

  const exp = (e: Experimental) =>
    `  {
    name: ${JSON.stringify(e.name)},
    lightHex: ${JSON.stringify(e.lightHex)},
    darkHex: ${JSON.stringify(e.darkHex)},
    containerLight: ${JSON.stringify(e.containerLight)},
    containerDark: ${JSON.stringify(e.containerDark)},
    onContainerLight: ${JSON.stringify(e.onContainerLight)},
    onContainerDark: ${JSON.stringify(e.onContainerDark)},
    ${pair(e.name)}
    uiLight: ${JSON.stringify(e.uiLight)},
    uiDark: ${JSON.stringify(e.uiDark)},
    heptagonIndex: ${e.heptagonIndex},
    sortOrder: ${e.sortOrder},
  },`

  return `/**
 * SEVEN MINERALS + SEVEN HERITAGE + SEVEN EXPERIMENTAL — canonical colour
 * palette snapshot.
 *
 * AUTO-GENERATED by \`scripts/sync-tokens.ts\` from \`lib/tokens/palette.source.ts\`,
 * which is the single source of truth and is where a colour is edited — DO NOT
 * EDIT THIS FILE BY HAND.
 *
 * (It used to be generated from Supabase. It is not any more: per
 * \`docs/db-contents-rule.md\` the database holds no brand or primitive token
 * data. The palette lives in the repo, and this gate needs no credential.)
 *
 *   pnpm tokens:sync     regenerate this file + the globals.css palette block
 *   pnpm tokens:verify   CI gate — fails if this snapshot drifts from the source
 *
 * Two mineral families: \`deep-earth\` (cobalt, tanzanite, malachite, sodalite)
 * and \`hand\` (gold, terracotta, copper). Heritage tones are atmospheric
 * anchors with no family/role.
 *
 * The experimental seven are a computed heptagon — hues offset 17 degrees,
 * prime saturations, foregrounds solved to P7 — carrying a \`heptagonIndex\`
 * (0–6) that fixes each tone's position on the wheel. They are exported here so
 * TypeScript can reach them, their \`--exp-*\` custom properties in globals.css
 * are generated from the same rows, and every platform target carries them too.
 */

export interface MineralToken {
  name: string
  role: string
  family: "deep-earth" | "hand"
  cssVar: string
  darkHex: string
  lightHex: string
  containerDark: string
  containerLight: string
  onContainerDark: string
  onContainerLight: string
  /** The family as body text on the page in dark: APCA Lc 75 and 7:1 on \`base\` and \`surface\` (#316). */
  textDark: string
  /** The same in light. */
  textLight: string
  sortOrder: number
  origin: string
  symbolism: string
  usage: string
}

export interface HeritageToken {
  name: string
  cssVar: string
  darkHex: string
  lightHex: string
  /** The family as body text on the page in dark: APCA Lc 75 and 7:1 on \`base\` and \`surface\` (#316). */
  textDark: string
  /** The same in light. */
  textLight: string
  sortOrder: number
  origin: string
  symbolism: string
  usage: string
}

export const minerals: MineralToken[] = [
${minerals.map(mineral).join("\n")}
]

export const heritageColors: HeritageToken[] = [
${heritage.map(heri).join("\n")}
]

export interface ExperimentalToken {
  name: string
  lightHex: string
  darkHex: string
  containerLight: string
  containerDark: string
  onContainerLight: string
  onContainerDark: string
  /** The family as body text on the page in dark: APCA Lc 75 and 7:1 on \`base\` and \`surface\` (#316). */
  textDark: string
  /** The same in light. */
  textLight: string
  uiLight: string
  uiDark: string
  /** Position on the seven-point hue wheel, 0-6. */
  heptagonIndex: number
  sortOrder: number
}

export const experimentalColors: ExperimentalToken[] = [
${experimental.map(exp).join("\n")}
]
`
}

function renderThemeBlock(minerals: Mineral[], heritage: Heritage[]): string {
  const m = minerals
    .map(
      (x) =>
        `  --color-${x.name}: var(--mineral-${x.name});\n` +
        `  --color-${x.name}-container: var(--mineral-${x.name}-container);\n` +
        `  --color-${x.name}-on-container: var(--mineral-${x.name}-on-container);`
    )
    .join("\n")
  const h = heritage.map((x) => `  --color-${x.name}: var(--heritage-${x.name});`).join("\n")
  return `${m}\n${h}`
}

function renderVars(minerals: Mineral[], heritage: Heritage[], mode: "light" | "dark"): string {
  const m = minerals
    .map((x) => {
      const base = mode === "light" ? x.lightHex : x.darkHex
      const con = mode === "light" ? x.containerLight : x.containerDark
      const onc = mode === "light" ? x.onContainerLight : x.onContainerDark
      return (
        `  --mineral-${x.name}: ${base.toLowerCase()};\n` +
        `  --mineral-${x.name}-container: ${con.toLowerCase()};\n` +
        `  --mineral-${x.name}-on-container: ${onc.toLowerCase()};`
      )
    })
    .join("\n")
  const h = heritage
    .map(
      (x) => `  --heritage-${x.name}: ${(mode === "light" ? x.lightHex : x.darkHex).toLowerCase()};`
    )
    .join("\n")
  return `${m}\n${h}`
}

/**
 * The experimental seven, as the `--exp-*` custom properties for one theme.
 * (The header explains why these are generated rather than verified.)
 *
 * The two-part shape — seven base values, then the container / on / ui rungs
 * tone by tone — and the mid-block comment reproduce the hand-written block
 * exactly, down to the byte. That is not tidiness: the whole argument for
 * generating these was that the DB and the CSS already agree, so the change
 * that adopts generation must be provably free of colour changes. A reordered
 * or reformatted block would bury a real value change in noise, which is the
 * failure mode this file exists to prevent.
 */
function renderExperimentalVars(experimental: Experimental[], mode: "light" | "dark"): string {
  const lower = (hex: string) => hex.toLowerCase()
  const base = experimental
    .map((x) => `  --exp-${x.name}: ${lower(mode === "light" ? x.lightHex : x.darkHex)};`)
    .join("\n")
  const tiers = experimental
    .map((x) => {
      const con = mode === "light" ? x.containerLight : x.containerDark
      const onc = mode === "light" ? x.onContainerLight : x.onContainerDark
      const ui = mode === "light" ? x.uiLight : x.uiDark
      return (
        `  --exp-${x.name}-container: ${lower(con)};\n` +
        `  --exp-${x.name}-on: ${lower(onc)};\n` +
        `  --exp-${x.name}-ui: ${lower(ui)};`
      )
    })
    .join("\n")
  const heading = `  /* Experimental Seven — container / on-container / UI tiers (${mode}) */`
  return `${base}\n${heading}\n${tiers}`
}

// ─── Platform outputs ────────────────────────────────────────────────────────
//
// Every renderer emits BOTH themes. The hand-written files these replace
// emitted only the dark hex, so a light-theme Compose or SwiftUI consumer was
// handed dark values with nothing to signal it.

/** `terracotta` → `Terracotta`. */
const cap = (s: string) => s.charAt(0).toUpperCase() + s.slice(1)
/** `terracotta` → `TERRACOTTA`. */
const upper = (s: string) => s.toUpperCase()
/** `#E1B07E` → `E1B07E`, for platforms that want a bare ARGB literal. */
const bare = (hex: string) => hex.replace("#", "").toUpperCase()

const banner = (comment: string, platform: string) =>
  [
    `${comment} NYUCHI DESIGN TOKENS — N1`,
    `${comment} ${platform} — generated by scripts/sync-tokens.ts from`,
    `${comment} lib/tokens/palette.source.ts, the canonical palette in this repo.`,
    `${comment}`,
    `${comment} Carries all 21 families: seven minerals, seven heritage tones and`,
    `${comment} the seven experimental — the same set /v1/brand and the MCP serve.`,
    `${comment}`,
    `${comment} DO NOT EDIT BY HAND. Run \`pnpm tokens:sync\`; \`pnpm tokens:verify\``,
    `${comment} fails the build if this file drifts from the source.`,
  ].join("\n")

// ─── Roles (#484) ────────────────────────────────────────────────────────────
//
// Every platform file carries the role layer the stylesheet does, resolved for
// the Mzizi pack: a value per theme for each colour role, and the sizes, radii
// and fonts. Native targets have no custom properties, so a role arrives as the
// value it paints; a third-party pack (slice 2) is the same shape with its values.

/** The resolved roles in manifest order. `main()` resolves them once and passes the map to every emitter. */
function roles(resolved: Map<string, ResolvedRole>): ResolvedRole[] {
  return ROLES.map((r) => {
    const x = resolved.get(r.name)
    if (!x) throw new Error(`role "${r.name}" was not resolved`)
    return x
  })
}
const colorRoles = (rs: ResolvedRole[]) => rs.filter((r) => isColorKind(r.role.kind))
const byKind = (rs: ResolvedRole[], kind: Role["kind"]) => rs.filter((r) => r.role.kind === kind)

/** `status-success-text` → `statusSuccessText`; `chart-1` → `chart1`. */
const camel = (name: string) => name.replace(/-([a-z0-9])/g, (_, c: string) => c.toUpperCase())
/** `status-success-text` → `STATUS_SUCCESS_TEXT`. */
const snakeUpper = (name: string) => name.replace(/-/g, "_").toUpperCase()
/** `status-success-text` → `status_success_text`. */
const snake = (name: string) => name.replace(/-/g, "_")
/** `"56px"` → `56`. */
const px = (v: string) => parseFloat(v)
/** The first family of a font stack: `"Noto Sans", ui-sans-serif` → `Noto Sans`. */
const family = (stack: string) => stack.split(",")[0].trim().replace(/^"|"$/g, "")

/** `rgba(0, 0, 0, 0.4)` → `[0, 0, 0, 0.4]`, or null for a hex. */
function rgba(v: string): [number, number, number, number] | null {
  const m = v.match(/^rgba?\(([^)]+)\)$/)
  if (!m) return null
  const [r, g, b, a = "1"] = m[1].split(",").map((x) => x.trim())
  return [Number(r), Number(g), Number(b), Number(a)]
}
/** A role value as ARGB, for Compose. */
function argb(v: string): string {
  const c = rgba(v)
  if (!c) return `0xFF${bare(v)}`
  const h = (n: number) => Math.round(n).toString(16).padStart(2, "0").toUpperCase()
  return `0x${h(c[3] * 255)}${h(c[0])}${h(c[1])}${h(c[2])}`
}
/** A role value as a SwiftUI `Color`. */
function swiftColor(v: string): string {
  const c = rgba(v)
  if (!c) return `Color(hex: "${v}")`
  if (c[0] === 0 && c[1] === 0 && c[2] === 0) return `Color.black.opacity(${c[3]})`
  return `Color(red: ${c[0] / 255}, green: ${c[1] / 255}, blue: ${c[2] / 255}, opacity: ${c[3]})`
}

/** The ArkTS and React Native role table: both are TypeScript object literals. */
function jsRoles(rs: ResolvedRole[]): string {
  const colors = (mode: "light" | "dark") =>
    colorRoles(rs)
      .map((r) => `        ${camel(r.role.name)}: ${JSON.stringify(r.value[mode])},`)
      .join("\n")
  const nums = (kind: Role["kind"]) =>
    byKind(rs, kind)
      .map((r) => `        ${camel(r.role.name)}: ${px(r.value.light)},`)
      .join("\n")
  return `${rolesNote("//")}
export const MziziRoles = {
    light: {
${colors("light")}
    },
    dark: {
${colors("dark")}
    },
    size: {
${nums("size")}
    },
    radius: {
${nums("radius")}
    },
    font: {
${byKind(rs, "font")
  .map((r) => `        ${camel(r.role.name)}: ${JSON.stringify(family(r.value.light))},`)
  .join("\n")}
    },
} as const`
}

const rolesNote = (comment: string) =>
  [
    `${comment} ─── Roles (#484) ─── what a component names; the Mzizi pack's values.`,
    `${comment} From lib/tokens/roles.source.ts. A brand pack maps the same roles to its own values.`,
  ].join("\n")

function renderSwift(
  minerals: Mineral[],
  heritage: Heritage[],
  experimental: Experimental[],
  resolved: Map<string, ResolvedRole>
): string {
  const pair = (name: string, dark: string, light: string) =>
    `    static let mzizi${cap(name)}Dark  = Color(hex: "${dark}")\n` +
    `    static let mzizi${cap(name)}Light = Color(hex: "${light}")`
  return `${banner("//", "Swift / SwiftUI")}

import SwiftUI

public extension Color {
    // Seven African Minerals
${minerals.map((m) => pair(m.name, m.darkHex, m.lightHex)).join("\n")}

    // Seven Heritage Colors
${heritage.map((h) => pair(h.name, h.darkHex, h.lightHex)).join("\n")}

    // Seven Experimental tones
${experimental.map((e) => pair(e.name, e.darkHex, e.lightHex)).join("\n")}
}

public struct MziziSpacing {
${Object.entries(SCALE.spacing)
  .map(([k, v]) => `    public static let ${k}: CGFloat = ${v}`)
  .join("\n")}
}

public struct MziziRadius {
${Object.entries(SCALE.radius)
  .map(([k, v]) => `    public static let ${k}: CGFloat = ${v}`)
  .join("\n")}
}

public struct MziziFonts {
${Object.entries(SCALE.fonts)
  .map(([k, v]) => `    public static let ${k} = ${JSON.stringify(v)}`)
  .join("\n")}
}

${rolesNote("//")}
public struct MziziRoles {
    public struct Light {
${colorRoles(roles(resolved))
  .map((r) => `        public static let ${camel(r.role.name)} = ${swiftColor(r.value.light)}`)
  .join("\n")}
    }

    public struct Dark {
${colorRoles(roles(resolved))
  .map((r) => `        public static let ${camel(r.role.name)} = ${swiftColor(r.value.dark)}`)
  .join("\n")}
    }

${[...byKind(roles(resolved), "size"), ...byKind(roles(resolved), "radius")]
  .map((r) => `    public static let ${camel(r.role.name)}: CGFloat = ${px(r.value.light)}`)
  .join("\n")}
${byKind(roles(resolved), "font")
  .map((r) => `    public static let ${camel(r.role.name)} = ${JSON.stringify(family(r.value.light))}`)
  .join("\n")}
}
`
}

function renderKotlin(
  minerals: Mineral[],
  heritage: Heritage[],
  experimental: Experimental[],
  resolved: Map<string, ResolvedRole>
): string {
  const pair = (name: string, dark: string, light: string) =>
    `    val ${cap(name)}Dark  = Color(0xFF${bare(dark)})\n` +
    `    val ${cap(name)}Light = Color(0xFF${bare(light)})`
  return `${banner("//", "Kotlin / Jetpack Compose")}

package com.nyuchi.design.tokens

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp

object MziziColors {
    // Seven African Minerals
${minerals.map((m) => pair(m.name, m.darkHex, m.lightHex)).join("\n")}

    // Seven Heritage Colors
${heritage.map((h) => pair(h.name, h.darkHex, h.lightHex)).join("\n")}

    // Seven Experimental tones
${experimental.map((e) => pair(e.name, e.darkHex, e.lightHex)).join("\n")}
}

object MziziSpacing {
${Object.entries(SCALE.spacing)
  .map(([k, v]) => `    val ${k} = ${v}.dp`)
  .join("\n")}
}

object MziziRadius {
${Object.entries(SCALE.radius)
  .map(([k, v]) => `    val ${k} = ${v}.dp`)
  .join("\n")}
}

object MziziFonts {
${Object.entries(SCALE.fonts)
  .map(([k, v]) => `    const val ${k} = ${JSON.stringify(v)}`)
  .join("\n")}
}

${rolesNote("//")}
object MziziRoles {
    object Light {
${colorRoles(roles(resolved))
  .map((r) => `        val ${camel(r.role.name)} = Color(${argb(r.value.light)})`)
  .join("\n")}
    }

    object Dark {
${colorRoles(roles(resolved))
  .map((r) => `        val ${camel(r.role.name)} = Color(${argb(r.value.dark)})`)
  .join("\n")}
    }

${[...byKind(roles(resolved), "size"), ...byKind(roles(resolved), "radius")]
  .map((r) => `    val ${camel(r.role.name)} = ${px(r.value.light)}.dp`)
  .join("\n")}
${byKind(roles(resolved), "font")
  .map((r) => `    const val ${camel(r.role.name)} = ${JSON.stringify(family(r.value.light))}`)
  .join("\n")}
}
`
}

function renderArkTs(
  minerals: Mineral[],
  heritage: Heritage[],
  experimental: Experimental[],
  resolved: Map<string, ResolvedRole>
): string {
  const pair = (name: string, dark: string, light: string) =>
    `    ${name}Dark: ${JSON.stringify(dark)},\n    ${name}Light: ${JSON.stringify(light)},`
  return `${banner("//", "ArkTS / ArkUI (HarmonyOS)")}

export const MziziColors = {
    // Seven African Minerals
${minerals.map((m) => pair(m.name, m.darkHex, m.lightHex)).join("\n")}

    // Seven Heritage Colors
${heritage.map((h) => pair(h.name, h.darkHex, h.lightHex)).join("\n")}

    // Seven Experimental tones
${experimental.map((e) => pair(e.name, e.darkHex, e.lightHex)).join("\n")}
} as const

export const MziziSpacing = {
${Object.entries(SCALE.spacing)
  .map(([k, v]) => `    ${k}: ${v},`)
  .join("\n")}
} as const

export const MziziRadius = {
${Object.entries(SCALE.radius)
  .map(([k, v]) => `    ${k}: ${v},`)
  .join("\n")}
} as const

export const MziziFonts = {
${Object.entries(SCALE.fonts)
  .map(([k, v]) => `    ${k}: ${JSON.stringify(v)},`)
  .join("\n")}
} as const

${jsRoles(roles(resolved))}
`
}

function renderReactNative(
  minerals: Mineral[],
  heritage: Heritage[],
  experimental: Experimental[],
  resolved: Map<string, ResolvedRole>
): string {
  const pair = (name: string, dark: string, light: string) =>
    `    ${name}Dark: ${JSON.stringify(dark)},\n    ${name}Light: ${JSON.stringify(light)},`
  return `${banner("//", "React Native")}

export const MziziColors = {
    // Seven African Minerals
${minerals.map((m) => pair(m.name, m.darkHex, m.lightHex)).join("\n")}

    // Seven Heritage Colors
${heritage.map((h) => pair(h.name, h.darkHex, h.lightHex)).join("\n")}

    // Seven Experimental tones
${experimental.map((e) => pair(e.name, e.darkHex, e.lightHex)).join("\n")}
} as const

export const MziziSpacing = {
${Object.entries(SCALE.spacing)
  .map(([k, v]) => `    ${k}: ${v},`)
  .join("\n")}
} as const

export const MziziRadius = {
${Object.entries(SCALE.radius)
  .map(([k, v]) => `    ${k}: ${v},`)
  .join("\n")}
} as const

export const MziziFonts = {
${Object.entries(SCALE.fonts)
  .map(([k, v]) => `    ${k}: ${JSON.stringify(v)},`)
  .join("\n")}
} as const

${jsRoles(roles(resolved))}
`
}

function renderPython(
  minerals: Mineral[],
  heritage: Heritage[],
  experimental: Experimental[],
  resolved: Map<string, ResolvedRole>
): string {
  const pair = (name: string, dark: string, light: string) =>
    `    ${upper(name)}_DARK: str = ${JSON.stringify(dark)}\n` +
    `    ${upper(name)}_LIGHT: str = ${JSON.stringify(light)}`
  return `${banner("#", "Python")}

from dataclasses import dataclass


@dataclass(frozen=True)
class MziziMinerals:
    """Seven African Minerals — the brand accents, dark and light themes."""
${minerals.map((m) => pair(m.name, m.darkHex, m.lightHex)).join("\n")}


@dataclass(frozen=True)
class MziziHeritage:
    """Seven Heritage tones — atmospheric anchors, dark and light themes."""
${heritage.map((h) => pair(h.name, h.darkHex, h.lightHex)).join("\n")}


@dataclass(frozen=True)
class MziziExperimental:
    """Seven Experimental tones — the heptagon, dark and light themes."""
${experimental.map((e) => pair(e.name, e.darkHex, e.lightHex)).join("\n")}


@dataclass(frozen=True)
class MziziSpacing:
    """Spacing scale, in pixels."""
${Object.entries(SCALE.spacing)
  .map(([k, v]) => `    ${upper(k)}: int = ${v}`)
  .join("\n")}


@dataclass(frozen=True)
class MziziRadius:
    """Radius scale, in pixels. Derived from the 7px unit."""
${Object.entries(SCALE.radius)
  .map(([k, v]) => `    ${upper(k)}: int = ${v}`)
  .join("\n")}


${rolesNote("#")}
@dataclass(frozen=True)
class MziziRolesLight:
    """Colour roles, light theme."""
${colorRoles(roles(resolved))
  .map((r) => `    ${snakeUpper(r.role.name)}: str = ${JSON.stringify(r.value.light)}`)
  .join("\n")}


@dataclass(frozen=True)
class MziziRolesDark:
    """Colour roles, dark theme."""
${colorRoles(roles(resolved))
  .map((r) => `    ${snakeUpper(r.role.name)}: str = ${JSON.stringify(r.value.dark)}`)
  .join("\n")}


@dataclass(frozen=True)
class MziziRoleMetrics:
    """Size and radius roles in pixels, and the font roles' families."""
${[...byKind(roles(resolved), "size"), ...byKind(roles(resolved), "radius")]
  .map((r) => `    ${snakeUpper(r.role.name)}: int = ${px(r.value.light)}`)
  .join("\n")}
${byKind(roles(resolved), "font")
  .map((r) => `    ${snakeUpper(r.role.name)}: str = ${JSON.stringify(family(r.value.light))}`)
  .join("\n")}


minerals = MziziMinerals()
heritage = MziziHeritage()
experimental = MziziExperimental()
spacing = MziziSpacing()
radius = MziziRadius()
roles_light = MziziRolesLight()
roles_dark = MziziRolesDark()
role_metrics = MziziRoleMetrics()

# Ordered chart series for matplotlib / plotly / altair — dark theme.
# Minerals then heritage, deliberately: this is a series ordering for plots, not
# a list of the families that exist. The experimental seven are exported above
# as \`experimental\` and are left out of the default series on purpose — they
# are a heptagon of neighbouring hues, which is a poor categorical scale.
CHART_COLORS = [
${minerals.map((m) => `    minerals.${upper(m.name)}_DARK,`).join("\n")}
${heritage.map((h) => `    heritage.${upper(h.name)}_DARK,`).join("\n")}
]
`
}


// APCA and WCAG contrast for Rust consumers (mzizi-registry#746): the same functions the token
// build uses (`apca` in scripts/render-globals-css.ts), so a site can check its own colours.
const RUST_CONTRAST = `// ─── Contrast ────────────────────────────────────────────────────────────────
// APCA-W3 0.1.9 and WCAG 2 contrast, and the bars the Bundu floor holds text to.

/// The minimum |APCA Lc| for body text (\`BUNDU_FLOOR.apca.body\`).
pub const APCA_BODY: f64 = 75.0;
/// The minimum |APCA Lc| for non-body text (\`BUNDU_FLOOR.apca.nonBody\`).
pub const APCA_NON_BODY: f64 = 60.0;
/// The minimum |APCA Lc| for non-text UI (\`BUNDU_FLOOR.apca.ui\`).
pub const APCA_UI: f64 = 30.0;

/// The screen luminance of a \`#rrggbb\` colour, or \`None\` when it is not one.
fn screen_y(hex: &str) -> Option<f64> {
    let h = hex.strip_prefix('#')?;
    if h.len() != 6 || !h.is_ascii() {
        return None;
    }
    let c = |i: usize| -> Option<f64> {
        Some((f64::from(u8::from_str_radix(&h[i..i + 2], 16).ok()?) / 255.0).powf(2.4))
    };
    Some(0.2126729 * c(0)? + 0.7151522 * c(2)? + 0.072175 * c(4)?)
}

/// APCA-W3 0.1.9 (SAPC) lightness contrast Lc of \`text\` on \`bg\`, both \`#rrggbb\`: positive for dark
/// text on a light ground, negative for the reverse. \`None\` when either is not a \`#rrggbb\` colour.
/// Black on white is 106.04 and white on black -107.88.
pub fn apca(text: &str, bg: &str) -> Option<f64> {
    let clamp = |y: f64| {
        if y >= 0.022 {
            y
        } else {
            y + (0.022 - y).powf(1.414)
        }
    };
    let t = clamp(screen_y(text)?);
    let b = clamp(screen_y(bg)?);
    if (b - t).abs() < 0.0005 {
        return Some(0.0);
    }
    let lc = if b > t {
        let s = (b.powf(0.56) - t.powf(0.57)) * 1.14;
        if s < 0.1 { 0.0 } else { s - 0.027 }
    } else {
        let s = (b.powf(0.65) - t.powf(0.62)) * 1.14;
        if s > -0.1 { 0.0 } else { s + 0.027 }
    };
    Some(lc * 100.0)
}

/// The WCAG 2 contrast ratio of two \`#rrggbb\` colours, or \`None\` when either is not one.
pub fn wcag_contrast(a: &str, b: &str) -> Option<f64> {
    let lum = |hex: &str| -> Option<f64> {
        let h = hex.strip_prefix('#')?;
        if h.len() != 6 || !h.is_ascii() {
            return None;
        }
        let c = |i: usize| -> Option<f64> {
            let s = f64::from(u8::from_str_radix(&h[i..i + 2], 16).ok()?) / 255.0;
            Some(if s <= 0.03928 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            })
        };
        Some(0.2126 * c(0)? + 0.7152 * c(2)? + 0.0722 * c(4)?)
    };
    let (x, y) = (lum(a)?, lum(b)?);
    Some((x.max(y) + 0.05) / (x.min(y) + 0.05))
}
`

function renderRust(
  minerals: Mineral[],
  heritage: Heritage[],
  experimental: Experimental[],
  resolved: Map<string, ResolvedRole>
): string {
  // Every public item carries a doc comment. `mzizi-rs` sets `missing_docs = "warn"` at the
  // workspace level and CI runs clippy with `-D warnings`, so an undocumented `pub const`
  // here fails the Rust build — in a file nobody may hand-edit. Emitting the docs is
  // therefore the only place the fix can live (CLAUDE.md §8.4.1: fix the generator, never
  // the artifact).
  const consts = (rows: { name: string; darkHex: string; lightHex: string }[]) =>
    rows
      .map(
        (r) =>
          `/// ${cap(r.name)} — dark theme.\n` +
          `pub const ${upper(r.name)}_DARK: &str = ${JSON.stringify(r.darkHex)};\n` +
          `/// ${cap(r.name)} — light theme.\n` +
          `pub const ${upper(r.name)}_LIGHT: &str = ${JSON.stringify(r.lightHex)};`
      )
      .join("\n")
  const field = (r: { name: string }) =>
    `    /// ${cap(r.name)}, resolved for this theme.\n    pub ${r.name}: &'static str,`
  const darkInit = (r: { name: string }) => `            ${r.name}: ${upper(r.name)}_DARK,`
  const lightInit = (r: { name: string }) => `            ${r.name}: ${upper(r.name)}_LIGHT,`
  const all = [...minerals, ...heritage, ...experimental]

  return `${banner("//", "Rust")}
//
// This is what the Rust half of the registry consumes, and what
// \`mzizi-rs/crates/mzizi-tokens\` includes by path so the crates registry
// publishes the same palette the MCP and the shadcn registry do.

#![allow(dead_code)]

// ─── Seven African Minerals ─────────────────────────────────────────────────
${consts(minerals)}

// ─── Seven Heritage tones ───────────────────────────────────────────────────
${consts(heritage)}

// ─── Seven Experimental tones ───────────────────────────────────────────────
${consts(experimental)}

/// Every palette colour for one theme. Construct with [\`Palette::dark\`] or
/// [\`Palette::light\`] rather than by hand, so a new colour cannot be missed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
${all.map(field).join("\n")}
}

impl Palette {
    /// The palette resolved for the dark theme.
    pub const fn dark() -> Self {
        Self {
${all.map(darkInit).join("\n")}
        }
    }

    /// The palette resolved for the light theme.
    pub const fn light() -> Self {
        Self {
${all.map(lightInit).join("\n")}
        }
    }
}

/// Spacing scale, in pixels.
pub struct Spacing;

impl Spacing {
${Object.entries(SCALE.spacing)
  .map(([k, v]) => `    /// ${v}px.\n    pub const ${upper(k)}: u32 = ${v};`)
  .join("\n")}
}

/// Radius scale, in pixels. Every value derives from the 7px unit.
pub struct Radius;

impl Radius {
${Object.entries(SCALE.radius)
  .map(([k, v]) => `    /// ${v}px.\n    pub const ${upper(k)}: u32 = ${v};`)
  .join("\n")}
}

/// The canonical type stack.
pub struct Fonts;

impl Fonts {
${Object.entries(SCALE.fonts)
  .map(([k, v]) => `    /// ${v}.\n    pub const ${upper(k)}: &'static str = ${JSON.stringify(v)};`)
  .join("\n")}
}

${renderRustFamilies(minerals, heritage, experimental)}
${rustRoles(roles(resolved))}
${RUST_CONTRAST}`
}

/**
 * One record per family, with every field `mzizi_get_tokens` serves for it.
 *
 * The rows are the same ones every other emitter reads. The text tones come from
 * `textOnBaseTier()`, the function that emits `--mineral-<name>-text` in the
 * globals CSS, so the text colour a Rust consumer reads is the one the CSS ships.
 * A field the source does not define for a family is `None`, not an empty string:
 * a heritage tone has no container and says so. The `*_DARK` / `*_LIGHT` consts
 * above stay; the hex fields here refer to them rather than repeating the value.
 */
function renderRustFamilies(
  minerals: Mineral[],
  heritage: Heritage[],
  experimental: Experimental[]
): string {
  const all = [...minerals, ...heritage, ...experimental]
  const text = textOnBaseTier(
    all.map((r) => ({ name: r.name, lightHex: r.lightHex, darkHex: r.darkHex }))
  )
  const str = (v: string) => JSON.stringify(v)
  const opt = (v: string | undefined) => (v === undefined ? "None" : `Some(${str(v)})`)
  const tone = (name: string) => {
    const t = text.get(name)
    if (!t) throw new Error(`textOnBaseTier has no entry for "${name}"`)
    return t
  }
  const fields = (rows: [string, string][]) =>
    rows.map(([k, v]) => `        ${k}: ${v},`).join("\n")
  const hexes = (name: string) => [
    ["hex_dark", `${upper(name)}_DARK`],
    ["hex_light", `${upper(name)}_LIGHT`],
  ]

  const mineralRows = minerals.map((m) => {
    const t = tone(m.name)
    return [
      ["name", str(m.name)],
      ["role", opt(m.role)],
      ["family", opt(m.family)],
      ["css_var", str(m.cssVar)],
      ...hexes(m.name),
      ["container_dark", opt(m.containerDark)],
      ["container_light", opt(m.containerLight)],
      ["on_container_dark", opt(m.onContainerDark)],
      ["on_container_light", opt(m.onContainerLight)],
      ["text_dark", str(t.dark.hex)],
      ["text_light", str(t.light.hex)],
      ["origin", opt(m.origin)],
      ["symbolism", opt(m.symbolism)],
      ["usage", opt(m.usage)],
      ["ui_dark", "None"],
      ["ui_light", "None"],
    ] as [string, string][]
  })
  const heritageRows = heritage.map((h) => {
    const t = tone(h.name)
    return [
      ["name", str(h.name)],
      ["role", "None"],
      ["family", "None"],
      ["css_var", str(h.cssVar)],
      ...hexes(h.name),
      ["container_dark", "None"],
      ["container_light", "None"],
      ["on_container_dark", "None"],
      ["on_container_light", "None"],
      ["text_dark", str(t.dark.hex)],
      ["text_light", str(t.light.hex)],
      ["origin", opt(h.origin)],
      ["symbolism", opt(h.symbolism)],
      ["usage", opt(h.usage)],
      ["ui_dark", "None"],
      ["ui_light", "None"],
    ] as [string, string][]
  })
  const experimentalRows = experimental.map((e) => {
    const t = tone(e.name)
    return [
      ["name", str(e.name)],
      ["role", "None"],
      ["family", "None"],
      // The registry builds this name for the experimental seven (see /v1/brand).
      ["css_var", str(`--color-${e.name}`)],
      ...hexes(e.name),
      ["container_dark", opt(e.containerDark)],
      ["container_light", opt(e.containerLight)],
      ["on_container_dark", opt(e.onContainerDark)],
      ["on_container_light", opt(e.onContainerLight)],
      ["text_dark", str(t.dark.hex)],
      ["text_light", str(t.light.hex)],
      ["origin", "None"],
      ["symbolism", "None"],
      ["usage", "None"],
      ["ui_dark", opt(e.uiDark)],
      ["ui_light", opt(e.uiLight)],
    ] as [string, string][]
  })

  const record = (rows: [string, string][]): string => `    Family {\n${fields(rows)}\n    },`
  const familyRows: [string, string][][] = [...mineralRows, ...heritageRows, ...experimentalRows]
  const entries: string = familyRows.map((rows) => record(rows)).join("\n")

  return `/// One Mzizi family, with every field \`mzizi_get_tokens\` serves for it.
///
/// A field the source does not define for a family is \`None\`: a heritage tone has
/// no role, family or container, and only the experimental seven carry \`ui_*\`.
/// Use \`text_*\` for text on the page and \`on_container_*\` for text on a container;
/// \`hex_*\` is the fill.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Family {
    /// The family name, lower case: \`cobalt\`, \`ember\`.
    pub name: &'static str,
    /// What the family is for (minerals only).
    pub role: Option<&'static str>,
    /// \`deep-earth\` or \`hand\` (minerals only).
    pub family: Option<&'static str>,
    /// The CSS custom property that carries the family.
    pub css_var: &'static str,
    /// The fill, dark theme.
    pub hex_dark: &'static str,
    /// The fill, light theme.
    pub hex_light: &'static str,
    /// The container surface, dark theme.
    pub container_dark: Option<&'static str>,
    /// The container surface, light theme.
    pub container_light: Option<&'static str>,
    /// Text on a container, dark theme.
    pub on_container_dark: Option<&'static str>,
    /// Text on a container, light theme.
    pub on_container_light: Option<&'static str>,
    /// Text on the page surface, dark theme.
    pub text_dark: &'static str,
    /// Text on the page surface, light theme.
    pub text_light: &'static str,
    /// Where the colour comes from.
    pub origin: Option<&'static str>,
    /// What the colour stands for.
    pub symbolism: Option<&'static str>,
    /// Where the colour is used.
    pub usage: Option<&'static str>,
    /// The UI tone, dark theme (experimental seven only).
    pub ui_dark: Option<&'static str>,
    /// The UI tone, light theme (experimental seven only).
    pub ui_light: Option<&'static str>,
}

/// Every family, minerals then heritage then experimental, in palette order.
pub const FAMILIES: [Family; 21] = [
${entries}
];
`
}

/**
 * \`Roles { light, dark }\` and \`Roles::mzizi()\` (#484): every colour role for one
 * theme, plus the size, radius and font roles as associated consts. A native
 * target reads a role here; a Rust web build needs nothing beyond the CSS,
 * which already switches by brand.
 */
function rustRoles(rs: ResolvedRole[]): string {
  const doc = (s: string) => s.replace(/\s+/g, " ").trim()
  const fields = colorRoles(rs)
    .map((r) => `    /// ${doc(r.role.description)}\n    pub ${snake(r.role.name)}: &'static str,`)
    .join("\n")
  const init = (mode: "light" | "dark") =>
    colorRoles(rs)
      .map((r) => `                ${snake(r.role.name)}: ${JSON.stringify(r.value[mode])},`)
      .join("\n")
  const metrics = [...byKind(rs, "size"), ...byKind(rs, "radius")]
    .map((r) => `    /// ${px(r.value.light)}px. ${doc(r.role.description)}\n    pub const ${snakeUpper(r.role.name)}: u32 = ${px(r.value.light)};`)
    .join("\n")
  const fonts = byKind(rs, "font")
    .map((r) => `    /// ${doc(r.role.description)}\n    pub const ${snakeUpper(r.role.name)}: &'static str = ${JSON.stringify(family(r.value.light))};`)
    .join("\n")
  // The touch floor, checked at compile time for every size role the manifest
  // marks `floor`: these are module items, not tests, so any build of the crate
  // (and any copy of this file) fails if a generated size undercuts the floor.
  const touchMin = rs.find((r) => r.role.name === "spacing-touch-min" && r.role.fixed)
  if (!touchMin) throw new Error(`the manifest has no fixed "spacing-touch-min", the touch floor`)
  const floors = [
    "// The touch floor (#484), checked at compile time: no floored size may undercut it.",
    ...byKind(rs, "size")
      .filter((r) => r.role.floor)
      .map((r) => `const _: () = assert!(Roles::${snakeUpper(r.role.name)} >= Roles::${snakeUpper(touchMin.role.name)});`),
  ].join("\n")
  return `// ─── Roles (#484) ─────────────────────────────────────────────────────────────
// What a component names, resolved for the Mzizi pack, from lib/tokens/roles.source.ts.

/// Every colour role for one theme: a hex, or \`rgba()\` for the scrim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoleColors {
${fields}
}

/// The colour roles in both themes. Construct with [\`Roles::mzizi\`], the default pack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Roles {
    /// The light theme.
    pub light: RoleColors,
    /// The dark theme.
    pub dark: RoleColors,
}

impl Roles {
    /// The Mzizi pack: the default mapping of every role.
    pub const fn mzizi() -> Self {
        Self {
            light: RoleColors {
${init("light")}
            },
            dark: RoleColors {
${init("dark")}
            },
        }
    }

${metrics}
${fonts}
}

${floors}`
}

/**
 * The palette region of `mzizi-tokens-typescript.ts` — the `primitives.color`
 * entries for all 21 families, both themes, plus the mineral container and
 * on-container tiers.
 *
 * This is a REGION rather than a whole file because that emitter is not only a
 * colour table: it carries the semantic tier, the listing themes, the brand
 * overrides and the component tokens, none of which are in the palette. The
 * seventh target therefore works the way `styles/globals.css` does — markers round
 * the generated block, everything else hand-written — instead of the way the
 * six platform files do.
 *
 * The descriptions are emitted from the palette's own `usage` metadata rather
 * than restated here, for the same reason the hexes are: a hand-kept second
 * copy of a field the source already owns is a copy that drifts. Family tags
 * (`mineral` / `heritage` / `experimental`) are load-bearing — `paletteFamilies()`
 * in that file derives the family list by looking for them, so every emitted
 * base entry carries one and no light/container/on-container entry does.
 */
function renderTsPalette(
  minerals: Mineral[],
  heritage: Heritage[],
  experimental: Experimental[]
): string {
  const entry = (key: string, value: string, description: string, family?: string) => {
    const fields = [
      `value: ${JSON.stringify(value)}`,
      `description: ${JSON.stringify(description)}`,
    ]
    if (family) fields.push(`family: ${JSON.stringify(family)}`)
    return `  ${key}: { ${fields.join(", ")} },`
  }
  const onLight = (name: string) => `${cap(name)} on light backgrounds`
  // Padded to a fixed width so the section rules line up however long the
  // title is, the way the hand-written block's did.
  const rule = (title: string) => {
    const head = `  // ─── ${title} `
    return head + "─".repeat(Math.max(3, 82 - head.length))
  }

  const lines: string[] = []

  lines.push(rule("SEVEN AFRICAN MINERALS (geological, from underground)"))
  lines.push(`  // Dark-theme value first, then the light-theme counterpart as`)
  lines.push(`  // \`<name>Light\` — the convention generateCSSVariables() relies on.`)
  for (const m of minerals) {
    lines.push(entry(m.name, m.darkHex, m.usage, "mineral"))
    lines.push(entry(`${m.name}Light`, m.lightHex, onLight(m.name)))
  }

  lines.push("")
  lines.push(rule("MINERAL CONTAINER COLORS"))
  lines.push(`  // Subtle background surfaces when a mineral is an area fill —`)
  lines.push(`  // cards, banners, alerts, category-tinted sections.`)
  for (const m of minerals) {
    lines.push(
      entry(`${m.name}Container`, m.containerLight, `${cap(m.name)}-tinted surface (light)`)
    )
    lines.push(
      entry(`${m.name}ContainerDark`, m.containerDark, `${cap(m.name)}-tinted surface (dark)`)
    )
  }

  lines.push("")
  lines.push(rule("ON-CONTAINER COLORS (text/icons on container surfaces)"))
  for (const m of minerals) {
    lines.push(
      entry(`${m.name}OnContainer`, m.onContainerLight, `Text on ${m.name} container (light)`)
    )
    lines.push(
      entry(`${m.name}OnContainerDark`, m.onContainerDark, `Text on ${m.name} container (dark)`)
    )
  }

  lines.push("")
  lines.push(rule("SEVEN HERITAGE COLORS (atmospheric, from above ground)"))
  for (const h of heritage) {
    lines.push(entry(h.name, h.darkHex, h.usage, "heritage"))
    lines.push(entry(`${h.name}Light`, h.lightHex, onLight(h.name)))
  }

  lines.push("")
  lines.push(rule("SEVEN EXPERIMENTAL TONES (the heptagon)"))
  lines.push(`  // Hues offset 17 degrees apart, prime saturations, foregrounds`)
  lines.push(`  // solved to P7. \`--exp-*\` in globals.css, \`experimental\` in`)
  lines.push(`  // /v1/brand and the MCP.`)
  for (const e of experimental) {
    lines.push(
      entry(
        e.name,
        e.darkHex,
        `${cap(e.name)} — heptagon position ${e.heptagonIndex}`,
        "experimental"
      )
    )
    lines.push(entry(`${e.name}Light`, e.lightHex, onLight(e.name)))
  }

  return lines.join("\n")
}

/**
 * The roles region of \`mzizi-tokens-typescript.ts\` (#484): every role in the
 * manifest with its custom property, its kind and the Mzizi pack's value in both
 * themes. Generated between \`tokens:generated:ts-roles\` markers, as the palette
 * region is, so the TypeScript surface cannot disagree with the stylesheet.
 */
function renderTsRoles(resolved: Map<string, ResolvedRole>): string {
  return roles(resolved)
    .map((r) => {
      const fields = [
        `kind: ${JSON.stringify(r.role.kind)}`,
        `cssVar: ${JSON.stringify(roleVar(r.role))}`,
        `light: ${JSON.stringify(r.value.light)}`,
        `dark: ${JSON.stringify(r.value.dark)}`,
      ]
      return `  ${JSON.stringify(r.role.name)}: { ${fields.join(", ")} },`
    })
    .join("\n")
}

interface PlatformTarget {
  file: string
  render: (minerals: Mineral[], heritage: Heritage[], experimental: Experimental[], resolved: Map<string, ResolvedRole>) => string
}

const PLATFORM_TARGETS: PlatformTarget[] = [
  { file: "mzizi-tokens-swift.swift", render: renderSwift },
  { file: "mzizi-tokens-kotlin.kt", render: renderKotlin },
  { file: "mzizi-tokens-arkts.ets", render: renderArkTs },
  { file: "mzizi-tokens-react-native.ts", render: renderReactNative },
  { file: "mzizi-tokens-python.py", render: renderPython },
  { file: "mzizi-tokens-rust.rs", render: renderRust },
  // The combined, self-contained `globals.css` a repo copies in whole — it
  // carries `@import "tailwindcss"`, its own `@theme`, `:root`, `.dark`, the
  // per-brand blocks and every non-colour ladder, because a copy cannot follow
  // an `@import` to a sibling that was not copied with it. Same source and the
  // same gate as every target above, so it cannot drift from the palette.
  //
  // `renderGlobalsJson` is deliberately NOT a target: the registry resolves a
  // component by basename, and one item may declare exactly one source file, so
  // a JSON twin sharing this stem is unregisterable. It stays available in
  // ./render-globals-css for a future item under its own stem.
  { file: "mzizi-tokens-globals.css", render: renderGlobalsCss },
]

/**
 * Replace the body between a pair of `tokens:generated:<region>` markers.
 *
 * Block-comment markers, so the same mechanism works in CSS and in TypeScript —
 * which is the point: `styles/globals.css` and the palette region of
 * `mzizi-tokens-typescript.ts` are the same kind of file, a hand-written
 * document with a generated block inside it, and they should not have two
 * mechanisms. `label` and `indent` are all that differ.
 */
function spliceRegion(
  text: string,
  region: string,
  body: string,
  label = "styles/globals.css",
  indent = "  "
): string {
  const start = `/* tokens:generated:${region}:start */`
  const end = `/* tokens:generated:${region}:end */`
  const s = text.indexOf(start)
  const e = text.indexOf(end)
  if (s === -1 || e === -1) fail(`${label} is missing the ${region} generated markers`)
  return text.slice(0, s + start.length) + "\n" + body + "\n" + indent + text.slice(e)
}

/**
 * Run an emitted artifact through prettier before it is written or compared.
 *
 * The renderers above hand-indent their templates, which is a guess at what
 * prettier does — and it was wrong: they emitted four-space object bodies while
 * prettier's config says two, so every `tokens:sync` left
 * `mzizi-tokens-react-native.ts` 88 lines dirty and `pnpm format:check`
 * failing. `tokens:verify` could not see it, by design: it compares with
 * `norm()` so that a reformat never trips the value-drift gate. That gate is
 * right and stays; the defect was upstream, in a generator imitating a
 * formatter instead of asking it.
 *
 * So this asks. `.prettierrc` is the single source of truth for formatting, and
 * resolving it per file (rather than baking options in here) means the
 * generator keeps agreeing with `format:check` when that config changes.
 *
 * Content is returned untouched when prettier has nothing to say about the
 * file: the Swift, Kotlin, ArkTS, Python and Rust targets have no prettier
 * parser, and a path listed in `.prettierignore` is one whose generator owns
 * its formatting on purpose (`registry.json`, `components/ui/` — see the
 * comments there). In both cases the renderer's own indentation is the
 * committed shape, and reformatting it would be the drift, not the fix.
 */
async function prettified(filePath: string, source: string): Promise<string> {
  const { ignored, inferredParser } = await getFileInfo(filePath, {
    ignorePath: join(process.cwd(), ".prettierignore"),
    resolveConfig: true,
  })
  if (ignored || !inferredParser) return source
  const options = await resolveConfig(filePath)
  return format(source, { ...options, filepath: filePath })
}

/** Strip whitespace so value drift is caught but formatting differences are not. */
const norm = (s: string) => s.replace(/\s+/g, "")

/**
 * The contrast gate (#484 §2b) on the default mapping. It runs in both modes, so
 * \`pnpm tokens:verify\` in CI fails on a violation exactly as \`pnpm tokens:sync\`
 * does. A \`pending\` shortfall is an owner decision named in the manifest, and a
 * \`decorative\` ui role is exempt from the Lc 30 bar; both are printed, never silent.
 */
function gate(resolved: Map<string, ResolvedRole>) {
  const { results, violations, pending, decorative, wcagExceptions } = roleGate(resolved)
  if (violations.length) {
    fail(`role contrast gate (lib/tokens/roles.source.ts): ${violations.length} violation(s)\n  ${violations.join("\n  ")}`)
  }
  const pendingRoles = [...new Set(pending.map((p) => p.role))]
  console.log(
    `✓ role gate: ${results.length - pending.length} of ${results.length} measurements pass, 0 violations, ` +
      `${pending.length} pending`
  )
  for (const role of pendingRoles) {
    const rows = pending.filter((p) => p.role === role)
    console.log(`  pending, ${rows.length} measurements: ${role}: ${rows[0]!.pending}`)
  }
  if (decorative.length) {
    console.log(
      `  decorative, exempt from the Lc 30 ui bar (never the only cue): ${decorative.map((d) => d.role).join(", ")}`
    )
  }
  for (const e of wcagExceptions) {
    console.log(`  WCAG exception, ${e.role}: ${e.min}:1 instead of ${e.floor}:1 (APCA still applies): ${e.reason}`)
  }
}

async function main() {
  const { minerals, heritage, experimental } = readPalette()
  // The role layer is resolved ONCE and handed to the gate and every emitter.
  const resolved = resolveRoles(minerals, heritage, experimental)
  gate(resolved)

  const paletteModule = await prettified(
    PALETTE_TS,
    renderPaletteModule(minerals, heritage, experimental)
  )
  let css = await readFile(GLOBALS_CSS, "utf8")
  css = spliceRegion(css, "theme", renderThemeBlock(minerals, heritage))
  css = spliceRegion(css, "light", renderVars(minerals, heritage, "light"))
  css = spliceRegion(css, "dark", renderVars(minerals, heritage, "dark"))
  css = spliceRegion(css, "experimental-light", renderExperimentalVars(experimental, "light"))
  css = spliceRegion(css, "experimental-dark", renderExperimentalVars(experimental, "dark"))
  css = await prettified(GLOBALS_CSS, css)

  // The seventh emitter. Region-spliced rather than rendered whole, because the
  // file around the palette is hand-written and much larger than the palette.
  const TOKENS_TS_LABEL = "components/registry/n1-tokens/mzizi-tokens-typescript.ts"
  let tokensTs = await readFile(TOKENS_TS, "utf8")
  tokensTs = spliceRegion(
    tokensTs,
    "ts-palette",
    renderTsPalette(minerals, heritage, experimental),
    TOKENS_TS_LABEL,
    ""
  )
  tokensTs = spliceRegion(
    tokensTs,
    "ts-roles",
    renderTsRoles(resolved),
    TOKENS_TS_LABEL,
    ""
  )
  tokensTs = await prettified(TOKENS_TS, tokensTs)

  // Formatting happens here, on the way to BOTH branches, so `--check` measures
  // the bytes `tokens:sync` would actually write.
  const platforms = await Promise.all(
    PLATFORM_TARGETS.map(async (t) => {
      const path = join(N1, t.file)
      return {
        path,
        label: `components/registry/n1-tokens/${t.file}`,
        body: await prettified(path, t.render(minerals, heritage, experimental, resolved)),
      }
    })
  )

  if (CHECK) {
    const onDiskPalette = await readFile(PALETTE_TS, "utf8")
    const onDiskCss = await readFile(GLOBALS_CSS, "utf8")
    const drift: string[] = []
    const onDiskTokensTs = await readFile(TOKENS_TS, "utf8")
    if (norm(onDiskPalette) !== norm(paletteModule)) drift.push("lib/tokens/palette.generated.ts")
    if (norm(onDiskCss) !== norm(css)) drift.push("styles/globals.css")
    // The seventh emitter is now inside this loop's reach. It used to be
    // outside it — hand-maintained, so invisible to a gate that only checks the
    // files it writes — and that is precisely how it came to carry ten families
    // of twenty-one, and then six pre-Seven hexes after the family gap was
    // closed. A gate that cannot see a surface reports green for it.
    if (norm(onDiskTokensTs) !== norm(tokensTs)) drift.push(TOKENS_TS_LABEL)
    for (const p of platforms) {
      // A missing platform file is drift, not a crash — that is exactly the
      // state `mzizi-tokens-rust.rs` was in for the life of the repo.
      const onDisk = await readFile(p.path, "utf8").catch(() => null)
      if (onDisk === null || norm(onDisk) !== norm(p.body)) drift.push(p.label)
    }
    if (drift.length) {
      fail(
        `token artifacts drifted from lib/tokens/palette.source.ts: ${drift.join(", ")}. ` +
          `Run \`pnpm tokens:sync\`.`
      )
    }
    console.log(
      `✓ tokens in sync with lib/tokens/palette.source.ts ` +
        `(7 minerals, 7 heritage, 7 experimental; ` +
        `${platforms.length + 1} platform targets)`
    )
    return
  }

  await writeFile(PALETTE_TS, paletteModule)
  await writeFile(GLOBALS_CSS, css)
  await writeFile(TOKENS_TS, tokensTs)
  for (const p of platforms) await writeFile(p.path, p.body)
  console.log(
    `✓ synced ${minerals.length} minerals + ${heritage.length} heritage + ` +
      `${experimental.length} experimental → palette.generated.ts, globals.css, ` +
      `${platforms.length + 1} platform targets`
  )
}

main().catch((e) => fail(e instanceof Error ? e.message : String(e)))
