/**
 * The calm rules (#968): every part draws its edge, its hover and its shadow the same way, so two
 * screens from the same registry feel like one. In both themes:
 *
 *   - a card at rest has one thin edge all round, `--border`, with at most a hint of lift; or no edge
 *     and a slight lift; or, asked for by name, a palette colour on the whole edge;
 *   - a row or a quiet button under a pointer takes a tint of the text colour, never `--muted`,
 *     which in dark is under the page (a part with a fill of its own takes `--secondary`);
 *   - a card under a pointer gets a stronger edge. Nothing lifts or zooms;
 *   - a shadow is an `--elevation-*` token, never made from `--foreground` (in dark it would glow);
 *   - no side edge, coloured or not: the colour is a dot, an icon or a tint, with words;
 *   - an icon is one of Mzizi's own (`@/lib/icons`), never an emoji or a typed mark.
 *
 * `.mz` files are left out: the language's own build writes them.
 */
import { readFileSync, readdirSync } from "node:fs"
import { join } from "node:path"
import { describe, expect, it } from "vitest"
import { LAYER_STEP } from "@/lib/tokens/roles.source"
import { wcag } from "../scripts/render-globals-css"

const ROOT = process.cwd()
const REGISTRY = join(ROOT, "components/registry")
const PATTERN = join(ROOT, "styles/pattern")
const PARTS = (readdirSync(REGISTRY, { recursive: true }) as string[]).filter((f) => /\.(tsx|astro|rs)$/.test(f))
const SHEETS = readdirSync(PATTERN).filter((f) => f.endsWith(".css"))

/** The lines of code that match, as `file:line`. Comments do not count. */
function hits(dir: string, files: string[], bad: (line: string) => boolean): string[] {
  return files.flatMap((f) =>
    readFileSync(join(dir, f), "utf8")
      .split("\n")
      .flatMap((l, i) => (!/^\s*(\*|\/\/|\/\*)/.test(l) && bad(l) ? [`${f}:${i + 1}`] : [])),
  )
}
const parts = (bad: (line: string) => boolean) => hits(REGISTRY, PARTS, bad)
const sheets = (bad: (line: string) => boolean) => hits(PATTERN, SHEETS, bad)

/** A menu or a panel that floats keeps the stronger edge: its fill can be a step from nothing. */
const FLOATS = /bg-popover|(?<![\w:-])shadow-(?:md|lg|xl|2xl|\[)/

describe("calm surfaces", () => {
  it("a card at rest has the one edge, --border", () => {
    expect(parts((l) => /(?<![\w:-])ring-foreground\/(?:5|10)(?!\d)/.test(l) && !FLOATS.test(l))).toEqual([])
  })
  it("the card offers its three edges by name, the same in React and Astro", () => {
    for (const ext of ["tsx", "astro"]) {
      const card = readFileSync(join(REGISTRY, `n2-primitives/card.${ext}`), "utf8")
      expect(card).toContain("ring-1 ring-border shadow-xs")
      expect(card).toContain("shadow-md dark:bg-overlay")
      expect(card.match(/\[--card-tone:var\(--[\w-]+\)\]/g)).toHaveLength(21)
    }
  })
  it("nothing is --muted under a pointer", () => {
    expect(parts((l) => /hover:bg-muted/.test(l))).toEqual([])
    expect(sheets((l) => /hover[^{]*\{[^}]*background-color: var\(--muted\)/.test(l))).toEqual([])
  })
  it("a button is not a hole in a dark card", () => {
    const holes = PARTS.filter((f) => f.endsWith(".tsx")).flatMap((f) =>
      [...readFileSync(join(REGISTRY, f), "utf8").matchAll(/<button\b[^]*?\n?\s*>/g)]
        .filter(([tag]) => tag.split("\n").some((l) => /(?<![\w:/-])bg-muted(?![\w/-])/.test(l) && !l.includes("cursor-not-allowed")))
        .map(() => f),
    )
    expect(holes).toEqual([])
  })
  it("nothing lifts or zooms under a pointer", () => {
    expect(parts((l) => /hover(?:\/[\w-]+)?:(?:scale-|shadow-(?:sm|md|lg|xl|2xl)|-translate-y)/.test(l))).toEqual([])
  })
  /**
   * The owner's ban (2027-01-01): "the left border colour on cards and all of that is incorrect styling".
   * Any side edge thicker than a hairline, coloured or not, drawn as a border, a pseudo-element or an inset
   * shadow. The mineral strip is the page's own edge, not a card's, and it is not drawn this way.
   */
  it("nothing has a side edge: no card, alert, quote, row or current menu item", () => {
    const bar =
      /(?<![\w-])border-[lrse]-(?:[2-9]|\[(?:var|#|[2-9]))|border(?:Left|InlineStart)Color|(?:before|after):w-(?:0\.5|1|\[[2-6]px\])[^"]*(?<!hover:)(?:before|after):bg-|inset -?[2-9]px 0 0|border-(?:left|inline-start):\s*(?:0?\.[1-9]\d*rem|[2-9]px|var\(--space)/
    expect(parts((l) => bar.test(l))).toEqual([])
    expect(sheets((l) => bar.test(l))).toEqual([])
    expect(hits(REGISTRY, ["n2-primitives/markdown-parse.ts"], (l) => bar.test(l))).toEqual([])
  })
  it("a shared stylesheet takes its shadows from the tokens", () => {
    const drop = /box-shadow:\s*(?!none|inset|var\()[^;]*(?:rgb|color-mix|#)/
    const ring = /box-shadow:\s*0 0 0 /
    expect(SHEETS.filter((f) => f !== "tokens.css").flatMap((f) => hits(PATTERN, [f], (l) => drop.test(l) && !ring.test(l)))).toEqual([])
  })
})

describe("the hover tint shows on every layer", () => {
  const css = readFileSync(join(REGISTRY, "n1-tokens/mzizi-tokens-globals.css"), "utf8")
  const themes = {
    light: css.slice(css.indexOf(":root {"), css.indexOf("/* ════ DARK")),
    dark: css.slice(css.indexOf("/* ════ DARK"), css.indexOf("BRAND BLOCKS")),
  }
  const paint = (name: string, theme: string): string => {
    const value = new RegExp(`^\\s*--${name}:\\s*([^;]+);`, "m").exec(theme)![1]!.trim()
    const alias = /^var\(\s*--([\w-]+)\s*\)$/.exec(value)
    return alias ? paint(alias[1]!, theme) : value
  }
  const rgb = (hex: string) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16))
  const over = (fg: string, bg: string, a: number) =>
    "#" + rgb(fg).map((c, i) => Math.round(c * a + rgb(bg)[i]! * (1 - a)).toString(16).padStart(2, "0")).join("")

  for (const mode of ["light", "dark"] as const)
    it.each(["background", "card", "popover"])(`${mode}: on %s`, (layer) => {
      const bg = paint(layer, themes[mode])
      expect(wcag(over(paint("foreground", themes[mode]), bg, 0.06), bg)).toBeGreaterThanOrEqual(LAYER_STEP)
    })
})
