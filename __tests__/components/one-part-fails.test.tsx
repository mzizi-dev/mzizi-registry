/**
 * One part fails, and the page stays up: the owner's rule (2027-01-01), held for
 * every shell, layout and page that takes a part from the app.
 *
 * Each one is drawn once whole, and once more for each of its places with a
 * part in it that throws. The other places must all still be there, and the
 * failure must have been reported. A new place is a new key in `places`.
 */
import * as React from "react"
import { act } from "react"
import { createRoot, type Root } from "react-dom/client"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"

vi.mock("next/navigation", () => ({ usePathname: () => "/events" }))

import { SidebarProvider } from "@/components/registry/n2-primitives/sidebar"
import { MziziProfilePageLayout } from "@/components/registry/n13-identity/mzizi-profile-page-layout"
import { MziziSettingsPage } from "@/components/registry/n13-identity/mzizi-settings-page"
import { MziziTvSettings } from "@/components/registry/n13-identity/mzizi-tv-settings"
import { MziziAuthLayout } from "@/components/registry/n6-pages/mzizi-auth-layout"
import { MziziCreatePage } from "@/components/registry/n6-pages/mzizi-create-page"
import { DashboardLayout } from "@/components/registry/n6-pages/mzizi-dashboard-layout"
import { DetailLayout } from "@/components/registry/n6-pages/mzizi-detail-layout"
import { MziziDetailPage } from "@/components/registry/n6-pages/mzizi-detail-page"
import { MziziFeedPage } from "@/components/registry/n6-pages/mzizi-feed-page"
import { MziziPage } from "@/components/registry/n6-pages/mzizi-page"
import { MziziReadingPage } from "@/components/registry/n6-pages/mzizi-reading-page"
import { AppShell } from "@/components/registry/n7-shell/app-shell"
import { DiscoverShell } from "@/components/registry/n7-shell/discover-shell"
import { MziziHeader } from "@/components/registry/n7-shell/mzizi-header"
import { MziziMiniAppRuntime } from "@/components/registry/n7-shell/mzizi-mini-app-runtime"
import { MziziSidebar } from "@/components/registry/n7-shell/mzizi-sidebar"
import { MziziTvNav } from "@/components/registry/n7-shell/mzizi-tv-nav"
import { House } from "@/lib/icons"
import { log } from "@/lib/observability"
import { onSectionError } from "@/lib/section-error"

