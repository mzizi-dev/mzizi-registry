/**
 * The boundary every shell stands on: a part that fails is replaced, and only
 * it; the failure is reported; the reader can try again and never loses the
 * keyboard's place.
 */
import * as React from "react"
import { act } from "react"
import { createRoot, type Root } from "react-dom/client"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"

import {
  PageErrorBoundary,
  SectionErrorBoundary,
} from "@/components/ui/section-error-boundary"
import { log } from "@/lib/observability"
import { onSectionError, type SectionErrorReport } from "@/lib/section-error"
import {
  type Rendered,
  evaluateChecks,
  evaluateClauses,
  evaluateDensity,
  evaluateTheming,
} from "../../contracts/runner"
import { loadContracts } from "../contracts/contract-files"
import { renderTsx } from "../contracts/render-tsx"

const mounted: Root[] = []
;(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true

function render(ui: React.ReactNode) {
  const box = document.body.appendChild(document.createElement("div"))
  // React repeats a caught error on the console: this keeps the run readable.
  const root = createRoot(box, { onCaughtError: () => {} })
  mounted.push(root)
  act(() => root.render(ui))
  return { box, rerender: (next: React.ReactNode) => act(() => root.render(next)) }
}
const failed = (box: Element) => box.querySelectorAll('[data-slot="section-error-boundary"]')
const press = (el: Element | null) =>
  act(() => {
    const button = el as HTMLElement
    button.focus()
    button.click()
  })

const SECRET = "connect postgres://admin@10.0.0.4"
let broken = true
function Part({ name = "part" }: { name?: string }) {
  if (broken) throw new Error(SECRET)
  return <p id={name}>Three events</p>
}

beforeEach(() => {
  broken = true
  vi.spyOn(log, "error").mockImplementation(() => {})
})
afterEach(() => {
  for (const root of mounted.splice(0)) act(() => root.unmount())
  document.body.innerHTML = ""
  window.history.replaceState(null, "", "/")
  vi.restoreAllMocks()
})

describe("SectionErrorBoundary", () => {
  it("adds nothing while the part works", () => {
    broken = false
    const { box } = render(
      <SectionErrorBoundary section="Events">
        <Part />
      </SectionErrorBoundary>
    )
    expect(box.innerHTML).toBe('<p id="part">Three events</p>')
  })

  it("replaces the part that failed, leaves its neighbours, and keeps the error's words to itself", () => {
    const { box } = render(
      <>
        <p id="before" />
        <SectionErrorBoundary section="Events">
          <Part />
        </SectionErrorBoundary>
        <p id="after" />
      </>
    )
    expect(box.querySelector("#before")).not.toBeNull()
    expect(box.querySelector("#after")).not.toBeNull()
    expect(failed(box)).toHaveLength(1)
    expect(box.querySelector("h2")?.textContent).toBe("Events couldn't load")
    expect(box.querySelector('[role="alert"]')).not.toBeNull()
    expect(box.textContent).not.toContain("postgres")
  })

  it("holds a part that is worked out in place, when it is given as a function", () => {
    const { box } = render(
      <SectionErrorBoundary section="Events">
        {() => {
          throw new Error(SECRET)
        }}
      </SectionErrorBoundary>
    )
    expect(failed(box)).toHaveLength(1)
  })

  it("reports every failure: the log, the app's listener and onError, even where nothing is drawn", () => {
    const heard: SectionErrorReport[] = []
    const onError = vi.fn()
    const stop = onSectionError((report) => heard.push(report))
    const stopBroken = onSectionError(() => {
      throw new Error("the monitoring is down too")
    })
    const { box } = render(
      <SectionErrorBoundary section="Mark" fallback={null} onError={onError}>
        <Part />
      </SectionErrorBoundary>
    )
    stop()
    stopBroken()
    expect(box.innerHTML).toBe("")
    expect(heard).toHaveLength(1)
    expect(heard[0]).toMatchObject({ section: "Mark", where: "browser" })
    expect((heard[0].error as Error).message).toBe(SECRET)
    expect(heard[0].componentStack).toContain("Part")
    expect(onError).toHaveBeenCalledWith(heard[0].error, "Mark")
    expect(vi.mocked(log.error).mock.calls[0][0]).toContain('"Mark" failed')
  })

  it("tries again, asks for the data again first, and puts the keyboard on the part", () => {
    const onRetry = vi.fn(() => {
      broken = false
    })
    const { box } = render(
      <SectionErrorBoundary section="Events" onRetry={onRetry}>
        <Part />
      </SectionErrorBoundary>
    )
    press(box.querySelector("button"))
    expect(onRetry).toHaveBeenCalledOnce()
    expect(failed(box)).toHaveLength(0)
    expect(document.activeElement?.id).toBe("part")
  })

  it("says so when it fails again, and keeps the keyboard on the button", () => {
    const { box } = render(
      <SectionErrorBoundary section="Events">
        <Part />
      </SectionErrorBoundary>
    )
    press(box.querySelector("button"))
    expect(box.querySelector("h2")?.textContent).toBe("Events still can't load")
    expect(document.activeElement).toBe(box.querySelector("button"))
  })

  it("says that a thing isn't there, with nothing to try, for an error with status 404", () => {
    const { box } = render(
      <SectionErrorBoundary section="Ticket">
        {() => {
          throw Object.assign(new Error("gone"), { status: 404 })
        }}
      </SectionErrorBoundary>
    )
    expect(box.querySelector("h2")?.textContent).toBe("Ticket can't be found")
    expect(box.querySelector("button")).toBeNull()
  })

  it("names the part in the small version's button", () => {
    const { box } = render(
      <SectionErrorBoundary section="Search" size="inline">
        <Part />
      </SectionErrorBoundary>
    )
    const button = box.querySelector("button")
    expect(button?.textContent).toContain("Try again")
    expect(button?.getAttribute("aria-label")).toBe("Search couldn't load. Try again")
    expect(box.querySelector("h2")).toBeNull()
  })

  it("lets Next.js's redirect and notFound through", () => {
    const outer = vi.fn()
    class Framework extends React.Component<{ children: React.ReactNode }, { hit: boolean }> {
      state = { hit: false }
      static getDerivedStateFromError = () => ({ hit: true })
      componentDidCatch = outer
      render = () => (this.state.hit ? <p id="framework" /> : this.props.children)
    }
    const thrown = Object.assign(new Error("NEXT_REDIRECT"), {
      digest: "NEXT_REDIRECT;replace;/sign-in;307;",
    })
    const heard = vi.fn()
    const stop = onSectionError(heard)
    const { box } = render(
      <Framework>
        <SectionErrorBoundary section="Events">
          {() => {
            throw thrown
          }}
        </SectionErrorBoundary>
      </Framework>
    )
    stop()
    expect(box.querySelector("#framework")).not.toBeNull()
    expect(outer.mock.calls[0][0]).toBe(thrown)
    expect(heard).not.toHaveBeenCalled()
  })

  it("clears with a new resetKey", () => {
    const at = (id: string) => (
      <SectionErrorBoundary section="Event" resetKey={id}>
        <Part />
      </SectionErrorBoundary>
    )
    const { box, rerender } = render(at("1"))
    expect(failed(box)).toHaveLength(1)
    broken = false
    rerender(at("1"))
    expect(failed(box)).toHaveLength(1)
    rerender(at("2"))
    expect(failed(box)).toHaveLength(0)
  })

  it("clears when the reader goes to another page", async () => {
    const { box } = render(
      <SectionErrorBoundary section="This page">
        <Part />
      </SectionErrorBoundary>
    )
    broken = false
    await act(async () => {
      window.history.replaceState(null, "", "/#part")
      window.dispatchEvent(new PopStateEvent("popstate"))
      await new Promise((done) => setTimeout(done, 5))
    })
    expect(failed(box), "the same page, another place on it").toHaveLength(1)
    await act(async () => {
      window.history.pushState(null, "", "/another")
      window.dispatchEvent(new PopStateEvent("popstate"))
      await new Promise((done) => setTimeout(done, 5))
    })
    expect(failed(box)).toHaveLength(0)
  })
})

describe("PageErrorBoundary", () => {
  it("holds what a page puts side by side one by one", () => {
    const { box } = render(
      <PageErrorBoundary>
        <p id="one" />
        <Part />
        {[<p key="a" id="three" />, <Part key="b" />]}
      </PageErrorBoundary>
    )
    expect(box.querySelector("#one")).not.toBeNull()
    expect(box.querySelector("#three")).not.toBeNull()
    expect(failed(box)).toHaveLength(2)
  })

  it("holds a page that is one thing whole, and says that the menu still works", () => {
    const { box } = render(
      <PageErrorBoundary>
        <Part />
      </PageErrorBoundary>
    )
    expect(box.querySelector("h2")?.textContent).toBe("This page couldn't load")
    expect(box.textContent).toContain("The menu still works.")
  })

  it("keeps what the reader typed when a part comes or goes", () => {
    const page = (notice: boolean) => (
      <PageErrorBoundary>
        {notice && <p id="notice" />}
        <input />
      </PageErrorBoundary>
    )
    const { box, rerender } = render(page(false))
    const input = box.querySelector("input")
    rerender(page(true))
    expect(box.querySelector("#notice")).not.toBeNull()
    expect(box.querySelector("input")).toBe(input)
  })

  it("holds a part that isn't there yet when the page is drawn, as Next.js sends a server component", async () => {
    const late = React.lazy(() => Promise.reject(new Error(SECRET))) as unknown as React.ReactNode
    const { box } = render(null)
    const root = createRoot(box.appendChild(document.createElement("div")), { onCaughtError: () => {} })
    mounted.push(root)
    await act(async () => {
      root.render(
        <React.Suspense>
          <PageErrorBoundary>
            <p id="one" />
            {late}
          </PageErrorBoundary>
        </React.Suspense>
      )
    })
    expect(box.querySelector("#one")).not.toBeNull()
    expect(failed(box)).toHaveLength(1)
  })
})

describe("the failed versions keep the contract", () => {
  const contract = loadContracts().find((c) => c.name === "app/section-error-boundary")!
  // React tries again with a button, so the links that Astro draws are not held here.
  const rendered: Rendered = Object.fromEntries(
    Object.entries(contract.states).map(([name, state]) => [
      name,
      renderTsx(
        SectionErrorBoundary as unknown as React.ComponentType<Record<string, unknown>>,
        // The page set the state, so it also says how to try again.
        { ...state, props: { ...state.props, onRetry: () => {} } },
        false
      ),
    ])
  )
  it("clauses, density and theming", () => {
    expect(evaluateClauses(contract, rendered)).toEqual([])
    expect(evaluateDensity(contract, rendered)).toEqual([])
    expect(evaluateTheming(contract, rendered)).toEqual([])
  })
  it("checks, but for the link that only Astro has", () => {
    const own = { ...contract, checks: contract.checks.filter((c) => !/href|link/.test(JSON.stringify(c))) }
    expect(own.checks.length).toBeGreaterThan(3)
    expect(evaluateChecks(own, rendered)).toEqual([])
  })
})
