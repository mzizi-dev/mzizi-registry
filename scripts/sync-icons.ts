#!/usr/bin/env tsx
/**
 * Draw Mzizi's icons once, in `components/registry/n1-tokens/site-icons.ts`, and write them
 * into the builds that need their own copy:
 *
 *   - `components/registry/n1-tokens/mzizi-icons.tsx`: the React components `@/lib/icons` exports,
 *     between the BEGIN and END markers. Each glyph's path is inlined in its own component so a
 *     bundler keeps only the icons an app imports; reading ICON_PATHS there would ship all of them.
 *   - `components/registry/n1-tokens/site-icons.rs`: the same paths for the Rust build.
 *   - `components/registry/n1-tokens/site-icons.mz`: and for the parts written in Mzizi, whose crate
 *     `pnpm mz:build` then writes.
 *
 * The React names come from `lib/icon-names.source.ts`.
 *
 * Usage:
 *   tsx scripts/sync-icons.ts           write them
 *   tsx scripts/sync-icons.ts --check   fail if one has drifted
 */

import { readFileSync, writeFileSync } from "node:fs"
import { dirname, join } from "node:path"
import { fileURLToPath } from "node:url"
import { ICON_PATHS, type IconName } from "../components/registry/n1-tokens/site-icons"
import { ICON_EXPORTS } from "../lib/icon-names.source"

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..")
const REACT = "components/registry/n1-tokens/mzizi-icons.tsx"
const RUST = "components/registry/n1-tokens/site-icons.rs"
const MZIZI = "components/registry/n1-tokens/site-icons.mz"
const BEGIN = "// BEGIN GENERATED: icons (pnpm icons:sync)"
const END = "// END GENERATED: icons"

const glyphs = Object.entries(ICON_PATHS) as [IconName, string][]

/** `arrow-left` → `ArrowLeftGlyph`, the module-private name the exports point at. */
function local(name: string) {
  return name.replace(/(^|-)([a-z0-9])/g, (_, __, c: string) => c.toUpperCase()) + "Glyph"
}

function reactRegion() {
  const lines = [BEGIN, ""]
  const seen = new Map<string, string>()
  for (const [name, d] of glyphs) {
    lines.push(`const ${local(name)} = /* @__PURE__ */ glyph(`, `  ${JSON.stringify(name)},`, `  ${JSON.stringify(d)}`, `)`)
  }
  lines.push("", "export {")
  for (const [name] of glyphs) {
    for (const exported of ICON_EXPORTS[name]) {
      const taken = seen.get(exported)
      if (taken) throw new Error(`"${exported}" is named by both "${taken}" and "${name}"`)
      seen.set(exported, name)
      lines.push(`  ${local(name)} as ${exported},`, `  ${local(name)} as ${exported}Icon,`)
    }
  }
  lines.push("}", "", END)
  return lines.join("\n")
}

function react(current: string) {
  const from = current.indexOf(BEGIN)
  const to = current.indexOf(END)
  if (from < 0 || to < from) throw new Error(`${REACT} has lost its GENERATED markers`)
  return current.slice(0, from) + reactRegion() + current.slice(to + END.length)
}

function rust() {
  const rows = [...glyphs].sort(([a], [b]) => (a < b ? -1 : 1))
  return `//! SITE ICONS: Mzizi's own icon set, for Rust.
//!
//! GENERATED from \`site-icons.ts\` by \`pnpm icons:sync\`: edit that file, never this one. The Astro
//! and React \`Icon\` draw the same paths. Each glyph is one stroke path on a 24px grid, drawn at
//! 1.75 weight with round caps and joins. \`site-icon.rs\` renders one.

/// Every glyph as \`(name, path)\`, sorted by name.
#[rustfmt::skip]
pub const ICON_PATHS: &[(&str, &str)] = &[
${rows.map(([name, d]) => `    (${JSON.stringify(name)}, ${JSON.stringify(d)}),`).join("\n")}
];

/// The path of the glyph called \`name\`, or \`None\` when the set has no such glyph.
#[must_use]
pub fn icon_path(name: &str) -> Option<&'static str> {
    ICON_PATHS
        .binary_search_by_key(&name, |&(key, _)| key)
        .ok()
        .map(|i| ICON_PATHS[i].1)
}
`
}

function mzizi() {
  const rows = [...glyphs].sort(([a], [b]) => (a < b ? -1 : 1))
  return `## The drawings of Mzizi's own icons, by name.
## GENERATED from site-icons.ts by pnpm icons:sync: edit that file, never this one.
module site_icons

  ## The line an icon is drawn with, or none where there is no such icon.
  public fn line_of(name: text): option(text)
    match name
${rows.map(([name, d]) => `      case ${JSON.stringify(name)}\n        return ${JSON.stringify(d)}`).join("\n")}
      else
        return none
    end
  end fn line_of

end module site_icons
`
}

const check = process.argv.includes("--check")
const stale: string[] = []

for (const [file, render] of [
  [REACT, react],
  [RUST, rust],
  [MZIZI, mzizi],
] as const) {
  const path = join(ROOT, file)
  let current = ""
  try {
    current = readFileSync(path, "utf8")
  } catch {
    // The Rust file is wholly generated, so it may not exist yet.
  }
  const next = render(current)
  if (next === current) continue
  if (file === MZIZI && !check) console.log("An icon changed: run `pnpm mz:build` too (see scripts/check-mz.mjs).")
  if (check) stale.push(file)
  else writeFileSync(path, next)
}

if (stale.length > 0) {
  console.error(`Out of date with site-icons.ts: ${stale.join(", ")}. Run \`pnpm icons:sync\`.`)
  process.exit(1)
}
console.log(`${glyphs.length} icons ${check ? "match" : "written to"} the React, Rust and Mzizi builds.`)
