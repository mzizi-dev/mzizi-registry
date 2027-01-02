/**
 * What a part says must be true: only what failed is said to have failed, its Try again reaches
 * the app, and it draws again by itself once good data is there.
 */
import * as React from "react"
import { act } from "react"
import { createRoot, type Root } from "react-dom/client"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"

import { DetailPanel } from "@/components/registry/n2-primitives/app-detail-panel"
import { DescriptionList } from "@/components/registry/n2-primitives/description-list"
import { KPICard } from "@/components/registry/n2-primitives/kpi-card"
import { PropertyList } from "@/components/registry/n2-primitives/property-list"
import { MziziArticleCard } from "@/components/registry/n3-brand/mzizi-article-card"
import { MziziImageGallery } from "@/components/registry/n3-brand/mzizi-media"
import { AnalyticsDashboardPage } from "@/components/registry/n6-pages/analytics-dashboard-page"
import { APIExplorerPage } from "@/components/registry/n6-pages/api-explorer-page"
import { ArticlePage } from "@/components/registry/n6-pages/article-page"
import { ChatPage } from "@/components/registry/n6-pages/chat-page"
import { ConsoleDashboardPage } from "@/components/registry/n6-pages/console-dashboard-page"
import { HealthDashboardPage } from "@/components/registry/n6-pages/health-dashboard-page"
import { InfrastructurePage } from "@/components/registry/n6-pages/infrastructure-page"
import { JobBoardPage } from "@/components/registry/n6-pages/job-board-page"
import { LearningPage } from "@/components/registry/n6-pages/learning-page"
import { LogsPage } from "@/components/registry/n6-pages/logs-page"
import { MediaPlayerPage } from "@/components/registry/n6-pages/media-player-page"
import { ReportPage } from "@/components/registry/n6-pages/report-page"
import { SocialFeedPage } from "@/components/registry/n6-pages/social-feed-page"
import { MziziPlatformHealth } from "@/components/registry/n8-assurance/mzizi-platform-health"
import { log } from "@/lib/observability"

import { Broken } from "../fixtures/resilience/family-versions"

;(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true

const mounted: Root[] = []
function mount(ui: React.ReactNode) {
  const box = document.body.appendChild(document.createElement("div"))
  const root = createRoot(box, { onCaughtError: () => {} })
  mounted.push(root)
  const draw = (next: React.ReactNode) => act(() => root.render(next))
  draw(ui)
  return { box, draw }
}
beforeEach(() => {
  vi.spyOn(log, "error").mockImplementation(() => {})
  vi.stubGlobal("matchMedia", () => ({ matches: true }))
})
afterEach(() => {
  for (const root of mounted.splice(0)) act(() => root.unmount())
  document.body.innerHTML = ""
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
})

type Page = (props: { onRetry: () => void; children: React.ReactNode }) => React.ReactNode
const PAGES: Record<string, Page> = {
  analytics: (p) => <AnalyticsDashboardPage title="Visits" {...p} />,
  "api explorer": (p) => <APIExplorerPage {...p} />,
  article: (p) => <ArticlePage title="Rain" {...p} />,
  chat: (p) => <ChatPage title="Ama" {...p} />,
  console: (p) => <ConsoleDashboardPage {...p} />,
  health: (p) => <HealthDashboardPage {...p} />,
  infrastructure: (p) => <InfrastructurePage {...p} />,
  "job board": (p) => <JobBoardPage {...p} />,
  learning: (p) => <LearningPage {...p} />,
  logs: (p) => <LogsPage {...p} />,
  "media player": (p) => <MediaPlayerPage title="Song" {...p} />,
  report: (p) => <ReportPage title="Harvest" {...p} />,
  "social feed": (p) => <SocialFeedPage {...p} />,
}

describe.each(Object.entries(PAGES))("the %s page with one child that breaks", (_name, page) => {
  it("names that part, not the page, and its Try again reaches the app", () => {
    const onRetry = vi.fn()
    const { box } = mount(page({ onRetry, children: <Broken /> }))
    expect(box.textContent).toContain("couldn't load")
    expect(box.textContent).not.toContain("This page")
    const again = [...box.querySelectorAll("button")].find((b) => b.textContent === "Try again")
    act(() => again?.click())
    expect(onRetry).toHaveBeenCalledOnce()
  })
})

it("never says all is well when a status isn't known", () => {
  for (const service of [{ name: "API", status: "on fire" }, { name: "API" }, null]) {
    const { box } = mount(<MziziPlatformHealth services={[service as never]} />)
    expect(box.textContent).toContain("Status Unavailable")
    expect(box.textContent).not.toContain("Operational")
  }
})

it("draws again by itself when the next answer is good", () => {
  const status = mount(<MziziPlatformHealth services={[null as never]} />)
  expect(status.box.textContent).toContain("couldn't load")
  status.draw(<MziziPlatformHealth services={[{ name: "API", status: "operational" }]} />)
  expect(status.box.textContent).not.toContain("couldn't load")
  expect(status.box.textContent).toContain("API")

  const figure = mount(<KPICard label="Visits" value={{} as never} />)
  expect(figure.box.textContent).toContain("Try again")
  figure.draw(<KPICard label="Visits" value="12" />)
  expect(figure.box.textContent).toBe("Visits12")
})

it("shows the article as loading while it is asked for again", () => {
  const { box } = mount(<MziziArticleCard title="Rain" state="failed" loading />)
  expect(box.querySelector("[data-loading]")).not.toBeNull()
  expect(box.textContent).not.toContain("couldn't load")
})

it("keeps what the app gave an empty list", () => {
  const { box } = mount(
    <>
      <DescriptionList items={[]} id="billing" aria-label="Billing" />
      <PropertyList items={[]} id="plan" />
      <MziziImageGallery images={[{ src: "/a.png", alt: "A" }]} />
    </>
  )
  expect(box.querySelector("#billing")?.getAttribute("aria-label")).toBe("Billing")
  expect(box.querySelector("#plan")).not.toBeNull()
  expect(box.querySelector('[aria-label="Image gallery"]')).not.toBeNull()
})

it("doesn't say that there are no details above the app's own", () => {
  const draw = (rest: object) => mount(<DetailPanel title="Tendai" items={[]} {...rest} />).box
  expect(draw({}).textContent).toContain("No details yet")
  expect(draw({ children: <p>Own</p> }).textContent).not.toContain("No details yet")
  expect(draw({ record: { a: 1 } }).textContent).not.toContain("No details yet")
})
