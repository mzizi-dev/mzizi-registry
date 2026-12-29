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
  ["input", "card"],
  ["border", "card"],
]
/** Pairs a hairline or a 3:1 edge tells apart, because the two fills are the same step or near it. */
const BY_EDGE: Record<string, "light" | "dark"> = { "input on card": "light" }

describe("neighbouring layers can be told apart", () => {
  for (const mode of ["light", "dark"] as const) {
    it.each(PAIRS)(`${mode}: %s on %s`, (upper, under) => {
      if (BY_EDGE[`${upper} on ${under}`] === mode) {
        expect(wcag(paint("border-control", mode), paint(under, mode))).toBeGreaterThanOrEqual(WCAG_UI)
        return
      }
      expect(wcag(paint(upper, mode), paint(under, mode))).toBeGreaterThanOrEqual(LAYER_STEP)
    })

    it(`${mode}: a control's edge is 3:1 on every layer it stands on`, () => {
      for (const on of ["background", "card", "popover", "overlay", "secondary", "input"])
        expect(wcag(paint("border-control", mode), paint(on, mode)), on).toBeGreaterThanOrEqual(WCAG_UI)
    })
  }

  it.each(["light", "dark"] as const)("%s: text holds its floor on the page, a card, a dialog and a menu", (mode) => {
    for (const on of ["background", "card", "overlay", "popover"]) {
      for (const text of ["text-primary", "text-secondary"]) {
        // In light, secondary text on a menu is non-body: an address, a hint, a shortcut (see `textRamp`).
        const nonBody = mode === "light" && text === "text-secondary" && (on === "popover" || on === "overlay")
        expect(Math.abs(apca(paint(text, mode), paint(on, mode))), `${text} on ${on}`).toBeGreaterThanOrEqual(nonBody ? NON_BODY : BODY)
        expect(wcag(paint(text, mode), paint(on, mode)), `${text} on ${on}`).toBeGreaterThanOrEqual(nonBody ? WCAG_NON_BODY : WCAG_BODY)
      }
      expect(Math.abs(apca(paint("text-tertiary", mode), paint(on, mode))), on).toBeGreaterThanOrEqual(NON_BODY)
      expect(wcag(paint("text-tertiary", mode), paint(on, mode)), on).toBeGreaterThanOrEqual(WCAG_NON_BODY)
    }
  })
})
