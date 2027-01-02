/** An Error's own words can hold an address or a key. No boundary puts them on the page. */
import * as React from "react"
import { act } from "react"
import { createRoot } from "react-dom/client"
import { afterEach, expect, it, vi } from "vitest"

import { MziziListView } from "@/components/registry/n1-tokens/mzizi-data"
import { ErrorBoundary } from "@/components/registry/n5-resilience/error-boundary"
import { SectionFallback } from "@/components/registry/n5-resilience/mzizi-error-set"
import { MziziSection } from "@/components/registry/n5-resilience/mzizi-section"
import { SectionErrorBoundary } from "@/components/registry/n5-resilience/section-error-boundary"
import { log } from "@/lib/observability"

;(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true

const SECRET = "connect https://db.example?key=abc123"
const failure = new Error(SECRET)
const Fails = (): React.ReactNode => {
  throw failure
}

const PARTS: Record<string, React.ReactNode> = {
  "section-error-boundary": <SectionErrorBoundary section="Events" children={<Fails />} />,
  "mzizi-section": <MziziSection name="Events" children={<Fails />} />,
  "error-boundary": <ErrorBoundary children={<Fails />} />,
  "mzizi-error-set": <SectionFallback error={failure} />,
  "mzizi-data": <MziziListView items={[]} renderItem={() => null} error={failure} />,
}

afterEach(() => {
  document.body.innerHTML = ""
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
})

it.each(Object.entries(PARTS))("%s keeps the error's own words off the page", (_name, ui) => {
  vi.stubGlobal("matchMedia", () => ({ matches: true }))
  vi.spyOn(log, "error").mockImplementation(() => {})
  const box = document.body.appendChild(document.createElement("div"))
  const root = createRoot(box, { onCaughtError: () => {} })
  act(() => root.render(ui))
  expect(box.textContent).not.toBe("")
  expect(box.innerHTML).not.toContain("abc123")
  act(() => root.unmount())
})
