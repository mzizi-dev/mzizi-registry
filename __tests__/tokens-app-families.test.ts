// App families (owner decision, 2027-01-01, mzizi-registry#973): apps that do related work
// share one colour and each wears a close shade of it; a supportive app wears the brand
// above it; and shared parts (tasks, projects, chat) wear one colour in every app.
import { readFileSync } from "node:fs"
import { join } from "node:path"
import { describe, expect, it } from "vitest"
import { brandOverrides } from "@/lib/tokens"
import { brandOverrides as registryOverrides } from "@/components/registry/n1-tokens/mzizi-tokens-typescript"
import { appFamilies, ecosystem } from "@/lib/tokens/brand.source"
import { experimentalColors, heritageColors, minerals } from "@/lib/tokens/palette.source"
import { apca, appShades, mixOklab, wcag } from "@/scripts/render-globals-css"

const CSS = readFileSync(join(process.cwd(), "components/registry/n1-tokens/mzizi-tokens-globals.css"), "utf8")
const FAMILIES = [...minerals, ...heritageColors, ...experimentalColors]
const SHADES = appShades(FAMILIES)
const PAGE_DARK = "#0E0D0C"
/** Every declared value of a custom property: light, the media query's dark, `.dark`. */
const values = (name: string) => [...CSS.matchAll(new RegExp(`^\\s*${name}: (#[0-9a-f]{6});`, "gm"))].map((m) => m[1]!)
const blockOf = (brand: string) => CSS.match(new RegExp(`\\[data-brand="${brand}"\\][^{}]*\\{([^}]*)\\}`))?.[1] ?? ""
const primaryOf = (brand: string) => blockOf(brand).match(/--primary:\s*var\((--[a-z-]+)\)/)?.[1] ?? ""

describe("app families", () => {
  it("names a palette family for every app family, and gives each one a lead app that wears it as it is", () => {
    for (const family of appFamilies) {
      expect(FAMILIES.some((f) => f.name === family.mineral), family.name).toBe(true)
      const apps = ecosystem.filter((row) => row.appFamily === family.name)
      expect(apps.length, family.name).toBeGreaterThan(1)
      expect(apps.some((row) => row.mineral === family.mineral && !row.shade), family.name).toBe(true)
    }
  })

  it("gives every app with its own colour a family, and a colour no other app has", () => {
    const own = ecosystem.filter((row) => row.colourFrom === "own")
    for (const row of own) expect(appFamilies.some((f) => f.name === row.appFamily), row.name).toBe(true)
    const worn = own.map((row) => primaryOf(row.name))
    expect(new Set(worn).size).toBe(own.length)
  })

  it("gives a supportive app exactly the colour of the brand above it", () => {
    for (const row of ecosystem.filter((r) => r.colourFrom === "parent")) {
      const parent = ecosystem.find((r) => r.name === row.parent)
      expect(parent, row.name).toBeDefined()
      expect(row.mineral, row.name).toBe(parent!.mineral)
      expect(row.appFamily, row.name).toBeUndefined()
      expect(primaryOf(row.name), row.name).toBe(primaryOf(parent!.name))
    }
  })

  it("gives every row of the app list a colour block", () => {
    for (const row of ecosystem) expect(primaryOf(row.name), row.name).toMatch(/^--/)
  })

  it("holds every app's button label to 4.5:1 in light and 7:1 in dark", () => {
    for (const row of ecosystem) {
      const [light, ...dark] = values(primaryOf(row.name))
      expect(wcag("#FFFFFF", light!), `${row.name} light`).toBeGreaterThanOrEqual(4.5)
      expect(dark.length, row.name).toBeGreaterThan(0)
      for (const hex of dark) expect(wcag(PAGE_DARK, hex), `${row.name} dark`).toBeGreaterThanOrEqual(7)
    }
  })

  // The panel of the hero, in `styles/pattern/mzizi-discover.css`.
  it("keeps the words of a hero readable on every app's tint", () => {
    const sheet = readFileSync(join(process.cwd(), "styles/pattern/mzizi-discover.css"), "utf8")
    const share = (name: string, over: string) => Number(new RegExp(`--${name}: color-mix\\(in oklab, var\\(--primary\\) (\\d+)%, var\\(--${over}\\)\\)`).exec(sheet)![1])
    const [tint, ink] = [share("hero-tint", "card"), share("hero-ink", "foreground")]
    for (const row of ecosystem) {
      const [light, ...dark] = values(primaryOf(row.name))
      for (const [mode, primary] of [["light", light!], ...dark.map((hex) => ["dark", hex])] as ["light" | "dark", string][]) {
        const paint = (role: string) => values(`--${role}`)[mode === "light" ? 0 : 1]!
        const panel = mixOklab(primary, paint("card"), tint)
        const where = `${row.name} ${mode}`
        for (const text of ["text-primary", "text-secondary"]) expect(wcag(paint(text), panel), `${where}: ${text}`).toBeGreaterThanOrEqual(7)
        expect(wcag(mixOklab(primary, paint("text-primary"), ink), panel), `${where}: the line above the name`).toBeGreaterThanOrEqual(4.5)
      }
    }
  })

  it("serves each mixed shade in both themes, readable on the dark page", () => {
    expect(SHADES.map((s) => s.name).sort()).toEqual(ecosystem.filter((r) => r.shade).map((r) => r.name).sort())
    for (const shade of SHADES) {
      const [light, ...dark] = values(`--shade-${shade.name}`)
      expect(light).toBe(shade.light.toLowerCase())
      for (const hex of dark) expect(hex).toBe(shade.dark.toLowerCase())
      expect(Math.abs(apca(shade.dark, PAGE_DARK)), shade.name).toBeGreaterThanOrEqual(75)
    }
  })

  it("keeps both accent tables on the palette", () => {
    for (const row of ecosystem) {
      const accent = (brandOverrides as Record<string, { primary: string; mineral: string; container: string; onContainer: string }>)[row.name]
      if (!accent) continue
      const shade = SHADES.find((s) => s.name === row.name)
      const family = FAMILIES.find((f) => f.name === row.mineral)!
      expect(accent.mineral, row.name).toBe(row.mineral)
      expect(accent.primary.toUpperCase(), row.name).toBe((shade?.dark ?? family.darkHex).toUpperCase())
      expect(wcag(accent.onContainer, accent.container), row.name).toBeGreaterThanOrEqual(7)
      expect((registryOverrides as Record<string, unknown>)[row.name], row.name).toEqual(accent)
    }
  })
})

describe("shared parts", () => {
  it("wear one colour in every app, with a label that clears 7:1", () => {
    const block = CSS.match(/\[data-shared-part\] \{([^}]*)\}/)?.[1] ?? ""
    expect(block).toContain("--primary: var(--shared)")
    expect(block).toContain("--primary-foreground: var(--shared-foreground)")
    // Everything worked out from --primary is said again, or a part would inherit the app's.
    for (const name of ["accent", "brand-accent", "app-accent", "sidebar-primary"]) expect(block, name).toContain(`--${name}: `)
    // After the brand blocks, so an app's own colour never wins inside a shared part.
    expect(CSS.indexOf("[data-shared-part]")).toBeGreaterThan(CSS.lastIndexOf("[data-brand="))
  })
})
