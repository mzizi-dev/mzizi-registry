/**
 * Writes `components/registry/n1-tokens/mzizi-classes.json`: the style of every utility class a part
 * uses, so that a part works in an app that has no Tailwind (#708, #976).
 *
 * A part that still carries classes needs something to draw them. Tailwind did that in the app. Here it
 * runs once, in the registry, and only as a compiler: each class becomes one plain rule, and Lightning
 * CSS lowers it for the same browsers as `styles/pattern/`. `mz add` then writes the rules for the
 * classes the installed parts use, and no others, to `styles/mzizi/classes.css`. The Rust parts get
 * theirs from `mzizi_roots::styles`. A part that moves to its own stylesheet drops out by itself.
 *
 *   pnpm classes:generate          write the file
 *   pnpm classes:generate:check    it is current
 */
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs"
import { join } from "node:path"
import { transform } from "lightningcss"
import { __unstable__loadDesignSystem as loadDesignSystem } from "tailwindcss"

import { sources } from "./mz-stage.mjs"

const REGISTRY = "components/registry"
const OUT = `${REGISTRY}/n1-tokens/mzizi-classes.json`
const VALUES = "styles/pattern/tokens.css"
const read = (p) => readFileSync(p, "utf8")

/**
 * What separates two classes in source code. A class can hold a quote of the other kind
 * (`[&_svg:not([class*='size-'])]:size-4`), so each text is also split with one kind left whole.
 * The same as `words` in mzizi-cli `src/add/classes.rs`.
 */
const SEPARATORS = [/[\s"'`]+/, /[\s"`]+/, /[\s'`]+/]

// The browsers of mzizi-rs/crates/mzizi-css.
const targets = { chrome: 111 << 16, edge: 111 << 16, firefox: 113 << 16, safari: (16 << 16) | (2 << 8) }
const lower = (css) => transform({ filename: "classes.css", code: Buffer.from(css), minify: true, targets }).code.toString()

const STYLESHEETS = { tailwindcss: "node_modules/tailwindcss/index.css", "tw-animate-css": "node_modules/tw-animate-css/dist/tw-animate.css" }
const system = await loadDesignSystem(
  `@import "tailwindcss"; @import "tw-animate-css";\n${read(`${REGISTRY}/n1-tokens/mzizi-tailwind-styles.css`)}`,
  {
    base: ".",
    loadStylesheet: async (id) => {
      const path = STYLESHEETS[id] ?? join("node_modules/tailwindcss", id)
      return { base: ".", path, content: read(path) }
    },
  }
)

const parts = readdirSync(REGISTRY, { recursive: true })
  .filter((f) => /\.(tsx?|astro|rs)$/.test(f))
  .map((f) => read(join(REGISTRY, f)))
// A part that is written in Mzizi carries its classes there, and not in its `.rs`.
parts.push(...sources(".").flatMap((f) => (f.written ? [f.source] : [])))
const words = new Set(parts.flatMap((text) => SEPARATORS.flatMap((s) => text.split(s))))
const list = [...words]
const compiled = system.candidatesToCss(list)
const order = new Map(system.getClassOrder(list.filter((_, i) => compiled[i])))

// `@property` blocks are the same for many classes, so each is kept once.
const properties = new Map()
const rules = list
  .flatMap((name, i) => (compiled[i] ? [[name, compiled[i]]] : []))
  .sort(([a], [b]) => (order.get(a) < order.get(b) ? -1 : order.get(a) > order.get(b) ? 1 : a < b ? -1 : 1))
  .map(([name, css]) => {
    const own = css.replace(/@property\s+(--[\w-]+)\s*\{[^}]*\}/g, (block, property) => {
      properties.set(property, lower(block))
      return ""
    })
    return [name, lower(own)]
  })

// The keyframes the classes name, from the same two sources.
const styles = [read(STYLESHEETS["tw-animate-css"]), read("node_modules/tailwindcss/theme.css"), read(`${REGISTRY}/n1-tokens/mzizi-tailwind-styles.css`)].join("\n")
const keyframes = {}
for (const [, name] of styles.matchAll(/@keyframes\s+([\w-]+)/g)) {
  const from = styles.indexOf("{", styles.search(new RegExp(`@keyframes\\s+${name}\\b`)))
  let [at, depth] = [from, 0]
  do depth += { "{": 1, "}": -1 }[styles[at++]] ?? 0
  while (depth)
  keyframes[name] = lower(`@keyframes ${name}${styles.slice(from, at)}`)
}

// A class, or a part's own `style`, can read a theme value that the values sheet does not carry
// (`--animate-spin`, `--color-cobalt`). Those come along.
const known = new Set([...read(VALUES).matchAll(/(--[\w-]+)\s*:/g)].map((m) => m[1]))
const values = {}
const wanted = [...rules.map(([, css]) => css), ...Object.values(keyframes), ...parts]
for (let css = wanted.pop(); css !== undefined; css = wanted.pop())
  for (const [, name] of css.matchAll(/var\(\s*(--[\w-]+)/g)) {
    if (known.has(name) || name in values || properties.has(name) || name.startsWith("--tw-")) continue
    const value = system.theme.get([name])
    if (value === null || value === undefined) continue
    values[name] = value
    wanted.push(value)
  }

const sorted = (entries) => Object.fromEntries([...entries].sort(([a], [b]) => (a < b ? -1 : 1)))
const doc = {
  format: 1,
  reset: lower(read("styles/reset.css")),
  values: sorted(Object.entries(values)),
  properties: sorted(properties),
  keyframes: sorted(Object.entries(keyframes)),
  rules,
}
const text = `${JSON.stringify(doc, null, 1)}\n`
if (process.argv.includes("--check")) {
  if (!existsSync(OUT) || read(OUT) !== text) {
    console.error(`✗ ${OUT} is stale. Run \`pnpm classes:generate\`.`)
    process.exit(1)
  }
  console.log(`✓ ${OUT} is current: ${rules.length} classes.`)
} else {
  writeFileSync(OUT, text)
  console.log(`✓ ${rules.length} classes, ${properties.size} properties, ${Object.keys(keyframes).length} keyframes, ${Object.keys(values).length} values`)
}
