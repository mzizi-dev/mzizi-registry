/**
 * Writes `components/registry/n1-tokens/mzizi-updates.json`: what `mz update` needs to tell an
 * old copy from one a person has made their own.
 *
 *   past     a fingerprint of every version of every installable file that a release had, by file name.
 *            A project's file with one of these is Mzizi's own, old and untouched, so it is safe to replace
 *   installed  where a part lands when that is not its own name, and the part
 *   tokens   for each theme, every token with its value now and each value it had before
 *   retired  token names that no longer exist, and what to use
 *   banned   styles Mzizi no longer allows, each a pattern with its reason
 *   renames  a part's old name, and its name now
 *
 * It reads the release tags, so it runs in a full clone, once, when a release is prepared:
 *
 *   pnpm updates:generate         write the file
 *   pnpm updates:generate:check        the file is for the version in package.json (CI; needs no tags)
 *
 * With no tags it adds to what the file has, and never takes a version away.
 */
import { execFileSync } from "node:child_process"
import { createHash } from "node:crypto"
import { existsSync, readFileSync, writeFileSync } from "node:fs"
import { basename } from "node:path"

const OUT = "components/registry/n1-tokens/mzizi-updates.json"
const TOKENS = "components/registry/n1-tokens/mzizi-tokens-globals.css"
const { version } = JSON.parse(readFileSync("package.json", "utf8"))
const old = existsSync(OUT) ? JSON.parse(readFileSync(OUT, "utf8")) : { past: {}, tokens: {} }

if (process.argv.includes("--check")) {
  if (old.through !== version) {
    console.error(`✗ ${OUT} knows releases through ${old.through}, and this is ${version}. Run \`pnpm updates:generate\`.`)
    process.exit(1)
  }
  console.log(`✓ mz update knows every release through ${version}.`)
  process.exit(0)
}

const git = (args, input) => execFileSync("git", args, { input, maxBuffer: 1 << 30 })

