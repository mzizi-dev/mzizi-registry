/**
 * The versions of a part for when things go wrong, by part. Add yours to PARTS: the same
 * checks run on each. How to write them is in docs/error-versions.md.
 */
import * as React from "react"
import { act } from "react"
import { createRoot, type Root } from "react-dom/client"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"

import { ActivityFeed } from "@/components/registry/n2-primitives/activity-feed"
import { ChartContainer } from "@/components/registry/n2-primitives/chart"
import { DetailHero } from "@/components/registry/n3-brand/discover-detail-hero"
import { DiscoverHero } from "@/components/registry/n3-brand/discover-hero"
import { MobileMoneySelector } from "@/components/registry/n3-brand/mobile-money-selector"
import { log } from "@/lib/observability"
import { onSectionError } from "@/lib/section-error"

import { Broken, FAMILY_PARTS, type Versions } from "../fixtures/resilience/family-versions"
import { MORE_FAMILY_PARTS } from "../fixtures/resilience/more-family-versions"

;(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true

const PARTS: Record<string, Versions> = {
  "activity-feed": {
    name: "Activity",
    failed: (props) => <ActivityFeed items={[]} {...props} />,
    empty: {
      title: "No activity yet",
      draw: () => <ActivityFeed items={[]} />,
    },
    broken: () => <ActivityFeed items={[null as never]} />,
  },
  chart: {
    name: "Chart",
    failed: (props) => (
      <ChartContainer config={{}} {...props}>
        <p />
      </ChartContainer>
    ),
    broken: () => (
      <ChartContainer config={null as never}>
        <Broken />
      </ChartContainer>
    ),
  },
  "mobile-money-selector": {
    name: "Mobile money",
    empty: { title: "No mobile money here yet", draw: () => <MobileMoneySelector providers={[]} /> },
  },
  ...FAMILY_PARTS,
  ...MORE_FAMILY_PARTS,
}

const mounted: Root[] = []
let reports: string[]
let stop: () => void

function render(ui: React.ReactNode) {
  const box = document.body.appendChild(document.createElement("div"))
  const root = createRoot(box, { onCaughtError: () => {} })
  mounted.push(root)
  act(() => root.render(ui))
  return box
}
beforeEach(() => {
  reports = []
  stop = onSectionError(({ section }) => reports.push(section))
  vi.spyOn(log, "error").mockImplementation(() => {})
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe() {}
      unobserve() {}
      disconnect() {}
    }
  )
})
afterEach(() => {
  stop()
  for (const root of mounted.splice(0)) act(() => root.unmount())
  document.body.innerHTML = ""
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
})

describe.each(Object.entries(PARTS))(
  "%s",
  (_part, { name, inline, failed, empty, broken, breaks, keeps }) => {
    if (failed) {
      it("says that it couldn't load, and asks again", () => {
        const onRetry = vi.fn()
        const box = render(failed({ state: "failed", onRetry }))
        const said = inline
          ? box
              .querySelector('[data-slot="section-error-boundary"] button')
              ?.getAttribute("aria-label")
          : box.querySelector('[role="alert"]')?.textContent
        expect(said).toContain(`${name} couldn't load`)
        act(() =>
          box.querySelector<HTMLElement>('[data-slot="section-error-boundary"] button')?.click()
        )
        expect(onRetry).toHaveBeenCalledOnce()
      })
      it("says that it can't be found, with nothing to try", () => {
        const box = render(failed({ state: "missing", onRetry: () => {} }))
        expect(box.textContent).toContain(`${name} can't be found`)
        expect(box.querySelector('[data-slot="section-error-boundary"] button')).toBeNull()
      })
    }
    if (empty) {
      it("says what belongs there when there is nothing", () => {
        const box = render(empty.draw())
        expect(box.querySelector('[data-slot="empty-state-title"]')?.textContent).toBe(empty.title)
        expect(box.querySelector('[data-slot="section-error-boundary"]')).toBeNull()
      })
    }
    if (broken) {
      it("holds what fails in it, and reports it", () => {
        const box = render(
          <>
            {broken()}
            <p id="beside" />
          </>
        )
        expect(box.querySelector("#beside")).not.toBeNull()
        expect(reports).toEqual([breaks ?? name])
        if (keeps) expect(box.textContent).toContain(keeps)
        expect(box.textContent).not.toContain("postgres")
      })
    }
  }
)

// The top of a page is its heading, so it draws these itself and not in a card of their own.
describe("the top of a page", () => {
  const heading = (box: HTMLElement) => [...box.querySelectorAll("h1")].map((h) => h.textContent)

  it("keeps its heading and its actions when what stands beside them fails", () => {
    const box = render(
      <>
        <DiscoverHero title="What's on" look="side" media={<Broken />} aside={<Broken />} actions={<a href="/all">All</a>} />
        <DetailHero title="Mbira night" media={<Broken />} actions={<a href="/join">Join</a>} />
      </>
    )
    expect(heading(box)).toEqual(["What's on ", "Mbira night"])
    expect(box.querySelectorAll('a[href="/all"], a[href="/join"]')).toHaveLength(2)
    expect(reports).toHaveLength(3)
    expect(box.textContent).not.toContain("postgres")
  })

  it("says in the heading that the item couldn't load, and keeps the way out", () => {
    const box = render(<DetailHero state="failed" label="This event" image="/a.jpg" actions={<a href="/">Try again</a>} />)
    expect(heading(box)).toEqual(["This event couldn't load"])
    expect(box.querySelector('[role="alert"] a')?.textContent).toBe("Try again")
    expect(box.textContent).toContain("The menu still works.")
    expect(box.querySelector("img")).toBeNull()
  })

  it("never leaves a page without a heading", () => {
    const box = render(<DetailHero title={undefined} label="This event" image="/a.jpg" />)
    expect(heading(box)).toEqual(["This event can't be found"])
    expect(box.querySelector("img")).toBeNull()
  })

  it("has its heading from the start, and the room of a picture", () => {
    const box = render(<DetailHero loading look="cover" loadingLabel="Kumirira" />)
    expect(heading(box)).toEqual(["Kumirira"])
    expect(box.querySelector('[aria-busy="true"] [data-slot="detail-hero-media"]')).not.toBeNull()
  })

  it.each(["", undefined])("draws the words alone where the picture is %j", (image) => {
    for (const look of ["side", "cover"] as const) {
      const box = render(<DetailHero title="Mbira night" look={look} image={image} />)
      expect(box.querySelector('[data-slot="detail-hero"]')?.getAttribute("data-look")).toBe("words")
      expect(box.querySelector("img")).toBeNull()
    }
  })
})
