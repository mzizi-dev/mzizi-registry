/**
 * The Layout and Overlays families when what is in them goes wrong: a dialog can still be left, a
 * card keeps its room, and a deck still turns.
 */
import * as React from "react"
import { act } from "react"
import { createRoot, type Root } from "react-dom/client"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"

import { Card } from "@/components/registry/n2-primitives/card"
import { CardDeck } from "@/components/registry/n2-primitives/card-deck"
import { Dialog, DialogContent } from "@/components/registry/n2-primitives/dialog"
import { LazySection } from "@/components/registry/n2-primitives/lazy-section"
import { Popover, PopoverContent, PopoverTrigger } from "@/components/registry/n2-primitives/popover"
import { Sheet, SheetContent } from "@/components/registry/n2-primitives/sheet"
import { MziziActionSheet } from "@/components/registry/n3-brand/mzizi-action-sheet"
import { MziziCoverWashHeader } from "@/components/registry/n3-brand/mzizi-cover-wash-header"
import { log } from "@/lib/observability"

;(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true

const Broken = (): React.ReactNode => {
  throw new Error("connect postgres://admin@10.0.0.4")
}

let root: Root
let box: HTMLElement
beforeEach(() => {
  vi.spyOn(console, "error").mockImplementation(() => {})
  vi.spyOn(console, "warn").mockImplementation(() => {})
  vi.spyOn(log, "error").mockImplementation(() => {})
  box = document.body.appendChild(document.createElement("div"))
  root = createRoot(box)
})
afterEach(() => {
  act(() => root.unmount())
  box.remove()
  vi.restoreAllMocks()
})
const draw = (node: React.ReactNode) => act(() => root.render(node))
const text = () => document.body.textContent
const find = <T extends HTMLElement = HTMLElement>(css: string) => document.body.querySelector<T>(css)

describe("what is in it fails", () => {
  it("a dialog says so and can be closed", () => {
    const left = vi.fn()
    draw(
      <Dialog open onOpenChange={left}>
        <DialogContent label="Your invite" aria-describedby={undefined}>
          <Broken />
        </DialogContent>
      </Dialog>
    )
    expect(text()).toContain("Your invite couldn't load")
    expect(text()).not.toContain("postgres")
    act(() => find('[data-slot="dialog-close"]')!.click())
    expect(left).toHaveBeenCalledWith(false)
  })

  it("so does a sheet", () => {
    const left = vi.fn()
    draw(
      <Sheet open onOpenChange={left}>
        <SheetContent label="Filters" aria-describedby={undefined}>
          <Broken />
        </SheetContent>
      </Sheet>
    )
    expect(text()).toContain("Filters couldn't load")
    act(() => find('[data-slot="sheet-close"]')!.click())
    expect(left).toHaveBeenCalledWith(false)
  })

  it("a popover keeps its box", () => {
    draw(
      <Popover open>
        <PopoverTrigger>Help</PopoverTrigger>
        <PopoverContent label="Help">
          <Broken />
        </PopoverContent>
      </Popover>
    )
    expect(find('[data-slot="popover-content"]')!.textContent).toContain("Help couldn't load")
  })

  it("a card keeps its frame, and the card beside it", () => {
    draw(
      <>
        <Card label="Rainfall">
          <Broken />
        </Card>
        <Card>Sun</Card>
      </>
    )
    const cards = document.querySelectorAll('[data-slot="card"]')
    expect(cards[0]!.textContent).toContain("Rainfall couldn't load")
    expect(cards[1]!.textContent).toBe("Sun")
  })

  it("a deck with a card that fails still turns", () => {
    draw(
      <CardDeck label="Cities">
        <Broken />
        <p>Mutare</p>
      </CardDeck>
    )
    expect(text()).toContain("Cities couldn't load")
    act(() => find('[aria-label="Next card"]')!.click())
    expect(find('[data-place="front"]')!.textContent).toBe("Mutare")
  })
})

describe("the app knows that it went wrong", () => {
  it.each([
    ["card", (p: object) => <Card label="Rainfall" {...p} />],
    ["cover wash header", (p: object) => <MziziCoverWashHeader title="" label="Rainfall" {...p} />],
  ])("a %s has a failed version that asks again, and a not found one that can't", (_name, part) => {
    const again = vi.fn()
    draw(part({ state: "failed", onRetry: again }))
    expect(text()).toContain("Rainfall couldn't load")
    act(() => find("button")!.click())
    expect(again).toHaveBeenCalledOnce()
    draw(part({ state: "missing" }))
    expect(find('[data-state="missing"]')).not.toBeNull()
    expect(find("button")).toBeNull()
  })

  it("a lazy section does, once it is on show", () => {
    vi.stubGlobal("IntersectionObserver", undefined)
    draw(<LazySection label="Rainfall" state="failed" onRetry={() => {}} />)
    expect(text()).toContain("Rainfall couldn't load")
    vi.unstubAllGlobals()
  })
})

it("an action sheet with nothing to do says so and keeps its way out", () => {
  const left = vi.fn()
  draw(<MziziActionSheet open onClose={left} actions={[]} />)
  expect(text()).toContain("Nothing to do here")
  act(() => [...document.querySelectorAll("button")].at(-1)!.click())
  expect(left).toHaveBeenCalled()
})
