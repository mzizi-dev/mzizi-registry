/**
 * Vitest for the registry's Astro implementations (`components/registry/**\/*.astro`).
 *
 * Astro's `getViteConfig` compiles `.astro` files, and no framework renderer is
 * registered: these components are pure Astro, so one that reached for React
 * (or any island) fails to render here.
 *
 * Registry files import each other FLAT, the way `mz add --target astro`
 * installs them into one directory (`./button.astro`, `./ui-utils`,
 * `./server-cookies.js`), while on disk they live under their helix node
 * (`n2-primitives/`, `n6-pages/`, …) and brand assets in `assets/`. `registryFlatImports` resolves a flat
 * specifier that is not beside its importer to the one file of that name in
 * another node directory, so the source is tested exactly as it installs.
 */
import { getViteConfig } from "astro/config"

import { registryFlatImports } from "./__tests__/astro/registry-flat-imports"

export default getViteConfig(
  {
    plugins: [registryFlatImports()],
    test: { include: ["__tests__/astro/**/*.test.ts"] },
  },
  { logLevel: "error" }
)