/** The same as `fingerprint` in mzizi-cli `src/add/lock.rs`: what a formatter changes does not count. */
export function fingerprint(text) {
  const kept = text.replace(/[\s;,()'"`]/g, "")
  return createHash("sha256").update(kept).digest("hex").slice(0, 16)
}

/** The custom properties of a token sheet, by theme: `:root`, the dark block, and `@theme`. */
export function readTokens(css) {
  const themes = { light: {}, dark: {}, theme: {} }
  const text = css.replace(/\/\*[\s\S]*?\*\//g, "")
  const blocks = /(?:^|\n)((?::root|\.dark|\[data-theme="dark"\]|@theme)[^{};]*)\{([^{}]*)\}/g
  for (const [, head, body] of text.matchAll(blocks)) {
    const at = head.startsWith("@theme") ? "theme" : /dark/.test(head) ? "dark" : "light"
    // `:root[data-…]` is a variant, not the theme.
    if (at === "light" && head.trim() !== ":root") continue
    for (const [, name, value] of body.matchAll(/(--[\w-]+)\s*:\s*([^;]+)/g)) themes[at][name] = value.replace(/\s+/g, " ").replace(/\( /g, "(").replace(/ \)/g, ")").trim()
  }
  return themes
}

const INSTALLED = /^(?:components|lib|hooks|styles)\/.*\.(?:tsx?|astro|css)$/
const SKIP = /\/(?:dist|assets)\/|-styles\.css$|\.generated\.|\.test\.|globals\.css$/

const registry = JSON.parse(readFileSync("registry.json", "utf8"))
const names = new Set(registry.items.flatMap((i) => (i.files ?? []).map((f) => basename(f.target ?? f.path))))
const tags = git(["tag", "--list", "v*.*.*", "--sort=v:refname"]).toString().split("\n").filter(Boolean)

// Every version of every file, and of the token sheet, each read once.
const blobs = new Map() // sha → the file names it was released as
const sheets = [] // the token sheets, oldest first
for (const tag of tags) {
  const tree = git(["ls-tree", "-r", tag]).toString().split("\n").filter(Boolean)
  const paths = new Map(tree.map((l) => [l.slice(l.indexOf("\t") + 1), l.split(/\s+/)[2]]))
  const sheet = paths.get(TOKENS) ?? [...paths].find(([p]) => /(?:^|\/)[\w-]*globals\.css$/.test(p) && !p.startsWith("."))?.[1]
  if (sheet && sheets.at(-1) !== sheet) sheets.push(sheet)
  for (const [path, sha] of paths) {
    const name = basename(path)
    if (!INSTALLED.test(path) || SKIP.test(path)) continue
    if (!path.startsWith("components/registry/") && !names.has(name)) continue
    blobs.set(sha, (blobs.get(sha) ?? new Set()).add(name))
  }
}

/** The text of each blob, by sha. */
function read(shas) {
  const texts = new Map()
  const out = git(["cat-file", "--batch"], `${shas.join("\n")}\n`)
  for (let at = 0; at < out.length; ) {
    const end = out.indexOf(10, at)
    const [sha, , size] = out.subarray(at, end).toString().split(" ")
    texts.set(sha, out.subarray(end + 1, end + 1 + Number(size)).toString("utf8"))
    at = end + 2 + Number(size)
  }
  return texts
}
const texts = tags.length ? read([...new Set([...blobs.keys(), ...sheets])]) : new Map()

const past = new Map(Object.entries(old.past).map(([k, v]) => [k, new Set(v)]))
for (const [sha, files] of blobs)
  for (const name of files) past.set(name, (past.get(name) ?? new Set()).add(fingerprint(texts.get(sha))))

// A part that installs under another name than its own: `mzizi-icons` is `lib/icons/index.tsx`.
const installed = {}
for (const { name, files = [] } of registry.items)
  for (const { path, target = path } of files) {
    if (!INSTALLED.test(target) || basename(target).replace(/\.\w+$/, "") === name) continue
    installed[target] = name
    const prints = past.get(basename(path))
    if (prints) past.set(basename(target), new Set([...(past.get(basename(target)) ?? []), ...prints]))
  }

const now = readTokens(readFileSync(TOKENS, "utf8"))
const seen = { light: {}, dark: {}, theme: {} }
for (const theme of Object.keys(seen))
  for (const [name, t] of Object.entries(old.tokens[theme] ?? {})) seen[theme][name] = new Set([...t.was, t.now])
for (const sha of sheets)
  for (const [theme, values] of Object.entries(readTokens(texts.get(sha))))
    for (const [name, value] of Object.entries(values)) (seen[theme][name] ??= new Set()).add(value)

const tokens = {}
for (const theme of Object.keys(seen)) {
  tokens[theme] = {}
  for (const name of Object.keys({ ...now[theme], ...seen[theme] }).sort()) {
    const value = now[theme][name]
    const was = [...(seen[theme][name] ?? [])].filter((v) => v !== value)
    if (value !== undefined) tokens[theme][name] = { now: value, was }
  }
}

const SIZES = ["xs", "sm", "md", "lg", "xl", "2xl", "3xl", "4xl", "5xl", "6xl"]
const everywhere = new Set(Object.values(now).flatMap(Object.keys))
const retired = Object.fromEntries(
  [
    ...SIZES.map((s) => [`--spacing-${s}`, `--space-${s}`]),
    ["--color-base", "--color-background"],
  ].filter(([name]) => !everywhere.has(name)),
)

// Rust's `regex` runs these, so no lookaround. `__tests__/sets/updates.test.ts` holds them to
// `__tests__/calm-surfaces.test.ts`: Mzizi's own parts never match.
const banned = [
  {
    id: "side-edge",
    pattern:
      "(?:^|[^\\w-])border-[lrse]-(?:[2-9]|\\[(?:var|#|[2-9]))|border(?:Left|InlineStart)Color|inset -?[2-9]px 0 0|border-(?:left|inline-start):\\s*(?:0?\\.[1-9]\\d*rem|[2-9]px|var\\(--space)",
    why: "a thick edge down one side of a card",
    instead: "a whole thin edge (ring-1 ring-border), or a dot, an icon or a tint in the colour",
  },
  {
    id: "muted-hover",
    pattern: "(?:hover|focus|focus-visible):bg-muted(?:[^\\w/-]|$)|:hover[^{]*\\{[^}]*background(?:-color)?:\\s*var\\(--muted\\)",
    why: "a hover that vanishes in dark",
    instead: "hover:bg-foreground/[0.06]",
  },
  {
    id: "hover-lift",
    pattern: "hover:(?:scale-|-translate-y|shadow-(?:md|lg|xl|2xl))",
    why: "a card that lifts or zooms under a pointer",
    instead: "hover:ring-1 hover:ring-border",
  },
]

const sorted = (m) => Object.fromEntries([...m].sort(([a], [b]) => (a < b ? -1 : 1)).map(([k, v]) => [k, [...v].sort()]))
// Names from before lib/component-renames.json, and one that only a release note had. The other parts of
// 4.0.1 with a new name (`event-card`, `user-menu`) are words an app may use for a file of its own.
const renames = {
  ...JSON.parse(readFileSync("lib/component-renames.json", "utf8")),
  ...Object.fromEntries(["header", "footer", "sidebar", "bottom-nav"].map((n) => [`mukoko-${n}`, `mzizi-${n}`])),
  "app-copy-button": "mzizi-copy-button",
}
const doc = { format: 1, through: version, past: sorted(past), installed, tokens, retired, banned, renames }
writeFileSync(OUT, `${JSON.stringify(doc, null, 1)}\n`)
const versions = [...past.values()].reduce((n, s) => n + s.size, 0)
console.log(`✓ ${tags.length} releases: ${versions} versions of ${past.size} files, ${Object.values(tokens).flatMap(Object.values).filter((t) => t.was.length).length} tokens that changed`)
