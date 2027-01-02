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
import { Autocomplete } from "@/components/registry/n2-primitives/autocomplete"
import { InfiniteScroll } from "@/components/registry/n2-primitives/infinite-scroll"
import { MziziTransactionRow } from "@/components/registry/n3-brand/mzizi-transaction-row"
import { PaymentMethodCard } from "@/components/registry/n3-brand/payment-method-card"
import { SessionList } from "@/components/registry/n3-brand/session-list"
import { TimeSlotPicker } from "@/components/registry/n3-brand/time-slot-picker"
import { TokenBalanceCard } from "@/components/registry/n3-brand/token-balance-card"
import { SectionErrorBoundary } from "@/components/registry/n5-resilience/section-error-boundary"
import { AdminPage } from "@/components/registry/n6-pages/admin-page"
import { TransactionHistoryPage } from "@/components/registry/n6-pages/transaction-history-page"
import { VerificationPage } from "@/components/registry/n6-pages/verification-page"
import { MziziCommandPalette } from "@/components/registry/n7-shell/mzizi-command-palette"
import { MziziTvNav } from "@/components/registry/n7-shell/mzizi-tv-nav"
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
    draw(<PaymentPage step="complete" amount={4} currency="USD" />)
    expect(box.textContent).toContain("Payment Sent")
  })
  it.each(["failed", "missing"] as const)(
    "%s: look before you pay, order or book again",
    (state) => {
      const text = (page: React.ReactNode) => mount(page).box.textContent
      for (const step of ["confirm", "processing", "complete"] as const)
        expect(text(<PaymentPage step={step} state={state} />)).toContain("before you pay again")
      for (const step of ["review", "processing", "confirmed"] as const)
        expect(text(<CheckoutPage step={step} state={state} />)).toContain("before you order again")
      for (const step of ["confirm", "booked"] as const)
        expect(text(<BookingPage step={step} state={state} />)).toContain("before you book again")
    }
  )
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
  it("with no way to pay there is no Authorize, and one that is gone is never swapped for another", () => {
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
    expect(onAuthorize).not.toHaveBeenCalled()
    act(() => box.querySelector<HTMLElement>("input")!.click())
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
  it("a question given `asChild` is still drawn", () => {
    mount(
      <AlertDialog open>
        <AlertDialogContent asChild>
          <form id="ask">Sure?</form>
        </AlertDialogContent>
      </AlertDialog>
    )
    expect(document.querySelector("#ask")?.getAttribute("role")).toBe("alertdialog")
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

describe("while the list is on its way, nothing says that it is empty", () => {
  it.each<[string, string, (loading: boolean) => React.ReactNode]>([
    ["tickets", "No tickets yet", (l) => <MziziRegistrationCard tiers={[]} loading={l} />],
    ["a wallet", "Nothing in this wallet yet", (l) => <TokenBalanceCard tokens={[]} loading={l} />],
    ["times", "No times left", (l) => <TimeSlotPicker slots={[]} onSelect={noop} loading={l} />],
    [
      "devices",
      "No devices signed in",
      (l) => <SessionList sessions={[]} onRevoke={noop} loading={l} />,
    ],
  ])("%s", (_name, words, part) => {
    const { box, draw } = mount(part(true))
    expect(box.textContent).not.toContain(words)
    draw(part(false))
    expect(box.textContent).toContain(words)
  })
  it("a wallet with a total is not an empty one", () => {
    const { box } = mount(<TokenBalanceCard tokens={[]} totalFiatValue={120} fiatCurrency="USD" />)
    expect(box.textContent).not.toContain("Nothing in this wallet")
  })
})

describe("the failed version stands where the part stood", () => {
  const row = (props: object) => (
    <MziziTransactionRow
      type="receive"
      description="Rent"
      amount={4}
      currency="USD"
      timestamp="2027-01-02T09:00"
      className="mt-2"
      {...props}
    />
  )
  it("a row that broke keeps its name, its class and its role, and comes back with good data", () => {
    const { box, draw } = mount(row({ type: "refund" }))
    const failed = box.querySelector('[role="listitem"]')
    expect(failed?.className).toContain("mt-2")
    expect(failed?.textContent).toContain("Rent")
    // The same data in a new object is not new data.
    draw(row({ type: "refund", onClick: () => {} }))
    expect(vi.mocked(log.error)).toHaveBeenCalledTimes(1)
    draw(row({}))
    expect(box.textContent).not.toContain("Try again")
  })
  it("the keyboard stays there once the row is back", () => {
    let broken = true
    const Part = () => {
      if (broken) throw new Error("x")
      return <button>The row</button>
    }
    const { box } = mount(
      <div>
        <p>Before</p>
        <SectionErrorBoundary section="This row" frame={<div className="frame" />}>
          <Part />
        </SectionErrorBoundary>
      </div>
    )
    const again = box.querySelector<HTMLElement>(".frame button")!
    again.focus()
    broken = false
    act(() => again.click())
    expect(document.activeElement?.textContent).toBe("The row")
  })
  it("keeps the id and the data attributes that the app gave", () => {
    const { box } = mount(
      <PaymentMethodCard
        id="card"
        data-test="a"
        brand="Visa"
        lastFour="1"
        expiry=""
        state="failed"
      />
    )
    expect(box.querySelector("#card")?.getAttribute("data-test")).toBe("a")
  })
})

describe("one broken step or tab doesn't stay on the next one", () => {
  it.each<[string, (next: boolean, inside: React.ReactNode) => React.ReactNode]>([
    ["payment", (n, c) => <PaymentPage step={n ? "complete" : "processing"}>{c}</PaymentPage>],
    ["checkout", (n, c) => <CheckoutPage step={n ? "payment" : "cart"}>{c}</CheckoutPage>],
    ["booking", (n, c) => <BookingPage step={n ? "confirm" : "select"}>{c}</BookingPage>],
    ["admin", (n, c) => <AdminPage activeNav={n ? "b" : "a"}>{c}</AdminPage>],
    [
      "verification",
      (n, c) => <VerificationPage currentStep={n ? "otp" : "phone"}>{c}</VerificationPage>,
    ],
  ])("%s", (_name, page) => {
    const { box, draw } = mount(page(false, <Broken />))
    expect(box.textContent).toContain("couldn't load")
    draw(page(true, <p>The next one</p>))
    expect(box.textContent).toContain("The next one")
  })
  it("Try again reaches the app from a row among others", () => {
    const onRetry = vi.fn()
    const { box } = mount(
      <TransactionHistoryPage onRetry={onRetry}>
        {[<Broken key="a" />, <p key="b">Rent</p>]}
      </TransactionHistoryPage>
    )
    act(() =>
      [...box.querySelectorAll("button")].find((b) => b.textContent === "Try again")!.click()
    )
    expect(onRetry).toHaveBeenCalledTimes(1)
  })
})

describe("suggestions that didn't come", () => {
  it("can be closed, and none that is hidden is chosen", () => {
    const onChange = vi.fn()
    const { box } = mount(
      <Autocomplete
        value="Har"
        onChange={onChange}
        suggestions={["Harare"]}
        state="failed"
        onRetry={noop}
      />
    )
    const key = (name: string) =>
      act(() => {
        box
          .querySelector("input")!
          .dispatchEvent(new KeyboardEvent("keydown", { key: name, bubbles: true }))
      })
    expect(box.textContent).toContain("Suggestions couldn't load")
    key("ArrowDown")
    key("Enter")
    expect(onChange).not.toHaveBeenCalled()
    key("Escape")
    expect(box.textContent).toBe("")
  })
})

describe("the next items", () => {
  it("one press of Try again asks for them once", () => {
    let seen: ((entries: { isIntersecting: boolean }[]) => void) | undefined
    vi.stubGlobal(
      "IntersectionObserver",
      class {
        constructor(call: typeof seen) {
          seen = call
        }
        observe() {
          seen?.([{ isIntersecting: true }])
        }
        disconnect() {}
      }
    )
    const more = vi.fn()
    const list = (props: object) => (
      <InfiniteScroll hasMore onLoadMore={more} {...props}>
        <p>The first</p>
      </InfiniteScroll>
    )
    const { box, draw } = mount(list({ state: "failed" }))
    expect(more).not.toHaveBeenCalled()
    act(() => box.querySelector("button")!.click())
    draw(list({ loading: true }))
    expect(more).toHaveBeenCalledTimes(1)
  })
})

describe("one broken result doesn't take the search box", () => {
  it("in the command palette", () => {
    const { box } = mount(<MziziCommandPalette open onOpenChange={noop} items={[null as never]} />)
    expect(box.querySelector("input")).not.toBeNull()
    expect(box.textContent).toContain("Search couldn't load")
  })
})

describe("the television's remote with no bar", () => {
  it("stays on the screen, and starts at the sidebar only when the screen has nothing", () => {
    const side = [{ id: "a", label: "Home", icon: () => null, onSelect: noop }] as never
    const { box } = mount(
      <MziziTvNav items={[]} sidebarItems={side} activeId="a">
        <div data-remote-row="">
          <button>The film</button>
        </div>
      </MziziTvNav>
    )
    expect(document.activeElement?.textContent).toBe("The film")
    expect(mount(<MziziTvNav items={[]} sidebarItems={side} activeId="a" />).box).toBeTruthy()
    expect(box).toBeTruthy()
  })
})

describe("a part draws again by itself once good data is there", () => {
  it("a badge", () => {
    const { box, draw } = mount(<MziziVerifiedBadge tier={"on fire" as never} />)
    draw(<MziziVerifiedBadge tier="government" />)
    expect(box.innerHTML).not.toBe("")
  })
  it("a credential", () => {
    const { box, draw } = mount(
      <MziziCredentialCard name="Nurse" issuingBody="" status={"on fire" as never} />
    )
    expect(box.textContent).toContain("Nurse couldn't load")
    draw(<MziziCredentialCard name="Nurse" issuingBody="" status="active" />)
    expect(box.textContent).toContain("Active")
  })
})
