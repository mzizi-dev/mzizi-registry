import { describe, expect, it } from "vitest"

import { readPartSources } from "@/lib/error-versions-registry"
import { shiftsIn } from "@/lib/layout-shifts"
import notes from "@/lib/layout-shifts.json"

describe("no part moves the page while it loads, or it is on the list of work left", () => {
  const parts = readPartSources()
  it("lists the parts that do, and none that is fixed", () => {
    const held = new Set(Object.keys(notes.held))
    const found: Record<string, string[]> = {}
    for (const { name, source } of parts) {
      const shifts = shiftsIn(source).filter((shift) => !(shift === "picture" && held.has(name)))
      if (shifts.length > 0) found[name] = shifts
    }
    // A part that is here and not on the list is new or changed: fix it, as lib/layout-shifts.ts says.
    // One that is only on the list is fixed: take it off.
    expect(found).toEqual(notes.left)
  })
  it("names real parts whose picture the check does read wrongly", () => {
    for (const name of Object.keys(notes.held)) {
      const part = parts.find((one) => one.name === name)
      expect(part && shiftsIn(part.source), name).toContain("picture")
    }
  })
})

describe("a picture", () => {
  it("needs a height before it arrives", () => {
    expect(shiftsIn(`<img src={src} alt="" className="w-full" />`)).toEqual(["picture"])
    expect(shiftsIn(`<img src={src} alt="" className="h-auto max-h-64 w-full" />`)).toEqual(["picture"])
    expect(shiftsIn(`<iframe src={src} title="Map" className="w-full border-0" />`)).toEqual(["picture"])
    expect(shiftsIn(`<img src={src} alt="" width={40} />`)).toEqual(["picture"])
  })
  it("has one from its own numbers, a class, a style, or the box that it fills", () => {
    for (const held of [`width={40} height={40}`, `className="aspect-video w-full"`, `className={cn("size-10", className)}`, `className="md:h-20"`, `className="size-full object-cover"`, `className="absolute inset-0"`, `style={{ height }}`])
      expect(shiftsIn(`<img src={src} alt="" ${held} />`), held).toEqual([])
  })
})

describe("a loading version", () => {
  const part = (waiting: string) => `function Card({ loading, className }: Props) { ${waiting} return <div className={className} /> }`
  it("keeps the className that the app gave the part", () => {
    expect(shiftsIn(part(`if (loading) return <div className="h-32 bg-muted" />`))).toEqual(["className"])
    expect(shiftsIn(part(`if (loading) return <div className={cn("h-32 bg-muted", className)} />`))).toEqual([])
  })
  it("is left alone when the part takes none, draws nothing, or swaps a piece inside itself", () => {
    expect(shiftsIn(`function Card({ loading }: Props) { if (loading) return <div className="h-32" />; return <p /> }`)).toEqual([])
    expect(shiftsIn(part(`if (loading) return null;`))).toEqual([])
    expect(shiftsIn(part(`let who; if (loading) who = <span />;`))).toEqual([])
  })
})
