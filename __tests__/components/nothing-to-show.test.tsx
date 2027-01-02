/**
 * What a part says when there is nothing to show, or when nobody knows: no button that leads
 * nowhere, no claim that money moved, and always a way out.
 */
import * as React from "react"
import { act } from "react"
import { createRoot, type Root } from "react-dom/client"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"

import { AlertDialog, AlertDialogContent } from "@/components/registry/n2-primitives/alert-dialog"
import { ToolbarMenu } from "@/components/registry/n2-primitives/app-toolbar-menu"
import { BatchActionBar } from "@/components/registry/n2-primitives/batch-action-bar"
import { Collapsible, CollapsibleContent } from "@/components/registry/n2-primitives/collapsible"
import {
  HoverCard,
  HoverCardContent,
  HoverCardTrigger,
} from "@/components/registry/n2-primitives/hover-card"
import { MegaMenu } from "@/components/registry/n2-primitives/mega-menu"
import { ActionMenu } from "@/components/registry/n2-primitives/mzizi-action-menu"
import { QuickActionGrid } from "@/components/registry/n2-primitives/quick-action-grid"
import { SegmentedControl } from "@/components/registry/n2-primitives/segmented-control"
import { StepProgress } from "@/components/registry/n2-primitives/step-progress"
import { Stepper } from "@/components/registry/n2-primitives/stepper"
import { Tabs, TabsContent } from "@/components/registry/n2-primitives/tabs"
import { VirtualList } from "@/components/registry/n2-primitives/virtual-list"
import { MziziBalanceDisplay } from "@/components/registry/n3-brand/mzizi-balance-display"
import { MziziCredentialCard } from "@/components/registry/n3-brand/mzizi-credential-card"
import { MziziPaymentMandateCard } from "@/components/registry/n3-brand/mzizi-payment-mandate-card"
import { MziziPaymentSummary } from "@/components/registry/n3-brand/mzizi-payment-summary"
import { MziziProfileTabs } from "@/components/registry/n3-brand/mzizi-profile-tabs"
import { MziziRegistrationCard } from "@/components/registry/n3-brand/mzizi-registration-card"
import { TimelineScrubber } from "@/components/registry/n3-brand/mzizi-timeline-scrubber"
import { MziziVerifiedBadge } from "@/components/registry/n3-brand/mzizi-verified-badge"
import { PaymentMethodPicker } from "@/components/registry/n3-brand/payment-method-picker"
import { PricingCard } from "@/components/registry/n3-brand/pricing-card"
import { BookingPage } from "@/components/registry/n6-pages/booking-page"
import { CheckoutPage } from "@/components/registry/n6-pages/checkout-page"
import { MziziSettingsPage } from "@/components/registry/n6-pages/mzizi-settings-page"
import { MziziTvSettings } from "@/components/registry/n6-pages/mzizi-tv-settings"
import { PaymentPage } from "@/components/registry/n6-pages/payment-page"
import { WalletPage } from "@/components/registry/n6-pages/wallet-page"
import { TabNav } from "@/components/registry/n7-shell/app-tab-nav"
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
let watched: Element[]
beforeEach(() => {
  watched = []
  vi.spyOn(log, "error").mockImplementation(() => {})
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe(element: Element) {
        watched.push(element)
      }
      unobserve() {}
      disconnect() {}
    }
  )
})
afterEach(() => {
  for (const root of mounted.splice(0)) act(() => root.unmount())
  document.body.innerHTML = ""
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
})

const noop = () => {}
const later = async () => {}

