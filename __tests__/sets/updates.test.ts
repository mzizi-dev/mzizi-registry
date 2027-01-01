// What `mz update` reads (components/registry/n1-tokens/mzizi-updates.json, scripts/generate-updates.mjs).
import { createHash } from "node:crypto"
import { readdirSync, readFileSync } from "node:fs"
import { join } from "node:path"
import { describe, expect, test } from "vitest"
import { readComponent } from "@/lib/registry"

const DIR = "components/registry"
const data = JSON.parse(readFileSync(join(DIR, "n1-tokens/mzizi-updates.json"), "utf8")) as {
  past: Record<string, string[]>
  tokens: Record<string, Record<string, { now: string; was: string[] }>>
  retired: Record<string, string>
  banned: { id: string; pattern: string; why: string; instead: string }[]
  renames: Record<string, string>
}
const parts = (readdirSync(DIR, { recursive: true }) as string[]).filter((f) => /\.(tsx|astro|css)$/.test(f))

describe("what mz update reads", () => {
  test("Mzizi's own parts break none of the rules it holds an app to", () => {
    for (const { id, pattern } of data.banned) {
      const rule = new RegExp(pattern)
      const broken = parts.flatMap((f) =>
        readFileSync(join(DIR, f), "utf8")
          .split("\n")
          .flatMap((l, i) => (!/^\s*(\*|\/\/|\/\*)/.test(l) && rule.test(l) ? [`${f}:${i + 1}`] : []))
      )
      expect(broken, id).toEqual([])
    }
  })

  test("each rule says what is wrong and what to use, in a pattern Rust can run", () => {
    for (const b of data.banned) {
      expect(b.why && b.instead).toBeTruthy()
      expect(b.pattern).not.toMatch(/\(\?[=!<]/)
    }
    const side = new RegExp(data.banned.find((b) => b.id === "side-edge")!.pattern)
    for (const bad of ['"border-l-4 border-malachite"', "border-left: 3px solid red", "borderLeftColor: x"])
      expect(side.test(bad), bad).toBe(true)
    for (const fine of ['"border-l border-border"', "border-left: 1px solid", '"border-b-2"'])
      expect(side.test(fine), fine).toBe(false)
  })

  test("a file's fingerprint ignores what a formatter changes", () => {
    // mzizi-cli `src/add/lock.rs` has the same pair.
    const text = "export const a = ('x');\n"
    const print = createHash("sha256").update(text.replace(/[\s;,()'"`]/g, "")).digest("hex").slice(0, 16)
    expect(print).toBe("0d3d9996593600ff")
    for (const prints of Object.values(data.past)) for (const p of prints) expect(p).toMatch(/^[0-9a-f]{16}$/)
  })

  test("a token's value now is never one of its old ones, and a gone name points at one that exists", () => {
    const names = new Set(Object.values(data.tokens).flatMap(Object.keys))
    for (const theme of Object.values(data.tokens))
      for (const [name, t] of Object.entries(theme)) expect(t.was, name).not.toContain(t.now)
    for (const [gone, now] of Object.entries(data.retired)) {
      expect(names.has(gone), gone).toBe(false)
      expect(names.has(now), now).toBe(true)
    }
  })

  test("an old name points at a part that is here", () => {
    for (const now of new Set(Object.values(data.renames))) expect(readComponent(now), now).not.toBeNull()
  })
})
