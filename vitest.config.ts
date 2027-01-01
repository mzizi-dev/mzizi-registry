import { defineConfig } from "vitest/config"
import react from "@vitejs/plugin-react"
import path from "path"
import { existsSync, readdirSync } from "node:fs"

/**
 * `@/components/ui/*` resolves to the portal's own files first, then to the
 * registry directories — mirroring the `paths` entry in tsconfig.json, which
 * Vitest does not read. Registry source imports the path a CONSUMER installs
 * to, so it must keep working here without the source being forked.
 */
const REGISTRY_UI_ROOTS = readdirSync(path.resolve(__dirname, "components/registry"))
  .filter((dir) => /^n\d+-/.test(dir))
  .sort((a, b) => Number(a.slice(1).split("-")[0]) - Number(b.slice(1).split("-")[0]))
  .map((dir) => `components/registry/${dir}`)

/**
 * Extensions this alias map may point at.
 *
 * The registry is bilingual — `button.tsx` and `button.rs` are one component implemented for
 * React and for Rust (CLAUDE.md §8.9) — and stripping the extension collapses both onto the
 * same `find` key. `readdirSync` returns them alphabetically, so `.rs` sorted ahead of `.tsx`
 * and the first matching alias won: every test importing a primitive got handed Rust, and
 * vite failed on `pub const fn` as invalid JS. An allow-list is right here (unlike in
 * `lib/registry-source.ts`, where it is deliberately an exclude list) because this map exists
 * only to resolve JS module imports — a `.swift` or `.py` token file is not a module vitest
 * could ever load, so silently skipping it is the correct behaviour rather than a hidden 404.
 */
const JS_EXTENSIONS = new Set([".tsx", ".ts", ".jsx", ".js"])

/** One alias per registry component, ahead of the `@` catch-all. */
const registryUiAliases = REGISTRY_UI_ROOTS.flatMap((root) =>
  existsSync(path.resolve(__dirname, root))
    ? readdirSync(path.resolve(__dirname, root))
        .filter((file) => JS_EXTENSIONS.has(path.extname(file).toLowerCase()))
        .map((file) => ({
          find: `@/components/ui/${file.replace(/\.[^.]+$/, "")}`,
          replacement: path.resolve(__dirname, root, file),
        }))
    : []
)

/**
 * `@/lib/<name>` for a framework-free registry module (`ui-variants`, `app-nav`,
 * `server-table`, …) that has no copy under the repo's own `lib/`: it installs to
 * `lib/<name>.ts`, so registry `.tsx` imports it by that path.
 */
const registryLibAliases = REGISTRY_UI_ROOTS.flatMap((root) =>
  readdirSync(path.resolve(__dirname, root))
    .filter((file) => file.endsWith(".ts") && !existsSync(path.resolve(__dirname, "lib", file)))
    .map((file) => ({
      find: `@/lib/${file.replace(/\.ts$/, "")}`,
      replacement: path.resolve(__dirname, root, file),
    }))
)

/** `@/hooks/<name>` for a registry hook with no copy under the repo's own `hooks/`, as tsconfig.json has it. */
const NODES_ROOT = path.resolve(__dirname, "components/registry")
const registryHookAliases = readdirSync(NODES_ROOT).flatMap((node) =>
  readdirSync(path.resolve(NODES_ROOT, node))
    .filter((file) => /^use-.*\.ts$/.test(file) && !existsSync(path.resolve(__dirname, "hooks", file)))
    .map((file) => ({
      find: `@/hooks/${file.replace(/\.ts$/, "")}`,
      replacement: path.resolve(NODES_ROOT, node, file),
    }))
)

/**
 * A registry component imports a brand asset as `./assets/<file>`, the way it installs
 * (`assets/` beside the component); on disk the assets live once, in
 * `components/registry/assets/`.
 */
const REGISTRY_DIR = path.resolve(__dirname, "components/registry")
const registryAssets = {
  name: "mzizi-registry-assets",
  enforce: "pre" as const,
  resolveId(source: string, importer?: string) {
    if (!importer || !source.startsWith("./") || !importer.startsWith(REGISTRY_DIR)) return null
    if (!source.startsWith("./assets/")) {
      // A framework-free module imports its neighbour by the place it installs to, `lib/<file>.ts`.
      if (existsSync(path.resolve(path.dirname(importer), `${source}.ts`))) return null
      return (
        registryLibAliases.find((alias) => alias.find === `@/lib/${source.slice(2)}`)?.replacement ??
        [path.resolve(__dirname, "lib", `${source.slice(2)}.ts`)].find((file) => existsSync(file)) ??
        null
      )
    }
    const file = path.join(REGISTRY_DIR, source.slice(2))
    return existsSync(file) ? file : null
  },
}

/** The CSP suite, run after the rest (see `projects`). */
const CSP_SUITE = "__tests__/contracts/no-inline-style.test.tsx"

export default defineConfig({
  plugins: [react(), registryAssets],
  test: {
    environment: "jsdom",
    globals: true,
    setupFiles: ["./vitest.setup.ts"],
    // React's CJS files check `process.env.NODE_ENV === "development"` at
    // require-time to pick dev vs prod builds. Vitest defaults NODE_ENV to
    // "test", which falls back to React's production build — that strips
    // `React.act`, breaking @testing-library/react's `render()`. Force
    // "development" for the test runtime so the dev React build loads.
    env: { NODE_ENV: "development" },
    // The registry-wide CSP suite (#444) parses and renders every contract-held
    // build, which is CPU-heavy. It runs in its own project, after every other
    // file, so it never starves a timing-bounded test (markdown-renderer's
    // linear-time checks) running beside it. `groupOrder` runs groups in turn.
    // `include` and `exclude` live only here: a project that `extends` the
    // root would add the root's lists to its own.
    projects: [
      {
        extends: true,
        test: {
          name: "unit",
          include: ["__tests__/**/*.{test,spec}.{ts,tsx}"],
          // The Astro implementations run under vitest.astro.config.ts (Astro compiles them).
          exclude: ["**/node_modules/**", "__tests__/astro/**", CSP_SUITE],
          sequence: { groupOrder: 0 },
        },
      },
      {
        extends: true,
        test: { name: "csp", include: [CSP_SUITE], sequence: { groupOrder: 1 } },
      },
    ],
  },
  resolve: {
    alias: [...registryUiAliases, ...registryLibAliases, ...registryHookAliases, { find: "@/components/brand", replacement: path.resolve(__dirname, "components/layout") }, { find: "@", replacement: path.resolve(__dirname, ".") }],
    conditions: ["development", "module", "browser", "default"],
  },
})
