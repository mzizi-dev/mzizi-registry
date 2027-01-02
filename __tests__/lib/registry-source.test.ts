/**
 * `@/lib/registry-source` is the single reader of component source on disk.
 *
 * These run against the REAL `components/registry/**` tree rather than a
 * fixture, because the property that matters is "the file the route serves is
 * the file in the repo" — a fixture would assert the resolver's shape while
 * leaving the thing the migration exists to guarantee untested.
 */

import { REGISTRY_FILES } from "../../lib/registry.generated"
import { describe, expect, it, beforeEach } from "vitest"
import { readFileSync, readdirSync } from "node:fs"
import { join } from "node:path"

import {
  componentsOnDisk,
  readComponentSource,
  resetRegistrySourceCache,
} from "@/lib/registry-source"
import { registryFile } from "../helpers/registry-file"

beforeEach(() => resetRegistrySourceCache())

describe("readComponentSource", () => {
  it("returns the file's real bytes, not a rendering of them", () => {
    expect(readComponentSource("mzizi-seo")).toBe(readFileSync(registryFile("mzizi-seo.ts"), "utf8"))
  })

  it("finds a component without being told its node", () => {
    // The caller has a name, not a node. If the resolver needed the node it
    // would need the node-label table too, and that table would then live in
    // two places.
    expect(readComponentSource("mzizi-seo")).toContain("generateMetadata")
  })

  it("returns null — never an empty string — for a component with no file", () => {
    // A 200 carrying an empty body is exactly how the pre-migration bugs hid,
    // so the absent case has to be distinguishable at the type level.
    expect(readComponentSource("no-such-component-anywhere")).toBeNull()
  })

  it("does not resolve a path traversal to something outside the registry", () => {
    expect(readComponentSource("../../package")).toBeNull()
    expect(readComponentSource("../../../etc/passwd")).toBeNull()
  })
})

// A `resolveComponentSource — the migration window` block stood here, asserting
// disk-wins-over-database and the fallback behaviour for un-extracted components.
// Both are gone with the function: the `source_code` column is empty, every one
// of the 571 components resolves on disk, and `readComponentSource` is the only
// reader. There is no second copy left to prefer over.

describe("componentsOnDisk", () => {
  it("lists migrated components and is sorted", () => {
    const names = componentsOnDisk()
    expect(names).toContain("mzizi-seo")
    expect(names).toEqual([...names].sort())
  })

  it("holds no duplicates — a name maps to exactly one file", () => {
    const names = componentsOnDisk()
    expect(new Set(names).size).toBe(names.length)
  })
})

/**
 * The reader took an ALLOW-list of extensions — `.tsx`, `.ts`, `.css`, `.json` —
 * and the registry is multi-language. Five components fell outside it: N8's
 * `accessibility-audit` (`.md`, a documented SQL pipeline) and N1's Kotlin,
 * Swift, Python and ArkTS token targets.
 *
 * Nothing looked broken, because `resolveComponentSource` fell back to the
 * database column and served them from there. The defect was invisible until
 * the column was dropped — at which point all five would have 404'd in
 * production, past the point of no return. An allow-list fails closed on a
 * language nobody anticipated, and it fails silently.
 */
describe("multi-language components", () => {
  it("reads the five non-TypeScript components an allow-list dropped", () => {
    for (const name of [
      "accessibility-audit", // .md    — N8 assurance
      "mzizi-tokens-kotlin", // .kt    — N1
      "mzizi-tokens-swift", // .swift — N1
      "mzizi-tokens-python", // .py    — N1
      "mzizi-tokens-arkts", // .ets   — N1
    ]) {
      const source = readComponentSource(name)
      expect(source, `${name} must resolve on disk, not via a database fallback`).not.toBeNull()
      expect(source!.length).toBeGreaterThan(0)
    }
  })

  it("indexes every non-hidden file in the registry tree", () => {
    const indexed = new Set(componentsOnDisk())
    const root = join(process.cwd(), "components/registry")

    const missing: string[] = []
    for (const dir of readdirSync(root, { withFileTypes: true })) {
      if (!dir.isDirectory()) continue
      for (const entry of readdirSync(join(root, dir.name))) {
        if (entry.startsWith(".")) continue
        // A raster brand asset is listed, not served: it waits on a vector master
        // (validate-registry warns that it is not installable). Asserted below.
        if (dir.name === "assets" && /\.(png|jpe?g|gif|webp|avif)$/i.test(entry)) continue
        // Built from Rust, and installed beside the part that imports it (lib/astro.ts).
        if (dir.name === "assets" && entry.endsWith(".wasm")) continue
        const name = entry.replace(/\.[^.]+$/, "")
        if (!indexed.has(name)) missing.push(`${dir.name}/${entry}`)
      }
    }

    // Anything here is a file the routes cannot serve, which after the database
    // drop means a 404 for a component the registry still advertises.
    expect(missing).toEqual([])
    expect(indexed.size).toBeGreaterThan(500)
    expect(REGISTRY_FILES.some((f) => f.startsWith("assets/") && f.endsWith(".png"))).toBe(true)
  })
})
