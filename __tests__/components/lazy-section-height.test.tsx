import { act } from "react"
import { createRoot, type Root } from "react-dom/client"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"

import { LazySection } from "@/components/registry/n2-primitives/lazy-section"

;(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true

let root: Root
let box: HTMLElement
const draw = (node: React.ReactNode) => {
  act(() => root.render(node))
  return box.querySelector<HTMLElement>('[data-slot="lazy-section"]')!
}

/** What each observer was given, so a test can scroll the section in and out. */
let observers: { margin?: string; see: (isIntersecting: boolean) => void }[] = []

beforeEach(() => {
  vi.useFakeTimers()
  observers = []
  box = document.body.appendChild(document.createElement("div"))
  root = createRoot(box)
  vi.stubGlobal(
    "IntersectionObserver",
    class {
      constructor(seen: (entries: { isIntersecting: boolean }[]) => void, options?: { rootMargin?: string }) {
        observers.push({ margin: options?.rootMargin, see: (isIntersecting) => seen([{ isIntersecting }]) })
      }
      observe() {}
      disconnect() {}
    }
  )
})
afterEach(() => {
  act(() => root.unmount())
  box.remove()
  vi.useRealTimers()
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
})

describe("a lazy section", () => {
  it("keeps its height when it is taken out, and gives it back with its content", () => {
    vi.spyOn(HTMLElement.prototype, "offsetHeight", "get").mockReturnValue(640)
    const section = draw(<LazySection className="mt-4">The chart</LazySection>)
    expect(section.style.minHeight).toBe("")

    act(() => observers.at(-1)!.see(true))
    expect(section.textContent).toContain("The chart")
    expect(section.style.minHeight).toBe("")

    act(() => observers.at(-1)!.see(false))
    expect(section.textContent).not.toContain("The chart")
    expect(section.style.minHeight).toBe("640px")
    act(() => vi.runAllTimers())

    act(() => observers.at(-1)!.see(true))
    expect(section.textContent).toContain("The chart")
    expect(section.style.minHeight).toBe("")
  })
  it("has the className while it waits", () => {
    expect(draw(<LazySection className="mt-4" loading />).className).toBe("mt-4")
  })
})
