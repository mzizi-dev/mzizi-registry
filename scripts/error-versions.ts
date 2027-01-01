/**
 * Which parts still lack a version of themselves for when things go wrong.
 *
 *   pnpm versions:list            every family, with what each part lacks
 *   pnpm versions:list overlays   one family
 *   pnpm versions:write           take the parts that are finished off the list
 *
 * The rules are in lib/error-versions.ts, and docs/error-versions.md shows how to write each
 * version. `__tests__/lib/error-versions.test.ts` fails when the list is out of date, and when
 * a part that is not on it lacks a version.
 */
import { readFileSync, writeFileSync } from "node:fs"
import path from "node:path"

import { componentFamilies } from "../lib/component-families"
import { lackingByFamily, readPartSources } from "../lib/error-versions-registry"
import type { Version } from "../lib/error-versions"

const WORDS: Record<Version, string> = {
  holds: "hold what the app gives it",
  empty: "an empty version",
  failed: "a failed version",
}
const FILE = path.join(process.cwd(), "lib/error-versions.json")

const args = process.argv.slice(2)
const lacking = lackingByFamily(readPartSources())

if (args.includes("--write")) {
  const notes = JSON.parse(readFileSync(FILE, "utf8"))
  const left = (list: Record<string, Record<string, unknown>>) => Object.values(list).flatMap((parts) => Object.keys(parts))
  const before = new Set(left(notes.lacking))
  const added = before.size === 0 ? [] : left(lacking).filter((name) => !before.has(name))
  if (added.length > 0) {
    console.error(`✗ these parts are not on the list, so give them the version they lack:\n  ${added.join("\n  ")}`)
    process.exit(1)
  }
  writeFileSync(FILE, `${JSON.stringify({ ...notes, lacking }, null, 2)}\n`)
  console.log(`✓ ${left(lacking).length} parts left`)
} else {
  const only = args.find((arg) => !arg.startsWith("-"))
  if (only && !componentFamilies.some((family) => family.id === only)) {
    console.error(`✗ no family is called ${only}. The families: ${componentFamilies.map((family) => family.id).join(", ")}`)
    process.exit(1)
  }
  let count = 0
  for (const [family, parts] of Object.entries(lacking)) {
    if (only && family !== only) continue
    console.log(`\n${family} (${Object.keys(parts).length})`)
    for (const [name, versions] of Object.entries(parts)) {
      console.log(`  ${name}: ${versions.map((version) => WORDS[version]).join(", ")}`)
      count++
    }
  }
  console.log(count === 0 ? `✓ nothing is missing${only ? ` in ${only}` : ""}` : `\n${count} parts left. How to write each version: docs/error-versions.md`)
}
