/**
 * The rules for a failed part, held to the cases that the Rust crate `mzizi-resilience`
 * runs too (`mzizi-rs/crates/mzizi-resilience/tests/fixtures.rs`).
 */
import { describe, expect, it } from "vitest"

import cases from "../fixtures/resilience/section-error.json"
import {
  PAGE_ERROR,
  SectionGuard,
  type SectionErrorState,
  ownAddress,
  retryAddress,
  sectionErrorState,
  sectionErrorWords,
} from "@/lib/section-error"

describe("a failed part says the same in every build", () => {
  it.each(cases.states)("is $state for status $status", ({ status, state }) => {
    expect(sectionErrorState(status === null ? new Error("down") : { status })).toBe(state)
  })
  it.each(cases.words)("$title", ({ section, state, tries, ...words }) => {
    expect(sectionErrorWords(section, state as SectionErrorState, tries)).toEqual(words)
  })
  it("says what a shell says for the whole page", () => {
    expect(PAGE_ERROR).toEqual(cases.page)
  })
})

describe("trying again never leads to another site", () => {
  it.each(cases.addresses)("$of", ({ of, is }) => {
    expect(ownAddress(of)).toBe(is)
  })
  it("leads a server island back to the page that asked, when that is the same site", () => {
    const island = new URL("https://example.com/_server-islands/Feed?p=x")
    expect(retryAddress(island, "https://example.com/events?when=today")).toBe("/events?when=today")
    expect(retryAddress(island, "https://evil.example/events")).toBe("/")
    expect(retryAddress(island, "not an address")).toBe("/")
    expect(retryAddress(island, null)).toBe("/")
  })
})

describe("a failed part is drawn again by the same rules in every build", () => {
  type Step = { do: string; at?: number; asked?: boolean; draw?: boolean; tries: number }
  it.each(cases.guard)("$name", ({ steps }) => {
    const guard = new SectionGuard()
    for (const step of steps as Step[]) {
      const at = step.at ?? 0
      let draw: boolean | undefined
      if (step.do === "worked") guard.worked()
      else if (step.do === "retry") guard.retry(step.asked ?? false)
      else if (step.do === "moved") draw = guard.moved(at)
      else if (step.do === "changed") draw = guard.changed(at)
      else if (step.do === "arrived") draw = guard.arrived(at)
      else throw new Error(`unknown step ${step.do}`)
      expect({ draw, tries: guard.tries }, JSON.stringify(step)).toEqual({ draw: step.draw, tries: step.tries })
    }
  })
})
