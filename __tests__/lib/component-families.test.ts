import { describe, expect, it } from "vitest"
import { componentCatalog } from "@/lib/component-catalog"
import { componentFamilies, componentGroups, familyOf, upcomingComponents } from "@/lib/component-families"
import { readComponents } from "@/lib/registry"

const names = readComponents().map((item) => item.name)
const listed = componentFamilies.flatMap((family) => family.components)

describe("component families", () => {
  it("gives every registry item a family", () => {
    const missing = names.filter((name) => familyOf(name) === null)
    expect(missing, "add each name to one family in lib/component-families.json").toEqual([])
  })

  it("gives no item two families, and lists nothing the registry does not have", () => {
    const twice = listed.filter((name, i) => listed.indexOf(name) !== i)
    expect(twice, "each name belongs in one family only").toEqual([])
    const known = new Set(names)
    const gone = listed.filter((name) => !known.has(name))
    expect(gone, "remove or rename these in lib/component-families.json").toEqual([])
  })

  it("knows the family of a name that is on its way, and lists it once", () => {
    const ids = new Set(componentFamilies.map((family) => family.id))
    const listedNames = new Set(listed)
    for (const [name, family] of Object.entries(upcomingComponents)) {
      expect(ids.has(family), `${name}: no family is called ${family}`).toBe(true)
      expect(listedNames.has(name), `${name} is in a family now, so take it out of upcoming`).toBe(false)
      expect(familyOf(name)).toBe(family)
    }
  })

  it("gives every item a node, beside its family", () => {
    const without = componentCatalog().filter((row) => row.node === null)
    expect(without.map((row) => row.name)).toEqual([])
  })

  it("keeps the families grouped in catalogue order, and the names alphabetical", () => {
    const order = componentGroups.map((group) => group.id)
    const seen = componentFamilies.map((family) => order.indexOf(family.group))
    expect(seen).not.toContain(-1)
    expect(seen).toEqual([...seen].sort((a, b) => a - b))
    for (const family of componentFamilies) {
      expect(family.components.length, family.id).toBeGreaterThan(0)
      expect(family.components, family.id).toEqual([...family.components].sort())
    }
  })

  it("finds the parts of one job across nodes", () => {
    const commerce = componentCatalog({ family: "commerce" })
    expect(new Set(commerce.map((row) => row.node))).toEqual(new Set([2, 3, 6]))
    expect(commerce.map((row) => row.name)).toEqual(
      expect.arrayContaining(["split-bill", "mzizi-payment-summary", "checkout-page"])
    )
    expect(componentCatalog({ family: "commerce", node: 3 }).every((row) => row.node === 3)).toBe(true)
  })
})