;(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true

const Broken = (): React.ReactNode => {
  throw new Error("connect postgres://admin@10.0.0.4")
}
const BrokenIcon = Broken as unknown as typeof House
const Ok = ({ name }: { name: string }) => <p data-part={name}>{name}</p>

type Parts = Record<string, React.ReactNode>
/** Two things side by side on the page: "page" is the one that fails, and "beside it" must stay. */
const page = (part: Parts) => [
  <React.Fragment key="page">{part.page}</React.Fragment>,
  <Ok key="beside" name="beside it" />,
]

const sections = [{ items: [{ label: "Home", href: "/", icon: House }] }]
const tabs = [
  { id: "you", label: "You" },
  { id: "apps", label: "Apps" },
]
const tv = [{ id: "home", label: "Home", icon: House, href: "/" }]

/** The layout, the places that it takes a part in, and what must be there whatever fails. */
const LAYOUTS: Record<string, { places: string[]; stays?: string[]; draw: (part: Parts) => React.ReactNode }> = {
  "app-shell with its top bar": {
    places: ["workspace", "sidebarActions", "search", "nav", "sidebarFooter", "brand", "actions", "account", "page", "footer", "overlay"],
    stays: ["beside it", '[data-slot="topbar-menu"]', "main"],
    draw: ({ page: own, ...rest }) => <AppShell {...rest}>{page({ page: own })}</AppShell>,
  },
  "app-shell with the app's header": {
    places: ["header", "nav", "page"],
    stays: ["beside it", "main"],
    draw: ({ page: own, ...rest }) => <AppShell {...rest}>{page({ page: own })}</AppShell>,
  },
  "discover-shell": {
    places: ["brand", "action", "page", "footer"],
    stays: ["beside it", '[data-slot="discover-home"]', "main"],
    draw: ({ page: own, ...rest }) => (
      <DiscoverShell homeHref="/" homeLabel="Home" {...rest}>
        {page({ page: own })}
      </DiscoverShell>
    ),
  },
  "mzizi-dashboard-layout": {
    places: ["headerActions", "page"],
    stays: ["beside it", '[data-sidebar="trigger"]', "main"],
    draw: (part) => (
      <DashboardLayout appName="Events" sidebarSections={sections} headerActions={part.headerActions}>
        {page(part)}
      </DashboardLayout>
    ),
  },
  "mzizi-sidebar": {
    places: ["header", "footer"],
    stays: ['a[href="/"]'],
    draw: (part) => (
      <SidebarProvider>
        <MziziSidebar sections={sections} header={part.header} footer={part.footer} />
      </SidebarProvider>
    ),
  },
  "mzizi-sidebar with the app's mark": {
    places: ["logo"],
    stays: ['a[href="/"]'],
    draw: (part) => (
      <SidebarProvider>
        <MziziSidebar sections={sections} appName="Events" logo={part.logo} />
      </SidebarProvider>
    ),
  },
  "mzizi-header": {
    places: ["logo", "actions"],
    stays: ['a[href="/"]'],
    draw: (part) => (
      <MziziHeader appName="Events" sidebarTrigger="never" logo={part.logo} actions={part.actions} />
    ),
  },
  "mzizi-detail-layout": {
    places: ["metadata", "actions", "aside", "bottomCta", "page"],
    stays: ["beside it", "h1"],
    draw: ({ page: own, ...rest }) => (
      <DetailLayout title="Harare Jazz" {...rest}>
        {page({ page: own })}
      </DetailLayout>
    ),
  },
  "mzizi-detail-page": {
    places: ["relatedItems", "page"],
    stays: ["beside it"],
    draw: (part) => (
      <MziziDetailPage relatedTitle="More like this" relatedItems={part.relatedItems}>
        {page(part)}
      </MziziDetailPage>
    ),
  },
  "mzizi-reading-page": {
    places: ["header", "nav", "page"],
    stays: ["beside it", "h1", "main"],
    draw: (part) => (
      <MziziReadingPage title="Privacy" header={part.header} nav={part.nav}>
        {page(part)}
      </MziziReadingPage>
    ),
  },
  "mzizi-page": {
    places: ["page"],
    stays: ["beside it", "h1"],
    draw: (part) => <MziziPage heading="Events">{page(part)}</MziziPage>,
  },
  "mzizi-create-page": {
    places: ["coverSlot", "page"],
    stays: ["beside it", "button"],
    draw: (part) => (
      <MziziCreatePage title="New event" onSubmit={() => {}} coverSlot={part.coverSlot}>
        {page(part)}
      </MziziCreatePage>
    ),
  },
  "mzizi-auth-layout": {
    places: ["page"],
    stays: ['[data-slot="mzizi-auth-layout"]'],
    draw: (part) => <MziziAuthLayout>{part.page}</MziziAuthLayout>,
  },
  "mzizi-settings-page": {
    places: ["page"],
    stays: ["beside it", "h1", "button"],
    draw: (part) => (
      <MziziSettingsPage sections={[{ id: "general", label: "General", icon: <House /> }]}>{page(part)}</MziziSettingsPage>
    ),
  },
  "mzizi-profile-page-layout": {
    places: ["card", "page"],
    stays: ["beside it", '[role="tablist"]'],
    draw: (part) => (
      <MziziProfilePageLayout tabs={tabs} card={part.card ?? null}>
        {page(part)}
      </MziziProfilePageLayout>
    ),
  },
  "mzizi-tv-nav": {
    places: ["sidebarHeader", "page"],
    stays: ["beside it", '[data-slot="tv-nav-bar"] a'],
    draw: (part) => (
      <MziziTvNav items={tv} sidebarItems={tv} activeId="home" sidebarHeader={part.sidebarHeader}>
        {page(part)}
      </MziziTvNav>
    ),
  },
  "mzizi-tv-settings": {
    places: ["page"],
    stays: ["beside it", "h1", '[data-slot="tv-settings-section"]'],
    draw: (part) => (
      <MziziTvSettings
        sections={[{ id: "sound", label: "Sound", icon: House }]}
        activeSection="sound"
        onSectionChange={() => {}}
        onClose={() => {}}
      >
        {page(part)}
      </MziziTvSettings>
    ),
  },
  "mzizi-mini-app-runtime": {
    places: ["page"],
    stays: ['[data-slot="mzizi-mini-app-runtime"]'],
    draw: (part) => (
      <MziziMiniAppRuntime config={{ id: "events", name: "Events" } as never} state="mounted">
        {part.page}
      </MziziMiniAppRuntime>
    ),
  },
}

const mounted: Root[] = []
let reports: string[]
let stop: () => void

function render(ui: React.ReactNode) {
  const box = document.body.appendChild(document.createElement("div"))
  const root = createRoot(box, { onCaughtError: () => {} })
  mounted.push(root)
  act(() => root.render(ui))
  return { box, rerender: (next: React.ReactNode) => act(() => root.render(next)) }
}
const find = (box: Element, what: string) =>
  box.querySelector(/^[a-z ]+$/i.test(what) && !["main", "h1", "button"].includes(what) ? `[data-part="${what}"]` : what)

beforeEach(() => {
  reports = []
  stop = onSectionError(({ section }) => reports.push(section))
  vi.spyOn(log, "error").mockImplementation(() => {})
  vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener() {}, removeEventListener() {} }))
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

