import { existsSync, readdirSync, readFileSync } from "fs"
import { join } from "path"
import { describe, expect, it } from "vitest"
import { CONTRAST_FLAGS, buildTokens } from "../scripts/generate-design-system"
import { brandMeta } from "../lib/tokens/brand.source"
import { heritageColors, minerals } from "../lib/tokens/palette.source"

const ROOT = process.cwd()
const tokens = buildTokens(
  readFileSync(join(ROOT, "styles/globals.css"), "utf8"),
  readFileSync(join(ROOT, "components/registry/n1-tokens/mzizi-tokens-globals.css"), "utf8"),
)
const byName = new Map(tokens.color.tokens.map((t) => [t.name, t.value]))

function luminance(hex: string): number {
  const [r, g, b] = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255)
  const f = (c: number) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4)
  return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b)
}
function ratio(a: string, b: string): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x)
  return (hi + 0.05) / (lo + 0.05)
}

describe("design-system/tokens.json", () => {
  it("names exactly the raw mineral and heritage colours that miss 4.5:1 on card", () => {
    const failing = [...minerals, ...heritageColors]
      .map((c) => c.name)
      .filter((name) =>
        (["light", "dark"] as const).some(
          (theme) => ratio(byName.get(name)![theme], byName.get("card")![theme]) < 4.5,
        ),
      )
      .sort()
    expect(failing).toEqual(Object.keys(CONTRAST_FLAGS).sort())
  })

  it("keeps every mineral's on-container text at 7:1 or more on its container", () => {
    for (const m of minerals) {
      for (const theme of ["light", "dark"] as const) {
        const text = byName.get(`${m.name}-on-container`)![theme]
        const ground = byName.get(`${m.name}-container`)![theme]
        expect(ratio(text, ground), `${m.name} ${theme}`).toBeGreaterThanOrEqual(7)
      }
    }
  })

  it("resolves every colour alias to a token that exists", () => {
    for (const t of tokens.color.tokens) {
      for (const v of Object.values(t.value)) {
        const alias = /^\{(.+)\}$/.exec(v)
        if (alias) expect(byName.has(alias[1]), `${t.name} -> ${alias[1]}`).toBe(true)
      }
    }
  })

  it("ships a light and a dark version of every brand mark in components/registry/assets/", () => {
    for (const mark of ["mzizi-mark", "bundu-mark", "nyuchi-bee", "mukoko-mark"]) {
      for (const theme of ["light", "dark"]) {
        const path = join(ROOT, `components/registry/assets/${mark}-${theme}.png`)
        expect(existsSync(path), `${mark}-${theme}`).toBe(true)
      }
    }
  })

  it("draws the mzizi mark in hematite, mzizi's ecosystem mineral, never gold", () => {
    for (const theme of ["light", "dark"] as const) {
      const svg = readFileSync(join(ROOT, `components/registry/assets/mzizi-mark-${theme}.svg`), "utf8")
      expect(svg).toContain(byName.get("hematite")![theme])
      expect(svg).not.toContain(byName.get("gold")![theme])
    }
  })

  it("gives control heights as the button spec draws them on touch", () => {
    const button = brandMeta.componentSpecs.find((s) => s.name === "button")!.heights as Record<string, number>
    const size = new Map(tokens.size.tokens.map((t) => [t.name, t.value]))
    for (const [name, key] of [["size-control", "default"], ["size-control-sm", "sm"], ["size-control-lg", "lg"], ["size-control-xl", "xl"]])
      expect(size.get(name), name).toBe(`${button[key]}px`)
  })

  it("gives every heading its website size, on the Bundu Order, as the README states it", () => {
    const onOrder = (n: number) => n % 3 === 0 || n % 7 === 0 || [2, 5, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53].includes(n)
    const styles = tokens.type.groups.find((g) => g.name === "Website headings")!.styles
    expect(styles.map((s) => s.name)).toEqual(
      ["display", "display-small", "h1", "h2", "h3", "h4", "h5", "h6"].map((n) => `site-${n}`),
    )
    const readme = readFileSync(join(ROOT, "design-system/README.md"), "utf8")
    for (const s of styles) {
      const phone = parseInt(s.fontSize)
      const tablet = Number(/(\d+)px on a tablet/.exec(s.usage)?.[1] ?? phone)
      expect(tablet, s.name).toBeGreaterThanOrEqual(phone)
      expect([phone, tablet].every(onOrder), `${s.name} ${phone}/${tablet}`).toBe(true)
      expect(readme).toContain(`\`${s.name}\` ${phone === tablet ? phone : `${phone} / ${tablet}`}`)
    }
  })

  it("uses each token name once outside the type styles", () => {
    const names = [tokens.color, tokens.spacing, tokens.radius, tokens.size, tokens.shadow, tokens.aspect].flatMap((f) =>
      f.tokens.map((t) => t.name),
    )
    expect(names.length).toBe(new Set(names).size)
  })

  it("draws the renditions at the shipped control heights, touch and desktop", () => {
    const css = readFileSync(join(ROOT, "design-system/components/bundle.css"), "utf8")
    for (const [variable, token] of [["control", "size-control"], ["control-sm", "size-control-sm"], ["control-lg", "size-control-lg"], ["field", "size-field"]]) {
      const usage = tokens.size.tokens.find((t) => t.name === token)!.usage
      const [, touch, desktop] = /(\d+)px on touch, (\d+)px on a desktop/.exec(usage)!
      expect(css).toContain(`--mz-${variable}: var(--${token}, ${touch}px);`)
      expect(css.split(`--mz-${variable}: ${desktop}px;`).length - 1, `${variable} desktop`).toBe(2)
    }
  })

  it("ties every component rendition to a registry source file that exists", () => {
    const dir = join(ROOT, "design-system/components")
    for (const comp of readdirSync(dir, { withFileTypes: true })) {
      if (!comp.isDirectory() || comp.name === "Cover") continue
      const readme = readFileSync(join(dir, comp.name, "README.md"), "utf8")
      const source = /Hand-written from `(components\/registry\/[^`]+)`/.exec(readme)?.[1]
      expect(source, `${comp.name}/README.md names no source`).toBeDefined()
      expect(existsSync(join(ROOT, source!)), `${comp.name} -> ${source}`).toBe(true)
    }
  })

  it("keeps the design-system index's title and mzizi mark records", () => {
    const index = JSON.parse(readFileSync(join(ROOT, "design-system/design-system.json"), "utf8"))
    expect(index.title).toBe("Mzizi")
    expect(index.createdOnFiles ?? index.convertedFrom).toBeDefined()
    expect(Object.keys(index.assetGroups.Logos.files)).toContain("mzizi-mark-light.svg")
  })
})
