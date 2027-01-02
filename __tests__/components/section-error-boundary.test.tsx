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
import { moveFocus } from "@/hooks/use-remote-navigation"
import { log } from "@/lib/observability"
import { onSectionError, onSectionRetry, type SectionErrorReport } from "@/lib/section-error"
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

  describe.each([
    ["a browser that says when a link changes the page", true],
    ["an older browser, which doesn't", false],
  ])("in %s", (_browser, says) => {
    /** What a router does for a link: `pushState`, and the browser's own event where it has one. */
    const navigation = new EventTarget()
    const go = (to: string) =>
      act(async () => {
        window.history.pushState(null, "", to)
        if (says) navigation.dispatchEvent(new Event("currententrychange"))
        await new Promise((done) => setTimeout(done, says ? 5 : 300))
      })
    beforeEach(() => vi.stubGlobal("navigation", says ? navigation : undefined))
    afterEach(() => vi.unstubAllGlobals())

    it("clears when the reader follows a link to another page, and not to a place on this one", async () => {
      const { box } = render(
        <React.StrictMode>
          <SectionErrorBoundary section="This page">
            <Part />
          </SectionErrorBoundary>
        </React.StrictMode>
      )
      broken = false
      await go("/#part")
      expect(failed(box), "the same page, another place on it").toHaveLength(1)
      await go("/another")
      expect(failed(box)).toHaveLength(0)
    })

    it("clears for an app whose pages are in the hash", async () => {
      const { box } = render(
        <SectionErrorBoundary section="This page">
          <Part />
        </SectionErrorBoundary>
      )
      broken = false
      await go("/#/events")
      expect(failed(box)).toHaveLength(0)
    })

    it("shows the new page where the address changed before it was ready", async () => {
      const at = (page: React.ReactNode) => <SectionErrorBoundary section="This page">{page}</SectionErrorBoundary>
      const { box, rerender } = render(at(<Part />))
      await go("/slow")
      expect(failed(box), "the old page is still there, and fails again").toHaveLength(1)
      rerender(at(<p id="slow" />))
      expect(box.querySelector("#slow")).not.toBeNull()
      expect(failed(box)).toHaveLength(0)
    })
  })

  it("shows what the server sends after the reader tried again", () => {
    const refresh = vi.fn()
    const stop = onSectionRetry(refresh)
    const at = (page: React.ReactNode) => <SectionErrorBoundary section="Events">{page}</SectionErrorBoundary>
    const { box, rerender } = render(at(<Part />))
    rerender(at(<p id="early" />))
    expect(failed(box), "nothing was asked for yet").toHaveLength(1)
    rerender(at(<Part />))
    press(box.querySelector("button"))
    stop()
    expect(refresh).toHaveBeenCalledWith("Events")
    rerender(at(<p id="fresh" />))
    expect(box.querySelector("#fresh")).not.toBeNull()
  })

  it("stops clearing where each failure draws the page again, so the page can't freeze", () => {
    let drawn = 0
    function Page() {
      const [, again] = React.useState(0)
      drawn++
      return (
        <SectionErrorBoundary section="Events" resetKey={{}} onError={() => again((n) => n + 1)}>
          <Part />
        </SectionErrorBoundary>
      )
    }
    const { box } = render(<Page />)
    expect(failed(box)).toHaveLength(1)
    expect(drawn).toBeLessThan(20)
  })

  it("is one step for a television's remote, so the button can be reached and left", () => {
    const { box } = render(
      <div>
        <button id="above" data-remote-row="" />
        <SectionErrorBoundary section="Events">
          <Part />
        </SectionErrorBoundary>
        <button id="below" data-remote-row="" />
      </div>
    )
    for (const control of box.querySelectorAll("button")) control.checkVisibility = () => true
    const panel = box.firstElementChild as HTMLElement
    panel.querySelector<HTMLElement>("#above")?.focus()
    moveFocus(panel, "ArrowDown")
    expect(document.activeElement?.textContent).toBe("Try again")
    moveFocus(panel, "ArrowDown")
    expect(document.activeElement?.id).toBe("below")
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

describe("a row", () => {
  const row = (state: "failed" | "missing") =>
    render(
      <SectionErrorBoundary section="This conversation" size="row" state={state} onRetry={() => {}} />
    ).box

  it("says what failed beside the button, and a screen reader hears it once", () => {
    const box = row("failed")
    const words = box.querySelector("p")!
    expect(words.textContent).toBe("This conversation couldn't load")
    expect(words.getAttribute("aria-hidden")).toBe("true")
    const button = box.querySelector("button")!
    expect(button.textContent).toBe("Try again")
    expect(button.getAttribute("aria-label")).toBe("This conversation couldn't load. Try again")
  })

  it("says that it can't be found, with nothing to try", () => {
    const box = row("missing")
    const words = box.querySelector("p")!
    expect(words.textContent).toBe("This conversation can't be found")
    expect(words.hasAttribute("aria-hidden")).toBe(false)
    expect(box.querySelector("button")).toBeNull()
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
