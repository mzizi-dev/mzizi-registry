#!/usr/bin/env node
/**
 * Gives `mzizi-roots` the styles of its parts: `mzizi_roots::styles`.
 *
 * The stylesheets have one source, `styles/pattern/`, and one build, `mzizi-css` (Lightning CSS), which
 * writes `styles/pattern/dist/`. React and Astro apps get them through `mz add` and the packages. A Rust
 * app gets the same files from the crate. A crate can only ship what is under it, so they are copied to
 * `src/styles/`, as the components are (scripts/generate-rust-components.mjs).
 *
 * A part that still writes utility classes gets `classes`, the rules for those from `mzizi-classes.json`, so
 * it has its look in an app with no Tailwind too.
 *
 * Which part needs which sheet is read from the part: its source names it, or a sheet has rules for it. The sets are lib/sets.json.
 *
 *   node scripts/generate-rust-styles.mjs [--check]
 */
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs"
import { basename, join } from "node:path"

import { sources as mzizi } from "./mz-stage.mjs"

const CRATE = "mzizi-rs/crates/mzizi-roots/src/styles"
const DIST = "styles/pattern/dist"
const json = (p) => JSON.parse(readFileSync(p, "utf8"))

/** What every part needs, in the order they have to load. */
const BASE = ["tokens", "floor", "mzizi-theme"]