describe("with nothing to choose, no menu and no button that opens one", () => {
  it.each<[string, React.ReactNode]>([
    ["a toolbar menu", <ToolbarMenu label="Sort" choices={[]} />],
    ["an action menu", <ActionMenu id="a" label="Options" items={[]} />],
    ["quick actions", <QuickActionGrid actions={[]} />],
    ["a segmented control", <SegmentedControl legend="View" name="view" value="" options={[]} />],
    ["a mega menu", <MegaMenu sections={[]} />],
    ["views of a page", <TabNav tabs={[]} label="People" />],
    ["steps", <StepProgress steps={[]} currentStep={0} />],
    ["a stepper", <Stepper steps={[]} activeStep={0} />],
    ["a time slider", <TimelineScrubber steps={[]} />],
  ])("%s", (_name, part) => {
    expect(mount(part).box.innerHTML).toBe("")
  })

  it("the views say what the app gives, as in Rust", () => {
    const { box } = mount(<TabNav tabs={[]} label="People" emptyMessage="No views yet" />)
    expect(box.querySelector('[data-slot="tab-nav-empty"]')?.textContent).toBe("No views yet")
  })
  it("a selection with no actions can still be cleared", () => {
    const { box } = mount(<BatchActionBar selectedCount={2} actions={[]} onClearSelection={noop} />)
    expect(box.textContent).toContain("2")
    expect(box.querySelectorAll("button")).toHaveLength(1)
  })
})

describe("with no tabs or sections, the page still stands", () => {
  it("profile tabs", () => {
    const { box, draw } = mount(
      <MziziProfileTabs tabs={[]} activeTab="" onTabChange={noop}>
        <p>The page</p>
      </MziziProfileTabs>
    )
    expect(box.querySelector('[role="tablist"],[role="tabpanel"]')).toBeNull()
    expect(box.textContent).toBe("The page")
    draw(<MziziProfileTabs tabs={[]} activeTab="" onTabChange={noop} emptyMessage="Nothing yet" />)
    expect(box.querySelector('[data-slot="profile-tab-empty"]')?.textContent).toBe("Nothing yet")
  })
  it("settings", () => {
    const { box } = mount(
      <MziziSettingsPage sections={[]}>
        <p>The page</p>
      </MziziSettingsPage>
    )
    expect(box.querySelector("nav")).toBeNull()
    expect(box.textContent).toContain("The page")
  })
  it("settings on a television start on Close", () => {
    const { box } = mount(
      <MziziTvSettings sections={[]} activeSection="" onSectionChange={noop} onClose={noop}>
        <p>The page</p>
      </MziziTvSettings>
    )
    expect(box.querySelector("nav")).toBeNull()
    expect(document.activeElement?.textContent).toBe("Close")
  })
})

describe("money and bookings: nothing is claimed that isn't known", () => {
  it("a payment that isn't known to have gone through is never said to be sent", () => {
    const { box, draw } = mount(<PaymentPage step="complete" amount={4} state="failed" />)
    expect(box.textContent).not.toContain("Payment Sent")
    expect(box.textContent).toContain("It isn't known yet whether the money was sent.")
    draw(<PaymentPage step="processing" state="failed" />)
    expect(box.textContent).not.toContain("Processing")
    draw(<PaymentPage step="complete" amount={4} />)
    expect(box.textContent).toContain("Payment Sent")
  })
  it("an order", () => {
    const { box } = mount(<CheckoutPage step="confirmed" state="failed" />)
    expect(box.textContent).not.toContain("Order Confirmed")
    expect(box.textContent).toContain("before you order again")
  })
  it("a booking", () => {
    const { box } = mount(<BookingPage step="booked" state="failed" />)
    expect(box.textContent).not.toContain("Booking Confirmed")
    expect(box.textContent).toContain("before you book again")
  })
  it("a balance", () => {
    const { box } = mount(<MziziBalanceDisplay balance={120} state="failed" />)
    expect(box.textContent).not.toContain("120")
    expect(
      mount(<WalletPage balance={{ amount: 120, currency: "USD" }} state="failed" />).box
        .textContent
    ).not.toContain("120")
  })
  it("there is nothing to pay from where the total isn't known", () => {
    const { box } = mount(
      <MziziPaymentSummary title="Honey" items={[]} total="4" onConfirm={noop} state="failed" />
    )
    expect(box.querySelector("button")).toBeNull()
  })
  it("with no way to pay there is no Authorize, and one that comes later is the one chosen", () => {
    const onAuthorize = vi.fn(later)
    const card = (ids: string[]) => (
      <MziziPaymentMandateCard
        summary="Honey"
        amount={4}
        currency="USD"
        handlers={ids.map((id) => ({ id, label: id, kind: "card" }))}
        onAuthorize={onAuthorize}
      />
    )
    const { box, draw } = mount(card([]))
    expect(box.querySelector("button")).toBeNull()
    draw(card(["link", "cash"]))
    act(() => box.querySelectorAll<HTMLElement>("input")[1]!.click())
    draw(card(["link"]))
    act(() => box.querySelector<HTMLElement>("button")!.click())
    expect(onAuthorize).toHaveBeenCalledWith("link")
  })
  it("a form with no way to pay says so, and asks for no choice", () => {
    const { box } = mount(<PaymentMethodPicker legend="How do you want to pay?" methods={[]} />)
    expect(box.querySelector('[data-slot="payment-method-empty"]')?.textContent).toBe(
      "There is no way to pay here yet."
    )
    expect(box.querySelector("input,[data-slot=payment-method-list]")).toBeNull()
  })
  it.each([
    ["no tickets", {}],
    ["tickets that didn't come", { state: "failed" as const }],
  ])("%s leave no Register button", (_name, props) => {
    const { box } = mount(<MziziRegistrationCard tiers={[]} onSubmit={noop} {...props} />)
    expect(box.querySelector("button,[role=radiogroup]")).toBeNull()
  })
  it("a plan with no features draws no empty list, and can still be chosen", () => {
    const { box } = mount(<PricingCard name="Pro" price="$9" features={[]} />)
    expect(box.querySelector("ul")).toBeNull()
    expect(box.textContent).toContain("Get started")
  })
})

