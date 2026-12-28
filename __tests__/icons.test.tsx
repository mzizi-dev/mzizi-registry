/**
 * Mzizi draws its own icons (owner, 2026-12-22: "We need to use our own when ever we can and add any
 * that are missing"). `site-icons.ts` is the one source; `@/lib/icons` exports it to React under the
 * names Lucide uses, and falls back to Lucide for a name outside the set. The fallback is for
 * consumers: these tests keep the registry's own components off it.
 */
import { readFileSync, readdirSync, statSync } from "node:fs"
import { join } from "node:path"
import type { ComponentType } from "react"
import { renderToStaticMarkup } from "react-dom/server"
import * as lucide from "lucide-react"
import { describe, expect, it } from "vitest"
import * as icons from "@/lib/icons"
import { ICON_EXPORTS } from "@/lib/icon-names.source"
import { ICON_PATHS } from "@/components/registry/n2-primitives/site-icons"

const ROOT = join(__dirname, "..")
const REGISTRY = join(ROOT, "components/registry")
const ICONS_MODULE = join(REGISTRY, "n1-tokens/mzizi-icons.tsx")

const ours = icons as unknown as Record<string, ComponentType<Record<string, unknown>>>
const theirs = lucide as unknown as Record<string, unknown>
const owned = new Set(Object.values(ICON_EXPORTS).flat().flatMap((n) => [n, `${n}Icon`]))

function sources(dir = REGISTRY): string[] {
  return readdirSync(dir).flatMap((f) => {
    const p = join(dir, f)
    if (statSync(p).isDirectory()) return sources(p)
    return /\.tsx?$/.test(f) ? [p] : []
  })
}

describe("Mzizi's own icons", () => {
  it("draws every icon a registry component imports", () => {
    const missing: string[] = []
    for (const file of sources().filter((f) => f !== ICONS_MODULE)) {
      const src = readFileSync(file, "utf8")
      for (const m of src.matchAll(/import\s*\{([^}]*)\}\s*from\s*"@\/lib\/icons"/g))
        for (const raw of (m[1] ?? "").split(",")) {
          const name = raw.trim().split(/\s+as\s+/)[0] ?? ""
          if (!name || name.startsWith("type ")) continue
          if (name in theirs && !owned.has(name)) missing.push(`${file.slice(ROOT.length + 1)}: ${name}`)
        }
    }
    expect(missing, "draw these in site-icons.ts and name them in lib/icon-names.source.ts").toEqual([])
  })

  it("is the only module that imports lucide-react", () => {
    const direct = sources().filter(
      (f) => f !== ICONS_MODULE && /from\s*"lucide-react"/.test(readFileSync(f, "utf8"))
    )
    expect(direct.map((f) => f.slice(ROOT.length + 1))).toEqual([])
  })

  it("draws no icon by hand inside a component", () => {
    const allowed = new Map([
      ["mzizi-icons.tsx", "the set itself"],
      ["site-icon.tsx", "draws a glyph of the set by name"],
      ["site-social-icon.tsx", "other companies' marks"],
      ["share-dialog.tsx", "other companies' marks"],
      ["mzizi-footer.tsx", "other companies' marks"],
      ["login-03.tsx", "other companies' marks"],
      ["signup-05.tsx", "other companies' marks"],
      ["react-button.tsx", "the set's arrow-right, kept inline"],
      ["site-cta-button.tsx", "the set's arrow-right, kept inline"],
    ])
    const drawn = sources().filter(
      (f) => !allowed.has(f.split("/").pop()!) && /viewBox="0 0 24 24"/.test(readFileSync(f, "utf8"))
    )
    expect(drawn.map((f) => f.slice(ROOT.length + 1)), "import it from @/lib/icons").toEqual([])
  })

  it("answers every alias Lucide gives a name it owns, so no alias slips back to Lucide", () => {
    const slipped = Object.keys(theirs).filter(
      (alias) =>
        /^[A-Z]/.test(alias) &&
        !alias.startsWith("Lucide") &&
        !owned.has(alias) &&
        [...owned].some((name) => name in theirs && theirs[name] === theirs[alias])
    )
    expect(slipped).toEqual([])
  })

  it.each(Object.entries(ICON_EXPORTS))("%s draws its own path under every name", (glyph, names) => {
    for (const name of names) {
      const Icon = ours[name]
      if (!Icon) throw new Error(`@/lib/icons does not export ${name}`)
      expect(ours[`${name}Icon`]).toBe(Icon)
      const html = renderToStaticMarkup(<Icon />)
      expect(html).toContain(`data-icon="${glyph}"`)
      expect(html).toContain(`<path d="${ICON_PATHS[glyph as keyof typeof ICON_PATHS]}">`)
    }
  })

  it("still reaches Lucide for a name outside the set, and for a Lucide-prefixed name", () => {
    expect(ours.Bluetooth).toBe(theirs.Bluetooth)
    expect(ours.LucideBell).toBe(theirs.LucideBell)
    expect(ours.Bell).not.toBe(theirs.Bell)
  })

  it("takes the props Lucide's icons take", () => {
    const Bell = ours.Bell!
    expect(renderToStaticMarkup(<Bell />)).toContain('aria-hidden="true"')
    const named = renderToStaticMarkup(<Bell aria-label="Alerts" size={17} strokeWidth={2.5} className="size-4" />)
    expect(named).not.toContain("aria-hidden")
    expect(named).toContain('width="17"')
    expect(named).toContain('stroke-width="2.5"')
    expect(named).toContain('class="size-4"')
    expect(renderToStaticMarkup(<Bell size={48} absoluteStrokeWidth />)).toContain('stroke-width="0.875"')
  })
})
