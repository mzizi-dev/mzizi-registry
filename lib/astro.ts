/**
 * The Astro target: what `GET /v1/astro/{name}` serves and `mz add --target astro`
 * installs (mzizi-registry#397).
 *
 * A component's Astro implementation is the `<name>.astro` file beside its `.tsx` (and
 * `.rs`), one component, one contract, several targets. Pure Astro: no React or other
 * framework under it, zero client JavaScript unless its contract allows one enhancement
 * script. Registry `.astro` files, and the framework-free `.ts` modules they use
 * (`ui-utils`, `ui-variants`, `app-nav`, `server-*`, …), import each other FLAT, the way
 * an installer puts them into one directory: `./button.astro`, `./ui-utils`,
 * `./server-cookies.js`. A brand asset (`components/registry/assets/`) is imported as
 * `./assets/<file>` and installs beside the component in `assets/`.
 *
 * So the document for a name is derived from its source, never restated in
 * `registry.json`: its flat imports are its `registryDependencies` (absolute
 * `/v1/astro/` URLs, never bare names), its bare imports its npm `dependencies`, and its
 * `./assets/` imports ship as base64 files beside it, and the stylesheet it names in its
 * comment (`styles/pattern/<sheet>.css`) is a dependency that installs into `src/styles/mzizi/`.
 *
 * mzizi-dev/mzizi-api-gateway bundles this module at its pinned registry commit.
 */
import ASSETS from "./registry-assets.generated.json"
import { componentTargets, readComponentSourceFor } from "./registry-source"

/** Where `mz add --target astro` installs every file, relative to the project root. */
export const ASTRO_INSTALL_DIR = "src/components/mzizi"

/** The origin and prefix of the Astro route, as `registryDependencies` are written. */
export const ASTRO_ROUTE = "https://api.mzizi.dev/v1/astro"

export interface AstroFile {
  /** Where the file lives in this registry. */
  path: string
  type: "registry:astro" | "registry:lib" | "registry:asset" | "registry:file"
  /** Where it installs, relative to the project root. */
  target: string
  content: string
  /** Set on binary assets: `content` is base64. */
  encoding?: "base64"
}

export interface AstroDocument {
  $schema: string
  name: string
  type: "registry:astro" | "registry:lib" | "registry:file"
  target: "astro"
  dependencies: string[]
  registryDependencies: string[]
  files: AstroFile[]
}

/** Where a stylesheet installs in an Astro project, relative to the project root. */
export const ASTRO_STYLES_DIR = "src/styles/mzizi"

/** A part with no class of its own names the stylesheet that draws it in its comment. */
const SHEET = /styles\/pattern\/([a-z0-9-]+)\.css/g

/** The registry item that installs `styles/pattern/<sheet>.css` (scripts/generate-sets.mjs). */
const sheetItem = (sheet: string) =>
  `${sheet === "tokens" || sheet === "floor" ? `mzizi-${sheet}` : sheet}-styles`

/** The document for a stylesheet item, or null when `name` is not one. */
function sheetDocument(name: string): AstroDocument | null {
  const content = name.endsWith("-styles") ? readComponentSourceFor(name, "css") : null
  if (content === null) return null
  const sheet = name.replace(/-styles$/, "").replace(/^mzizi-(tokens|floor)$/, "$1")
  return {
    $schema: "https://ui.shadcn.com/schema/registry-item.json",
    name,
    type: "registry:file",
    target: "astro",
    dependencies: [],
    registryDependencies: sheet === "tokens" || sheet === "mzizi-tailwind" ? [] : [`${ASTRO_ROUTE}/mzizi-tokens-styles`],
    files: [
      {
        path: `components/registry/${componentTargets(name).css}`,
        type: "registry:file",
        target: `${ASTRO_STYLES_DIR}/${sheet}.css`,
        content,
      },
    ],
  }
}