/** The sheets that have rules for a part, for one that doesn't name its own. */
const SHEETS = readdirSync("styles/pattern").filter((f) => f.endsWith(".css")).map((f) => [f.slice(0, -4), readFileSync(`styles/pattern/${f}`, "utf8").replace(/\/\*[\s\S]*?\*\//g, "")])
const drawn = BASE.map((s) => readFileSync(`styles/pattern/${s}.css`, "utf8")).join("\n")
const drawing = (name) => drawn.includes(`[data-slot="${name}"]`) ? [] : SHEETS.filter(([s, css]) => !BASE.includes(s) && css.includes(`[data-slot="${name}"]`)).map(([s]) => s)

const COPIES = "mzizi-rs/crates/mzizi-roots/src/generated"
/** A part that writes its own utility classes, and a part that only has hooks. */
const classed = (source) => /\.class\(|^ +class = /m.test(source)
// A part that is written in Mzizi carries its classes in its `.mz`.
const mz = new Map(mzizi(".").flatMap((f) => (f.written ? [[basename(f.path, ".mz"), f.source]] : [])))
const copies = readdirSync(COPIES)
  .filter((f) => f.endsWith(".rs"))
  .map((f) => f.slice(0, -3))
  .map((name) => [name, readFileSync(join(COPIES, `${name}.rs`), "utf8") + (mz.get(name) ?? "")])
const named = (source) => [...source.matchAll(/styles\/pattern\/([\w-]+)\.css/g)].map((m) => m[1]).filter((s) => !BASE.includes(s))

/** The files the parts share (`kit`, `record`): each says which sheet draws what it writes. */
const SRC = "mzizi-rs/crates/mzizi-roots/src"
const sources = new Map([
  ...["kit", "parts", "record"].map((f) => [f, readFileSync(join(SRC, `${f}.rs`), "utf8")]),
  ...copies.map(([name, source]) => [name.replaceAll("-", "_"), source]),
])
const own = new Map(copies.map(([name, source]) => [name.replaceAll("-", "_"), named(source).length ? named(source) : drawing(name)]))

/** What checks an address, reads a name or lists choices, and draws nothing. */
const CHECKS = new Set(["Accent", "MarkdownLinks", "address", "fill", "given", "keep", "name", "safe_href", "safe_link", "words"])

/**
 * The files that a file draws with: another part (`super::empty::view`, `crate::components::{avatar, error}`)
 * or a shared one. A check that it takes from one brings no look with it.
 */
function calls(source) {
  const code = source.split("#[cfg(test)]")[0].replace(/^\s*\/\/.*$/gm, "")
  const found = new Set()
  const take = (path) => {
    const [called, what] = path.trim().split("::")
    const name = sources.has(called) ? called : `mzizi_${called}` // `verified_badge` is mzizi-verified-badge
    const draws = !what || (what.match(/\w+/g) ?? []).some((w) => !CHECKS.has(w))
    if (draws && sources.has(name)) found.add(name)
  }
  for (const [, one, many] of code.matchAll(/\b(?:crate::components|super|crate)::(?:(\w+(?:::(?:\w+|\{[^}]*\}))?)|\{([\w\s,]*)\})/g)) {
    if (one) take(one)
    else many.split(",").forEach(take)
  }
  return found
}

/** A part's own sheets, and the sheets of every part and shared file it draws with. */
function sheetsOf(name) {
  const seen = new Set([name.replaceAll("-", "_")])
  for (const file of seen) for (const next of calls(sources.get(file))) seen.add(next)
  return [...new Set([...seen].flatMap((file) => own.get(file) ?? named(sources.get(file))))].sort()
}

const parts = copies
  .map(([name, source]) => [name, [...sheetsOf(name), ...(classed(source) ? ["classes"] : [])]])
  .sort(([a], [b]) => (a < b ? -1 : 1))

/**
 * The sheet for the classes those parts write, from `mzizi-classes.json`, for an app with no Tailwind.
 * The same steps as `Data::sheet` in mzizi-cli `src/add/classes.rs`.
 */
function classesSheet() {
  const data = json("components/registry/n1-tokens/mzizi-classes.json")
  const used = new Set(copies.filter(([, source]) => classed(source)).flatMap(([, source]) => [/[\s"'`]+/, /[\s"`]+/, /[\s'`]+/].flatMap((by) => source.split(by))))
  const rules = data.rules.filter(([name]) => used.has(name)).map(([, css]) => css)
  const [values, properties, frames] = [new Map(), new Map(), new Map()]
  const queue = [...rules]
  for (let css = queue.pop(); css !== undefined; css = queue.pop()) {
    for (const [name] of css.matchAll(/--[\w-]+/g)) {
      if (name in data.values && !values.has(name)) queue.push(values.set(name, data.values[name]).get(name))
      if (name in data.properties) properties.set(name, data.properties[name])
    }
    if (css.includes("animation") || !css.includes("{"))
      for (const [word] of css.matchAll(/[\w-]+/g))
        if (word in data.keyframes && !frames.has(word)) queue.push(frames.set(word, data.keyframes[word]).get(word))
  }
  const sorted = (map) => [...map].sort(([a], [b]) => (a < b ? -1 : 1))
  return [
    "@layer mzizi-reset,mzizi-classes;",
    ...sorted(properties).map(([, css]) => css),
    `:root{${sorted(values).map(([name, v]) => `${name}:${v}`).join(";")}}`,
    ...sorted(frames).map(([, css]) => css),
    `@layer mzizi-reset{${data.reset.trim()}}`,
    `@layer mzizi-classes{${rules.join("")}}\n`,
  ].join("\n")
}

// A part that draws something, and that no sheet draws yet: it has `data-slot` and no class, so it shows
// bare. The list gets shorter as parts get their look, and the crate says so until then.
const UNSEEN = new Set(["discover-meta", "site-head-meta"]) // what belongs in a page's head
const bare = parts
  .filter(([name, sheets]) => !sheets.length && !drawn.includes(`[data-slot="${name}"]`))
  .filter(([name]) => !BASE.some((s) => copies.find(([n]) => n === name)[1].includes(`styles/pattern/${s}.css`)))
  .filter(([name]) => !UNSEEN.has(name))
  .filter(([name]) => copies.find(([n]) => n === name)[1].match(new RegExp(`data-slot[\\\\"=, ]+${name}[\\\\"]`)))
  .map(([name]) => name)
const has = new Set(parts.map(([name]) => name))
const used = [...BASE, ...[...new Set(parts.flatMap(([, s]) => s))].filter((s) => s !== "classes").sort(), "classes"]

const { $comment: _, ...sets } = json("lib/sets.json")
const list = (items) => `&[${items.map((i) => `"${i}"`).join(", ")}]`
const row = (name, items) => `    ("${name}", ${list(items)}),`
const sheetRow = (s) => `    ("${s}", include_str!("${s}.min.css")),`
const module = `// GENERATED by scripts/generate-rust-styles.mjs. DO NOT EDIT. Regenerate with \`pnpm rust:generate\`.

/// Every stylesheet this crate carries, by name, in the order they have to load.
pub const SHEETS: &[(&str, &str)] = &[
${used.map(sheetRow).join("\n")}
];

/// Each part, and the sheets it needs besides \`tokens\`, \`floor\` and \`mzizi-theme\`.
pub const PARTS: &[(&str, &[&str])] = &[
${parts.map(([n, s]) => row(n, s)).join("\n")}
];

/// The parts that no sheet draws yet. They show with the browser's own look until they have one.
pub const BARE: &[&str] = ${list(bare)};

/// Each set (\`mz add payments\`), and its parts that this crate has.
pub const SETS: &[(&str, &[&str])] = &[
${Object.entries(sets)
  .map(([n, s]) => [n, s.parts.filter((p) => has.has(p))])
  .filter(([, p]) => p.length)
  .map(([n, p]) => row(n, p))
  .join("\n")}
];
`

const files = new Map([["generated.rs", module], ...used.map((s) => [`${s}.min.css`, s === "classes" ? classesSheet() : readFileSync(join(DIST, `${s}.min.css`), "utf8")])])
const extra = existsSync(CRATE) ? readdirSync(CRATE).filter((f) => !files.has(f)) : []
const stale = [...files].filter(([f, text]) => !existsSync(join(CRATE, f)) || readFileSync(join(CRATE, f), "utf8") !== text)
if (process.argv.includes("--check")) {
  if (stale.length || extra.length) {
    console.error(`✗ ${[...stale.map(([f]) => f), ...extra].join(", ")} in ${CRATE} is stale. Run \`pnpm pattern:build\`, then \`pnpm rust:generate\`.`)
    process.exit(1)
  }
  console.log(`✓ mzizi-roots carries ${used.length} stylesheets for ${parts.length} parts.`)
} else {
  mkdirSync(CRATE, { recursive: true })
  for (const f of extra) rmSync(join(CRATE, f))
  for (const [f, text] of stale) writeFileSync(join(CRATE, f), text)
  console.log(`✓ mzizi-roots carries ${used.length} stylesheets for ${parts.length} parts; wrote ${stale.length} file(s)`)
}
