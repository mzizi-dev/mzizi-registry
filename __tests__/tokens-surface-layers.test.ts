/**
 * Every layer can be told from the one it stands on (#943).
 *
 * In dark, a card used to take `surface`, 1.04:1 from the page, and a quiet button, a field and a
 * menu took the card's own colour. This reads the COMMITTED stylesheets, resolves the aliases as a
 * browser would, and holds each pair that touches at `LAYER_STEP`, in both themes.
 */
import { describe, expect, it } from "vitest"
import { readFileSync } from "node:fs"
import { join } from "node:path"
import { BODY, LAYER_STEP, NON_BODY, WCAG_BODY, WCAG_NON_BODY, WCAG_UI } from "@/lib/tokens/roles.source"
import { apca, wcag } from "../scripts/render-globals-css"

const CSS = readFileSync(join(process.cwd(), "components/registry/n1-tokens/mzizi-tokens-globals.css"), "utf8")
const BLOCKS = {
  light: CSS.slice(CSS.indexOf(":root {"), CSS.indexOf("/* ════ DARK")),
  dark: CSS.slice(CSS.indexOf("/* ════ DARK"), CSS.indexOf("BRAND BLOCKS")),
} as const

function paint(name: string, mode: keyof typeof BLOCKS): string {
  const value = new RegExp(`^\\s*--${name}:\\s*([^;]+);`, "m").exec(BLOCKS[mode])?.[1]?.trim()
  if (!value) throw new Error(`--${name} has no ${mode} value`)
  const alias = /^var\(\s*--([\w-]+)\s*\)$/.exec(value)
  return alias ? paint(alias[1]!, mode) : value
}

/** What stands on what: the upper layer, then the one under it. */
const PAIRS: [string, string][] = [
  ["card", "background"],
  ["sidebar", "background"],
  ["popover", "background"],
  ["popover", "card"],
  ["overlay", "background"],
  ["secondary", "background"],
  ["secondary", "card"],
  ["sidebar-accent", "sidebar"],
  ["status-neutral-container", "card"],
  ["muted", "card"],
  ["muted", "sidebar"],
  ["input", "card"],
  ["border", "card"],
]
/**
 * Pairs something else tells apart in light. A white field on a white card has its 3:1 edge. A menu
 * opens over a card, a step away; over the bare page its fill is 1.05:1, and there its shadow, which
 * shows in light, marks it. A darker fill would take its quieter text under the floor.
 */
const NOT_BY_FILL: Record<string, "light" | "dark"> = { "input on card": "light", "popover on background": "light" }

/** A quiet button's fill against what it lies on: further than a layer's step, so it never reads as the card. */
const QUIET_BUTTON_STEP = 1.25

describe("neighbouring layers can be told apart", () => {
  for (const mode of ["light", "dark"] as const) {
    it.each(PAIRS)(`${mode}: %s on %s`, (upper, under) => {
      if (NOT_BY_FILL[`${upper} on ${under}`] === mode) return
      expect(wcag(paint(upper, mode), paint(under, mode))).toBeGreaterThanOrEqual(upper === "secondary" ? QUIET_BUTTON_STEP : LAYER_STEP)
    })

    it(`${mode}: a control's edge is 3:1 on every layer it stands on`, () => {
      for (const on of ["background", "card", "popover", "overlay", "secondary", "input"])
        expect(wcag(paint("border-control", mode), paint(on, mode)), on).toBeGreaterThanOrEqual(WCAG_UI)
    })
  }

  it.each(["light", "dark"] as const)("%s: a card in a card steps up by itself, two deep, and a quiet button shows on it", (mode) => {
    const rule = CSS.slice(CSS.indexOf("LAYERS: which surface"), CSS.indexOf("* DEVICE SETTINGS"))
    const share = (name: string) => Number(new RegExp(`--${name}: color-mix\\(\\s*in oklab,\\s*var\\(--foreground\\) (\\d+)%`).exec(rule)![1]) / 100
    const hex = (c: string) => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16))
    const over = (a: number, under: string) =>
      "#" + hex(paint("foreground", mode)).map((c, i) => Math.round(c * a + hex(under)[i]! * (1 - a)).toString(16).padStart(2, "0")).join("")
    for (const from of mode === "dark" ? ["card", "popover", "overlay"] : ["card", "popover"]) {
      const under = paint(from, mode)
      const [first, second] = [over(share(`${from}-1`), under), over(share(`${from}-2`), under)]
      expect(wcag(first, under), from).toBeGreaterThanOrEqual(LAYER_STEP)
      expect(wcag(second, first), from).toBeGreaterThanOrEqual(LAYER_STEP)
      // a quiet button and a control's edge, on the layer itself and on a card one and two deep in it
      for (const [deep, on] of [under, first, second].entries()) {
        const base = from === "card" && deep === 0
        const fill = base ? paint("secondary", mode) : over(share("secondary"), on)
        const edge = base ? paint("border-control", mode) : over(share("border-control"), on)
        const where = `${from}, ${deep} deep`
        expect(wcag(fill, on), `quiet button on ${where}`).toBeGreaterThanOrEqual(QUIET_BUTTON_STEP)
        expect(wcag(edge, on), `control edge on ${where}`).toBeGreaterThanOrEqual(WCAG_UI)
        expect(wcag(paint("secondary-foreground", mode), fill), `its label on ${where}`).toBeGreaterThanOrEqual(WCAG_NON_BODY)
      }
      expect(wcag(paint("text-primary", mode), second), from).toBeGreaterThanOrEqual(WCAG_BODY)
      if (from !== "popover") expect(wcag(paint("text-secondary", mode), first), from).toBeGreaterThanOrEqual(WCAG_BODY)
    }
  })

  it.each(["light", "dark"] as const)("%s: text holds its floor on every layer it stands on", (mode) => {
    for (const on of mode === "dark" ? ["background", "card", "overlay", "popover", "muted"] : ["background", "card", "popover", "muted"]) {
      for (const text of ["text-primary", "text-secondary"]) {
        expect(Math.abs(apca(paint(text, mode), paint(on, mode))), `${text} on ${on}`).toBeGreaterThanOrEqual(BODY)
        expect(wcag(paint(text, mode), paint(on, mode)), `${text} on ${on}`).toBeGreaterThanOrEqual(WCAG_BODY)
      }
      expect(Math.abs(apca(paint("text-tertiary", mode), paint(on, mode))), on).toBeGreaterThanOrEqual(NON_BODY)
      expect(wcag(paint("text-tertiary", mode), paint(on, mode)), on).toBeGreaterThanOrEqual(WCAG_NON_BODY)
    }
  })
})
