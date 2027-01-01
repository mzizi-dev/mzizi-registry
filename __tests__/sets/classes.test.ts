// The styles `mz add` brings to an app without Tailwind (scripts/generate-classes.mjs).
import { readFileSync } from "node:fs"
import { describe, expect, test } from "vitest"
import setsJson from "@/lib/sets.json"
import { readComponentSource } from "@/lib/registry-source"

const data = JSON.parse(readFileSync("components/registry/n1-tokens/mzizi-classes.json", "utf8")) as {
  reset: string
  values: Record<string, string>
  properties: Record<string, string>
  keyframes: Record<string, string>
  rules: [string, string][]
}
const rules = new Map(data.rules)
const { $comment: _, ...sets } = setsJson

describe("the classes an app without Tailwind gets", () => {
  test("every plain utility in a set's parts has a rule", () => {
    const missing = Object.values(sets).flatMap((s) =>
      s.parts.flatMap((p) =>
        [...(readComponentSource(p) ?? "").matchAll(/className="([^"]+)"/g)]
          .flatMap(([, c]) => (c ?? "").split(/\s+/))
          .filter((c) => /^(?:flex|grid|hidden|(?:p|m|gap|text|bg|rounded|size|w|h)[xytrbl]?-[\w./-]+)$/.test(c) && !rules.has(c))
          .map((c) => `${p}: ${c}`)
      )
    )
    expect(missing).toEqual([])
  })

  test("a class that holds a quote has its rule too", () => {
    const quoted = Object.values(sets).flatMap((s) =>
      s.parts.flatMap((p) => [...(readComponentSource(p) ?? "").matchAll(/(?<=["\s])\[&[^\s"]*'[^\s"]*:[a-z][\w[\]-]*(?=["\s])/g)].map(([c]) => c))
    )
    expect(quoted.length).toBeGreaterThan(0)
    expect(quoted.filter((c) => !rules.has(c))).toEqual([])
  })

  test("a rule reads only values the app has: the values sheet, or what comes with the rule", () => {
    const sheet = readFileSync("styles/pattern/tokens.css", "utf8")
    const known = new Set([...sheet.matchAll(/(--[\w-]+)\s*:/g)].map((m) => m[1]))
    const lost = new Set(
      [...data.rules.map(([, css]) => css), ...Object.values(data.values)]
        .flatMap((css) => [...css.matchAll(/var\(\s*(--[\w-]+)\s*\)/g)].map((m) => m[1] ?? ""))
        .filter((n) => !known.has(n) && !(n in data.values) && !(n in data.properties) && !n.startsWith("--tw"))
    )
    const RUN_TIME = /^--(?:radix-|color-bg$|card-|sidebar-width|skeleton-width|cell-|accordion-|gap$|anchor-|available-|transform-origin$)/
    expect([...lost].filter((n) => !RUN_TIME.test(n)).sort()).toEqual([])
  })

  test("the reset reaches only Mzizi's parts and weighs nothing", () => {
    const selectors = [...data.reset.matchAll(/(?:^|\})([^{}]+)\{/g)].map((m) => m[1] ?? "")
    expect(selectors.length).toBeGreaterThan(5)
    for (let rest of selectors) {
      // Take out brackets from the inside, until only the outer `:where` of each selector is left.
      while (/\([^()]*\)/.test(rest)) rest = rest.replace(/\([^()]*\)/g, "")
      for (const s of rest.split(",")) expect(s.trim()).toMatch(/^:where(?:::?(?:before|after))?$/)
    }
    expect(data.reset).not.toMatch(/(?:^|[},])\s*(?:\*|html|body|a|button)\s*[,{]/)
  })
})