describe("trust: nobody is shown as checked by mistake", () => {
  it("a badge that can't be worked out draws nothing", () => {
    expect(mount(<MziziVerifiedBadge tier={"on fire" as never} />).box.innerHTML).toBe("")
  })
  it("a credential that didn't come claims no status", () => {
    const { box } = mount(<MziziCredentialCard name="Nurse" issuingBody="" state="failed" />)
    expect(box.textContent).not.toContain("Active")
  })
})

describe("what opens over the page", () => {
  it("a question that can't be drawn can still be closed", () => {
    const onOpenChange = vi.fn()
    mount(
      <AlertDialog open onOpenChange={onOpenChange}>
        <AlertDialogContent label="This question">
          <Broken />
        </AlertDialogContent>
      </AlertDialog>
    )
    expect(document.body.textContent).toContain("This question couldn't load")
    const close = [...document.querySelectorAll("button")].find((b) => b.textContent === "Close")
    act(() => close?.click())
    expect(onOpenChange).toHaveBeenCalledWith(false)
  })
  it("a preview says so", () => {
    mount(
      <HoverCard open>
        <HoverCardTrigger>Rudo</HoverCardTrigger>
        <HoverCardContent>
          <Broken />
        </HoverCardContent>
      </HoverCard>
    )
    expect(document.body.textContent).toContain("This preview couldn't load")
  })
  it("`asChild` still gives its props to the one thing inside", () => {
    const { box } = mount(
      <>
        <Tabs defaultValue="a">
          <TabsContent value="a" asChild>
            <section id="tab" />
          </TabsContent>
        </Tabs>
        <Collapsible open>
          <CollapsibleContent asChild>
            <section id="fold" />
          </CollapsibleContent>
        </Collapsible>
      </>
    )
    expect(box.querySelector("#tab")?.getAttribute("role")).toBe("tabpanel")
    expect(box.querySelector("#fold")?.getAttribute("data-slot")).toBe("collapsible-content")
  })
})

describe("a long list", () => {
  it("goes from loading to its rows, and then measures its box", () => {
    const list = (loading: boolean) => (
      <VirtualList loading={loading} items={["Rudo"]} itemHeight={40} renderItem={(name) => name} />
    )
    const { box, draw } = mount(list(true))
    draw(list(false))
    expect(box.textContent).toBe("Rudo")
    expect(watched).toHaveLength(1)
    draw(list(true))
    draw(list(false))
    expect(watched).toHaveLength(2)
  })
})

describe("a part draws again by itself once good data is there", () => {
  it("a credential", () => {
    const { box, draw } = mount(
      <MziziCredentialCard name="Nurse" issuingBody="" status={"on fire" as never} />
    )
    expect(box.textContent).toContain("Nurse couldn't load")
    draw(<MziziCredentialCard name="Nurse" issuingBody="" status="active" />)
    expect(box.textContent).toContain("Active")
  })
})
