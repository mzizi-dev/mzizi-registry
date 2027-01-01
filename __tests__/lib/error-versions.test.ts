import { describe, expect, it } from "vitest"

import { componentFamilies } from "@/lib/component-families"
import { handsLoadingTo, versionsHeld, versionsMissing, versionsNeeded } from "@/lib/error-versions"
import { lackingByFamily, readPartSources } from "@/lib/error-versions-registry"
import notes from "@/lib/error-versions.json"

const need = (source: string) => [...versionsNeeded(source)].sort()
const held = (source: string) => [...versionsHeld(source)].sort()

describe("every part has the versions it needs, or is on the list of work left", () => {
  const lacking = lackingByFamily(readPartSources())
  it("lists what is missing, and nothing that is finished", () => {
    // A part that is here and not on the list is new or changed: give it the version it lacks.
    // One that is only on the list is finished: run `pnpm versions:write`.
    expect(lacking, "see docs/error-versions.md").toEqual(notes.lacking)
  })
  it("names real parts, and gives a reason for each exception", () => {
    const known = new Set(componentFamilies.flatMap((family) => family.components))
    for (const name of [...notes.holds, ...Object.keys(notes.needsNo)]) expect(known.has(name), name).toBe(true)
    for (const [name, one] of Object.entries(notes.needsNo as Record<string, { because: string }>))
      expect(one.because.length, name).toBeGreaterThan(20)
  })
})

describe("what a part needs", () => {
  it("is nothing for a part that only draws what it is given", () => {
    expect(need(`export function Badge({ children }: { children: React.ReactNode }) { return <span>{children}</span> }`)).toEqual([])
  })
  it("is an empty version for a list it can't do without, and not for an optional one", () => {
    expect(need(`interface P { items: string[] } function L({ items }: P) { return items.map((i) => <p>{i}</p>) }`)).toEqual(["empty"])
    expect(need(`interface P { items: string[] } function L({ items }: P) { return items.filter(Boolean).map((i) => <p>{i}</p>) }`)).toEqual(["empty"])
    expect(need(`interface P { tags?: string[] } function L({ tags = [] }: P) { return tags.map((i) => <p>{i}</p>) }`)).toEqual([])
    expect(need(`const STEPS = [1, 2]; function L({ a }: { a: string }) { return STEPS.map((i) => <p>{i}{a}</p>) }`)).toEqual([])
  })
  it("is a failed version for a part that waits for something or asks for it", () => {
    expect(need(`function C({ loading }: { loading?: boolean }) { return loading ? null : <p /> }`)).toEqual(["failed"])
    expect(need(`function C({ id }: { id: string }) { useEffect(() => { fetch("/" + id) }); return <p /> }`)).toEqual(["failed"])
  })
  it("is a hold for what the app draws in place", () => {
    expect(need(`function C({ renderRow }: { renderRow: () => React.ReactNode }) { return <p>{renderRow()}</p> }`)).toEqual(["holds"])
  })
})

describe("what a part has", () => {
  it("reads the boundary, in React and in Astro, and an empty version", () => {
    expect(held(`import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"`)).toEqual(["failed", "holds"])
    expect(held(`import SectionErrorBoundary from "./section-error-boundary.astro"`)).toEqual(["failed", "holds"])
    expect(held(`items.length === 0 ? <p>None</p> : null`)).toEqual(["empty"])
    expect(held(`items.length && <List />`)).toEqual([])
  })
  it("counts the failed version of the part it hands loading on to", () => {
    const inner = `import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"\nfunction Chart({ loading }: { loading?: boolean }) { return null }`
    const outer = `import { Chart } from "@/components/ui/chart"\nfunction Sales({ loading }: { loading?: boolean }) { return <Chart loading={loading} /> }`
    const alone = outer.replace("loading={loading}", "")
    expect(handsLoadingTo(outer)).toEqual(["chart"])
    const missing = (source: string) =>
      versionsMissing([{ name: "chart", source: inner }, { name: "sales", source }], { holds: [], needsNo: {} })
    expect([...missing(outer).keys()]).toEqual([])
    expect([...missing(alone).keys()]).toEqual(["sales"])
  })
})
