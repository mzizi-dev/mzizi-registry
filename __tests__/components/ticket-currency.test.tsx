import * as React from "react"
import { act } from "react"
import { createRoot } from "react-dom/client"
import { renderToStaticMarkup } from "react-dom/server"
import { describe, expect, it, vi } from "vitest"
import { MziziRegistrationCard } from "@/components/registry/n3-brand/mzizi-registration-card"
import { MziziRSVPButton } from "@/components/registry/n3-brand/mzizi-rsvp-button"

const announce = vi.hoisted(() => vi.fn())
vi.mock("@/lib/harness", () => ({
  useMziziHarness: () => ({ motion: { prefersReduced: true }, announce }),
}))

function text(node: React.ReactElement) {
  const el = document.createElement("div")
  el.innerHTML = renderToStaticMarkup(node)
  return el.textContent ?? ""
}

describe("ticket controls", () => {
  it.each(["ZAR", "JPY", "KWD"])("uses %s on a ticket, its total and the RSVP button", (currency) => {
    const locale = "en-ZW"
    const format = new Intl.NumberFormat(locale, { style: "currency", currency })
    const tiers = [{ id: "adult", name: "Adult", price: 12 }]
    const card = text(<MziziRegistrationCard tiers={tiers} quantity={3} currency={currency} locale={locale} />)
    expect(card).toContain(format.format(12))
    expect(card).toContain(format.format(36))
    expect(text(<MziziRSVPButton price={12} currency={currency} locale={locale} />)).toContain(format.format(12))
  })

  it("has no default currency, and keeps free admission and already formatted prices", () => {
    expect(() => text(<MziziRSVPButton price={12} />)).toThrow(/mzizi-rsvp-button: `currency` is missing/)
    expect(() => text(<MziziRegistrationCard tiers={[{ id: "adult", name: "Adult", price: 12 }]} />)).toThrow(
      /mzizi-registration-card: `currency` is missing/,
    )
    expect(text(<MziziRSVPButton price={0} />)).toContain("Free")
    expect(text(<MziziRegistrationCard tiers={[{ id: "free", name: "Free entry", price: 0 }]} />)).toContain("Free")
    expect(text(<MziziRSVPButton price={0} currency="KES" />)).toContain("Free")
    expect(text(<MziziRSVPButton price="Donation" currency="KES" />)).toContain("Donation")
    expect(text(<MziziRSVPButton price={12} currency="bad-code" />)).toContain("BAD-CODE 12")
  })

  it("announces a new status once, never on first render or on a repeated render", () => {
    const root = createRoot(document.createElement("div"))
    try {
      act(() => root.render(<MziziRSVPButton status="pending" />))
      expect(announce).not.toHaveBeenCalled()
      act(() => root.render(<MziziRSVPButton status="confirmed" />))
      act(() => root.render(<MziziRSVPButton status="confirmed" />))
      expect(announce).toHaveBeenCalledExactlyOnceWith("RSVP confirmed")
    } finally {
      act(() => root.unmount())
    }
  })
})
