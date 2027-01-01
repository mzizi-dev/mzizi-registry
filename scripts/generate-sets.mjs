#!/usr/bin/env node
/**
 * Writes what `mz add <set>` and every part with a stylesheet need into the registry.
 *
 *   pnpm sets:generate          write
 *   pnpm sets:generate --check  fail if a committed file is out of date (CI)
 *
 * Two sources, both read only here:
 *
 *   lib/sets.json         the sets, and the parts in each
 *   styles/pattern/*.css  the stylesheets of the parts that carry no class
 *
 * From them it writes:
 *
 *   components/registry/n1-tokens/<sheet>-styles.css  each stylesheet as an installable file
 *   registry.json                                     one item for each stylesheet and each set,
 *                                                     and, on every part whose source names
 *                                                     `styles/pattern/<sheet>.css`, that
 *                                                     stylesheet as a dependency
 *
 * Before this, `mz add mzizi-profile-card` wrote a card with no look: the part names its
 * stylesheet in a comment, and nothing installed it.
 */
import { existsSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs"
import { join } from "node:path"

const ROOT = process.cwd()
const REGISTRY = join(ROOT, "registry.json")
const PATTERN = join(ROOT, "styles", "pattern")
const SHEET_DIR = "components/registry/n1-tokens"
const UI = "https://api.mzizi.dev/v1/ui/"
const check = process.argv.includes("--check")

const sets = JSON.parse(readFileSync(join(ROOT, "lib", "sets.json"), "utf8"))
delete sets.$comment
const registry = JSON.parse(readFileSync(REGISTRY, "utf8"))

/** `mzizi-profile.css` -> `mzizi-profile-styles`. A part may already have the plain name. */
export const sheetItem = (file) => {
  const base = file.replace(/\.css$/, "")
  return `${["tokens", "floor"].includes(base) ? `mzizi-${base}` : base}-styles`
}

/** The one sentence on top of a sheet: `mzizi-profile.css: the Mzizi look of …`. */
function aboutSheet(file, css) {
  const comment = /\/\*([\s\S]*?)\*\//.exec(css)?.[1] ?? ""
  const text = comment.replace(/^[\s*═]+/gm, " ").replace(/\s+/g, " ").trim()
  const said = text.startsWith(`${file}:`) ? text.slice(file.length + 1).trim() : text
  const first = /^.*?[.](?=\s|$)/.exec(said)?.[0] ?? said
  return first.charAt(0).toUpperCase() + first.slice(1)
}

const files = new Map()
const items = []
const sheets = readdirSync(PATTERN)
  .filter((f) => f.endsWith(".css"))
  .sort()

for (const file of sheets) {
  const css = readFileSync(join(PATTERN, file), "utf8")
  const name = sheetItem(file)
  const path = `${SHEET_DIR}/${name}.css`
  files.set(path, `/* GENERATED from styles/pattern/${file} by \`pnpm sets:generate\`. Edit that file. */\n${css}`)
  items.push({
    name,
    type: "registry:file",
    description: aboutSheet(file, css),
    dependencies: [],
    registryDependencies: file === "tokens.css" ? [] : [`${UI}${sheetItem("tokens.css")}`],
    files: [{ path, target: `styles/mzizi/${file}`, type: "registry:file" }],
    meta: { collection: "styling-libs", owner: "mzizi" },
  })
}

// Mzizi's values with their Tailwind names, for an app that builds its styles with Tailwind and has
// no Mzizi stylesheet yet. It is the whole `globals.css` without the line that loads Tailwind, which
// the app's own stylesheet already has.
{
  const name = "mzizi-tailwind-styles"
  const path = `${SHEET_DIR}/${name}.css`
  const globals = readFileSync(join(ROOT, SHEET_DIR, "mzizi-tokens-globals.css"), "utf8")
  const css = globals.replace(/^@import "tailwindcss"[^\n]*\n/m, "")
  if (css === globals) throw new Error('mzizi-tokens-globals.css no longer has its `@import "tailwindcss"` line')
  files.set(path, `/* GENERATED from mzizi-tokens-globals.css by \`pnpm sets:generate\`. Edit lib/tokens. */\n${css}`)
  items.push({
    name,
    type: "registry:file",
    description:
      "Mzizi's tokens with their Tailwind names, for an app that uses Tailwind and has no Mzizi stylesheet yet. Load it after Tailwind.",
    dependencies: [],
    registryDependencies: [],
    files: [{ path, target: "styles/mzizi/mzizi-tailwind.css", type: "registry:file" }],
    meta: { collection: "styling-libs", owner: "mzizi" },
  })
}

const known = new Set([...registry.items.map((i) => i.name), ...items.map((i) => i.name)])
const problems = []
for (const [name, set] of Object.entries(sets)) {
  const clash = registry.items.find((i) => i.name === name && i.meta?.collection !== "sets")
  if (clash) problems.push(`the set "${name}" has the name of a part`)
  for (const part of set.parts) {
    if (!known.has(part)) problems.push(`the set "${name}" lists "${part}", which the registry does not have`)
    if (/deprecated/i.test(registry.items.find((i) => i.name === part)?.description?.slice(0, 20) ?? ""))
      problems.push(`the set "${name}" lists "${part}", which is deprecated`)
  }
  if (new Set(set.parts).size !== set.parts.length) problems.push(`the set "${name}" lists a part twice`)
  items.push({
    name,
    type: "registry:block",
    title: set.title,
    description: set.description,
    dependencies: [],
    registryDependencies: set.parts.map((p) => `${UI}${p}`),
    meta: {
      collection: "sets",
      node: set.node,
      nodeLabel: set.nodeLabel,
      owner: "mzizi",
      useCases: set.useCases,
      features: [`${set.parts.length} parts, each also installable by its own name`],
    },
  })
}

const SHEET_IN_SOURCE = /styles\/pattern\/([a-z0-9-]+\.css)/g
const sheetNames = new Set(sheets.map(sheetItem))
/** A part's dependencies, with exactly the stylesheets its own source names. */
function withSheets(item) {
  const path = item.files?.[0]?.path ?? ""
  if (!/\.tsx?$/.test(path) || !existsSync(join(ROOT, path))) return item
  const named = new Set([...readFileSync(join(ROOT, path), "utf8").matchAll(SHEET_IN_SOURCE)].map((m) => m[1]))
  for (const file of named) if (!sheets.includes(file)) problems.push(`${item.name} names styles/pattern/${file}, which does not exist`)
  const kept = (item.registryDependencies ?? []).filter((d) => !sheetNames.has(d.split("/").pop()))
  const added = [...named].filter((f) => sheets.includes(f)).sort().map((f) => `${UI}${sheetItem(f)}`)
  return { ...item, registryDependencies: [...kept, ...added] }
}

const written = new Map(items.map((i) => [i.name, i]))
const ours = (i) => i.meta?.collection === "sets" || (i.files?.[0]?.path ?? "").match(/n1-tokens\/[a-z0-9-]+-styles\.css$/)
const next = registry.items
  .filter((i) => written.has(i.name) || !ours(i))
  // Fields the other generators own (title, docs, author, categories) stay as they are.
  .map((i) => (written.has(i.name) ? { ...i, ...written.get(i.name) } : withSheets(i)))
for (const i of items) if (!next.some((n) => n.name === i.name)) next.push(i)
registry.items = next

if (problems.length) {
  console.error(problems.map((p) => `✗ ${p}`).join("\n"))
  process.exit(1)
}

const stale = []
const put = (path, text) => {
  const abs = join(ROOT, path)
  if (existsSync(abs) && readFileSync(abs, "utf8") === text) return
  stale.push(path)
  if (!check) writeFileSync(abs, text)
}
for (const [path, text] of files) put(path, text)
for (const f of readdirSync(join(ROOT, SHEET_DIR))) {
  const path = `${SHEET_DIR}/${f}`
  if (!f.endsWith("-styles.css") || files.has(path)) continue
  stale.push(path)
  if (!check) rmSync(join(ROOT, path))
}
// Key order is registry:normalize's business, so compare the values.
const canonical = (v) =>
  JSON.stringify(v, (_, x) =>
    x && typeof x === "object" && !Array.isArray(x) ? Object.fromEntries(Object.entries(x).sort(([a], [b]) => (a < b ? -1 : 1))) : x
  )
const before = JSON.parse(readFileSync(REGISTRY, "utf8"))
const byName = (r) => [...r.items].sort((a, b) => (a.name < b.name ? -1 : 1))
if (canonical(byName(before)) !== canonical(byName(registry))) {
  stale.push("registry.json")
  if (!check) writeFileSync(REGISTRY, `${JSON.stringify(registry, null, 2)}\n`)
}

const total = `${Object.keys(sets).length} sets, ${sheets.length} stylesheets`
if (check && stale.length) {
  console.error(`✗ out of date: ${stale.join(", ")}. Run \`pnpm sets:generate\`, then \`pnpm registry:normalize\`, and commit.`)
  process.exit(1)
}
console.log(check ? `✓ the registry matches lib/sets.json and styles/pattern (${total})` : `✓ ${total}; wrote ${stale.length} file(s)`)
