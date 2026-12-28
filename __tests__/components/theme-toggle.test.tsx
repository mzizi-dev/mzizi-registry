// @vitest-environment jsdom
import { act } from "react"
import { createRoot } from "react-dom/client"
import { renderToStaticMarkup } from "react-dom/server"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"

const state = vi.hoisted(() => ({ theme: "system" as string | undefined, setTheme: vi.fn() }))
vi.mock("next-themes", () => ({ useTheme: () => state }))

import { ThemeToggle } from "@/components/registry/n7-shell/theme-toggle"

describe("ThemeToggle", () => {
  let host: HTMLDivElement
  let root: ReturnType<typeof createRoot>
  beforeEach(() => {
    vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true)
    host = document.createElement("div")
    root = createRoot(host)
    state.setTheme.mockClear()
  })
  afterEach(() => {
    act(() => root.unmount())
    vi.unstubAllGlobals()
  })

  it.each([
    ["system", "light"],
    ["light", "dark"],
    ["dark", "system"],
    [undefined, "light"],
  ])("from %s, a press sets %s", (theme, next) => {
    state.theme = theme
    act(() => root.render(<ThemeToggle />))
    act(() => host.querySelector("button")!.click())
    expect(state.setTheme).toHaveBeenCalledWith(next)
  })

  it("says which theme is on, in the words it is given", () => {
    state.theme = "dark"
    act(() => root.render(<ThemeToggle labels={{ dark: "Rima" }} />))
    expect(host.querySelector("button")!.getAttribute("aria-label")).toBe("Rima")
  })

  it("draws the automatic theme on the server, whatever the reader has", () => {
    state.theme = "dark"
    expect(renderToStaticMarkup(<ThemeToggle />)).toContain("Theme: automatic")
  })
})