const FLAT = /^\.\/([a-z0-9]+(?:-[a-z0-9]+)*)(?:\.astro|\.js|\.ts)?$/
// `?url` asks the build for the file's address in place of its contents.
const ASSET = /^\.\/assets\/([A-Za-z0-9._-]+)(?:\?url)?$/
const SPECIFIERS = /(?:\bfrom\s*|\bimport\s*\(?\s*)["']([^"']+)["']/g

/** Every import specifier in a source file, in order, once each. An import in a comment is an example, not one. */
export function importSpecifiers(source: string): string[] {
  const code = source.replace(/^\s*\/\*[\s\S]*?\*\/|^\s*\/\/.*$/gm, "")
  return [...new Set([...code.matchAll(SPECIFIERS)].map((m) => m[1] ?? ""))]
}

/** The npm package a bare specifier names (`@scope/pkg/sub` → `@scope/pkg`). */
function packageOf(spec: string): string {
  const parts = spec.split("/")
  return spec.startsWith("@") ? parts.slice(0, 2).join("/") : (parts[0] ?? spec)
}

/**
 * A `.ts` module the Astro target may install: framework-free, so no JSX, no React, no
 * "use client", and no `@/` alias import (which only resolves in a shadcn project).
 */
function isFrameworkFree(source: string): boolean {
  if (/^\s*["']use client["']/m.test(source)) return false
  return importSpecifiers(source).every(
    (s) => !s.startsWith("@/") && !/^(react|react-dom|next|preact|vue|svelte)(\/|$)/.test(s)
  )
}

/**
 * The source the Astro target serves for a name, and its kind, or null.
 *
 * A `.ts` qualifies only when it is framework-free AND every flat import it makes
 * qualifies too, so a served document's closure always installs: `mzizi-otel.ts` is
 * framework-free, but it imports a React-only module, so it is not an Astro module.
 */
export function astroSource(
  name: string,
  seen: Set<string> = new Set()
): { ext: "astro" | "ts"; source: string } | null {
  const astro = readComponentSourceFor(name, "astro")
  if (astro !== null) return { ext: "astro", source: astro }
  const ts = readComponentSourceFor(name, "ts")
  if (ts === null || !isFrameworkFree(ts)) return null
  seen.add(name)
  for (const spec of importSpecifiers(ts)) {
    if (!spec.startsWith(".")) continue
    const flat = FLAT.exec(spec)
    if (!flat) return null
    const dep = flat[1] ?? ""
    if (!seen.has(dep) && astroSource(dep, seen) === null) return null
  }
  return { ext: "ts", source: ts }
}

/** True when `/v1/astro/{name}` answers 200. */
export function hasAstro(name: string): boolean {
  return astroSource(name) !== null || sheetDocument(name) !== null
}

/** The image an `./assets/<file>` import names, installed beside the component in `dir`. */
export function assetFile(name: string, spec: string, dir: string): AstroFile | null {
  const file = ASSET.exec(spec)?.[1]
  if (!file) return null
  const content = (ASSETS as Record<string, string>)[`assets/${file}`]
  if (content === undefined) throw new Error(`${name}: imports ${spec}, which is not in components/registry/assets/`)
  return {
    path: `components/registry/assets/${file}`,
    type: "registry:asset",
    target: `${dir}/assets/${file}`,
    content,
    encoding: "base64",
  }
}

/**
 * The registry document for `/v1/astro/{name}`, or null when the name has no Astro
 * implementation (the route's 404). Throws when the source imports a flat name that has
 * no Astro implementation or an asset that is not in the tree: that is a registry defect
 * the build must catch, not something to serve.
 */
export function astroDocument(name: string): AstroDocument | null {
  const found = astroSource(name)
  if (!found) return sheetDocument(name)
  const targets = componentTargets(name)
  const path = `components/registry/${targets[found.ext]}`
  const files: AstroFile[] = [
    {
      path,
      type: found.ext === "astro" ? "registry:astro" : "registry:lib",
      target: `${ASTRO_INSTALL_DIR}/${name}.${found.ext}`,
      content: found.source,
    },
  ]
  const deps = new Set<string>()
  const registryDeps: string[] = []
  for (const spec of importSpecifiers(found.source)) {
    const asset = assetFile(name, spec, ASTRO_INSTALL_DIR)
    if (asset) {
      files.push(asset)
      continue
    }
    const flat = FLAT.exec(spec)
    if (flat) {
      const dep = flat[1] ?? ""
      if (!hasAstro(dep)) throw new Error(`${name}: imports ${spec}, and "${dep}" has no Astro implementation`)
      const url = `${ASTRO_ROUTE}/${dep}`
      if (!registryDeps.includes(url)) registryDeps.push(url)
      continue
    }
    if (spec.startsWith(".") || spec.startsWith("/")) {
      throw new Error(`${name}: ${spec} is not a flat registry import (./<name>, ./<name>.astro or ./assets/<file>)`)
    }
    const pkg = packageOf(spec)
    if (pkg !== "astro") deps.add(pkg)
  }
  for (const [, sheet] of found.source.matchAll(SHEET)) {
    const url = `${ASTRO_ROUTE}/${sheetItem(sheet ?? "")}`
    if (!registryDeps.includes(url)) registryDeps.push(url)
  }
  return {
    $schema: "https://ui.shadcn.com/schema/registry-item.json",
    name,
    type: found.ext === "astro" ? "registry:astro" : "registry:lib",
    target: "astro",
    dependencies: [...deps].sort(),
    registryDependencies: registryDeps,
    files,
  }
}
