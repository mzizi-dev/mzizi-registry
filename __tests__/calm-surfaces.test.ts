/**
 * The calm rules (#968): every part draws its edge, its hover and its shadow the same way, so two
 * screens from the same registry feel like one. In both themes:
 *
 *   - a card at rest has one edge, `--border`, and no shadow;
 *   - a row or a quiet button under a pointer takes a tint of the text colour, never `--muted`,
 *     which in dark is under the page (a part with a fill of its own takes `--secondary`);
 *   - a card under a pointer gets a stronger edge. Nothing lifts or zooms;
 *   - a shadow is an `--elevation-*` token, never made from `--foreground` (in dark it would glow);
 *   - no coloured left edge: the colour is a dot, an icon or a tint, with words;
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
  it("nothing is --muted under a pointer", () => {
    expect(parts((l) => /hover:bg-muted/.test(l))).toEqual([])
    expect(sheets((l) => /hover[^{]*\{[^}]*background-color: var\(--muted\)/.test(l))).toEqual([])
  })
  it("nothing lifts or zooms under a pointer", () => {
    expect(parts((l) => /hover(?:\/[\w-]+)?:(?:scale-|shadow-(?:sm|md|lg|xl|2xl)|-translate-y)/.test(l))).toEqual([])
  })
  it("no part has a coloured left edge", () => {
    const coloured = /border-l-\[(?:var|#)|borderLeftColor|inset [23]px 0 0 var\(/
    expect(parts((l) => coloured.test(l))).toEqual([])
    expect(sheets((l) => coloured.test(l))).toEqual([])
  })
  it("no part draws an icon with an emoji or a typed mark", () => {
    // Emoji, dingbats, arrows, the technical and geometric marks, and a × that stands alone.
    const mark = /[\u2190-\u21FF\u231A-\u23FF\u25A0-\u27BF\u2B00-\u2BFF\u{1F300}-\u{1FAFF}]|>\s*×|^\s*×\s*$|["']×["']/gu
    // Where the character is the content: a key's own name, "from → to", the emoji a person reacts with.
    const CONTENT: Record<string, string> = {
      "n2-primitives/command-center.tsx": "↑↓↵",
      "n7-shell/mzizi-command-palette.tsx": "↑↓↵",
      "n7-shell/app-command-palette.tsx": "↑↓",
      "n7-shell/app-command-palette.astro": "↑↓",
      "n2-primitives/exchange-rate.tsx": "→",
      "n2-primitives/stop-card.tsx": "→",
      "n2-primitives/verification-review-card.tsx": "→",
      "n3-brand/mzizi-commute-card.tsx": "→",
      "n3-brand/mzizi-lesson-card.tsx": "→",
      "n3-brand/mzizi-phrase-card.tsx": "→",
      "n3-brand/mzizi-route-planner.tsx": "→",
      "n4-safety/ai-safety.tsx": "→",
      "n7-shell/mzizi-mini-app-runtime.tsx": "→",
      "n8-assurance/mzizi-a11y-audit.rs": "→",
      "n8-assurance/mzizi-incident-manager.rs": "→",
      "n2-primitives/markdown-renderer.rs": "◦", // a bullet it reads
      "n2-primitives/reaction-picker.tsx": "👍❤😂😮😢🎉🔥👏",
      // Not content: `mzizi-brand` has no icon set to draw from yet (`site_icon` is in `mzizi-roots`).
      "n3-brand/mzizi-alert-banner.rs": "👁⚠🚨✕⚡",
    }
    // The header of a file ticks off its checks with ✅, so a whole block comment is left out here.
    const block = /(?<=^|[\s{])\/\*[\s\S]*?\*\//g
    const drawn = PARTS.flatMap((f) =>
      readFileSync(join(REGISTRY, f), "utf8")
        .replace(block, (c) => c.replace(/[^\n]/g, ""))
        .split("\n")
        .flatMap((l, i) => {
          const marks = /^\s*\/\//.test(l) ? [] : (l.match(mark) ?? [])
          return marks.some((m) => !(CONTENT[f] ?? "").includes(m)) ? [`${f}:${i + 1}`] : []
        }),
    )
    expect(drawn).toEqual([])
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
