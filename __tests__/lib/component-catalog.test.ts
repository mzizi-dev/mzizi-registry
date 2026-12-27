import { describe, expect, it } from "vitest"
import { componentCatalog, purposes } from "@/lib/component-catalog"
import { readComponents } from "@/lib/registry"
import { NODE_MAP } from "@/lib/node-map.generated"

describe("catalog facets", () => {
  it("keeps one entry per component and every routing assignment", () => {
    const rows = componentCatalog()
    const names = rows.map((row) => row.name)
    expect(names).toEqual(readComponents().map((item) => item.name))
    expect(new Set(names).size).toBe(names.length)
    for (const row of rows) {
      if (NODE_MAP[row.name]) expect(NODE_MAP[row.name]).toBe(`n${row.node}`)
    }
    expect(rows.find((row) => row.name === "mzizi-tokens")?.node).toBe(1)
    expect(names).toContain("mzizi-base")
    for (const group of Object.values(purposes)) {
      for (const name of group) expect(names).toContain(name)
    }
  })

  it("finds one prompt across three sources without multiplying identities", () => {
    for (const source of ["rs", "tsx", "astro"]) {
      const result = componentCatalog({ purpose: "updates", source, contract: "app/update-prompt" })
      expect(result.map((row) => row.name)).toEqual(["mzizi-update-prompt"])
    }
    expect(componentCatalog({ purpose: "updates", node: 3 })).toEqual([])
  })

  it("allows several purposes per item and several nodes per purpose", () => {
    for (const purpose of ["pricing", "events"]) {
      expect(componentCatalog({ purpose, node: 3 }).map((r) => r.name)).toContain("mzizi-rsvp-button")
    }
    expect(componentCatalog({ purpose: "pricing", node: 2, collection: "lib" }).map((r) => r.name)).toContain("money")
    expect(componentCatalog({ purpose: "charts" }).map((r) => r.name)).toContain("chart-area-default")
  })
})