describe.each(Object.entries(LAYOUTS))("%s", (_name, { places, stays = [], draw }) => {
  const whole = () => Object.fromEntries(places.map((place) => [place, <Ok key={place} name={place} />]))

  it("draws every place, and no failure, while nothing fails", () => {
    const { box } = render(draw(whole()))
    for (const what of [...places, ...stays]) expect(find(box, what), what).not.toBeNull()
    expect(reports).toEqual([])
    expect(box.querySelector('[data-slot="section-error-boundary"]')).toBeNull()
  })

  it.each(places)("stays up when its %s fails", (place) => {
    const { box } = render(draw({ ...whole(), [place]: <Broken /> }))
    for (const what of [...places.filter((p) => p !== place), ...stays])
      expect(find(box, what), what).not.toBeNull()
    expect(reports).toHaveLength(1)
    expect(box.textContent).not.toContain("postgres")
  })
})

describe("there is still a way on", () => {
  it("app-shell draws its top bar where the app's header failed, so the menu opens", () => {
    const { box } = render(
      <AppShell header={<Broken />} nav={<Ok name="nav" />}>
        <Ok name="page" />
      </AppShell>
    )
    const menu = box.querySelector('[data-slot="topbar-menu"]')
    expect(menu?.getAttribute("popovertarget")).toBe(box.querySelector('[data-slot="app-sidebar"]')?.id)
  })

  it("the dashboard keeps its places as plain links where the sidebar failed, and leaves out a locked one", () => {
    const { box } = render(
      <DashboardLayout
        appName="Events"
        sidebarSections={[
          {
            items: [
              { label: "Home", href: "/", icon: BrokenIcon },
              { label: "Admin", href: "/admin", icon: House, locked: "Super admins only" },
            ],
          },
        ]}
      >
        <Ok name="page" />
      </DashboardLayout>
    )
    expect(find(box, "page")).not.toBeNull()
    expect(box.querySelector('[data-slot="dashboard-menu-failed"] a[href="/"]')?.textContent).toBe("Home")
    expect(box.querySelector('a[href="/admin"]')).toBeNull()
    expect(reports).toEqual(["Menu"])
  })

  it("the dashboard keeps the button that opens the sidebar where the header or the bottom menu failed", () => {
    const { box } = render(
      <DashboardLayout
        appName="Events"
        sidebarSections={sections}
        icons={{ action: { icon: BrokenIcon, label: "Create", href: "/new" } }}
        bottomNav={[{ id: "home", label: "Home", href: "/", icon: BrokenIcon }]}
      >
        <Ok name="page" />
      </DashboardLayout>
    )
    expect(find(box, "page")).not.toBeNull()
    expect(box.querySelector('[data-slot="dashboard-header-failed"] [data-sidebar="trigger"]')).not.toBeNull()
    expect(reports.sort()).toEqual(["Bottom menu", "Header"])
  })
})

describe("one row in a feed", () => {
  it("leaves the other rows", () => {
    const { box } = render(
      <MziziFeedPage
        title="Events"
        items={[{ id: "a" }, { id: "b" }, { id: "c" }]}
        renderItem={(item) => {
          if (item.id === "b") throw new Error("no date")
          return <Ok name={item.id} />
        }}
      />
    )
    expect(find(box, "a")).not.toBeNull()
    expect(find(box, "c")).not.toBeNull()
    expect(reports).toEqual(["This item"])
  })
})

describe("a list whose rows have no id", () => {
  const Row = ({ slug }: { slug: string }) => {
    if (slug === "bad") throw new Error("no date")
    return <input data-part={slug} />
  }
  const feed = (slugs: string[]) => (
    <MziziFeedPage title="Events" items={slugs} renderItem={(slug) => <Row key={slug} slug={slug} />} />
  )
  it("keeps each row, and what was typed in it, when one is added above", () => {
    const { box, rerender } = render(feed(["a", "b"]))
    const a = find(box, "a")
    rerender(feed(["new", "a", "b"]))
    expect(find(box, "a")).toBe(a)
  })
  it("doesn't leave one row's failure on the row that takes its place", () => {
    const { box, rerender } = render(feed(["a", "bad"]))
    rerender(feed(["a", "good"]))
    expect(find(box, "good")).not.toBeNull()
    expect(box.querySelector('[data-slot="section-error-boundary"]')).toBeNull()
  })
})

describe("what failed in one step is not the next step's", () => {
  it("clears with the step of a form", () => {
    const at = (step: number) => (
      <MziziCreatePage title="New event" currentStep={step} totalSteps={2}>
        {step === 2 ? <Broken /> : <Ok name="first" />}
      </MziziCreatePage>
    )
    const { box, rerender } = render(at(2))
    rerender(at(1))
    expect(find(box, "first")).not.toBeNull()
  })
})

describe("what failed in one tab is not the next tab's", () => {
  it("clears with the tab, where the address stays", () => {
    const at = (tab: string) => (
      <MziziProfilePageLayout tabs={tabs} activeTab={tab} card={<Ok name="card" />}>
        {tab === "you" ? <Broken /> : <Ok name="apps" />}
      </MziziProfilePageLayout>
    )
    const { box, rerender } = render(at("you"))
    expect(box.querySelector('[data-slot="section-error-boundary"]')).not.toBeNull()
    rerender(at("apps"))
    expect(find(box, "apps")).not.toBeNull()
  })
})
