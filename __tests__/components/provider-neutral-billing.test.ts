/**
 * Provider-neutral billing (mzizi-registry#569; owner, 2026-10-24: "mzizi is not
 * an internal architecture it's also public so mzizi should never limit to our
 * providers"). The money module and the components built on it name no payment
 * provider, no platform token and no brand, and default no currency and no
 * locale: the caller always passes both.
 */
import { readFileSync } from "node:fs"
import path from "node:path"
import { createElement } from "react"
import { renderToStaticMarkup } from "react-dom/server"
import { describe, expect, it } from "vitest"

import { OrderSummary } from "@/components/registry/n2-primitives/order-summary"
import { PAYMENT_STATES, paymentState } from "@/components/registry/n2-primitives/payment-parts"

import CASES from "../fixtures/money.cases.json"
import { type CurrencyDisplay, currencyDigits, formatMoney, isCurrencyCode, moneyValue } from "@/components/registry/n2-primitives/money"

const ROOT = path.resolve(__dirname, "../..")
const FILES = [
  "components/registry/n2-primitives/money.ts",
  "components/registry/n2-primitives/app-money.astro",
  "components/registry/n2-primitives/app-money.tsx",
  "components/registry/n6-pages/app-plan-summary.astro",
  "components/registry/n6-pages/app-plan-summary.tsx",
  "components/registry/n2-primitives/money.rs",
  "components/registry/n2-primitives/payment-parts.ts",
  ...["order-summary", "payment-method-picker", "payment-status", "payment-receipt"].flatMap((name) =>
    ["astro", "tsx", "rs"].map((ext) => `components/registry/n2-primitives/${name}.${ext}`),
  ),
]
/** Its deprecated props keep the default they had: an app that passes them gets what it got before. */
const LEGACY = "components/registry/n2-primitives/order-summary.tsx"
/** Comments explain the rule, so they are stripped before the scan. */
const code = (f: string) =>
  readFileSync(path.join(ROOT, f), "utf8")
    .replace(/\/\*[\s\S]*?\*\//g, "")
    .replace(/^\s*\/\/.*$/gm, "")

describe("no provider, no token, no default currency", () => {
  it.each(FILES)("%s names no payment provider, platform token or brand", (f) => {
    expect(code(f)).not.toMatch(/ecocash|onemoney|innbucks|paynow|m-?pesa|stripe|paypal|nyuchi|mukoko|\bMXT\b|\bMIT\b|\bNST\b|\bNHC\b/i)
  })

  it.each(FILES)("%s defaults no currency and no locale", (f) => {
    const source = f === LEGACY ? code(f).split("function LegacyOrder(")[0] : code(f)
    expect(source).not.toMatch(/\b(?:currency|locale)\s*(?:=|\?\?|\|\|)\s*["']/)
  })
})

describe("money", () => {
  it("formats minor units with the currency's own digits", () => {
    expect(moneyValue({ amountMinor: 1250, currency: "USD" })).toBe("12.50")
    expect(moneyValue({ amountMinor: 1235, currency: "JPY" })).toBe("1235")
    expect(moneyValue({ amountMinor: 1500, currency: "KWD" })).toBe("1.500")
    expect(currencyDigits("XOF")).toBe(0)
  })

  it("is exact for negative and very large amounts", () => {
    expect(moneyValue({ amountMinor: -5, currency: "USD" })).toBe("-0.05")
    expect(moneyValue({ amountMinor: BigInt("123456789012345678901"), currency: "ZAR" })).toBe("1234567890123456789.01")
  })

  it("formats for the locale it is given", () => {
    expect(formatMoney({ amountMinor: 1250, currency: "USD" }, "en-US")).toBe("$12.50")
    expect(formatMoney({ amountMinor: 150000, currency: "ZWG" }, "en-ZW", "code")).toContain("1,500.00")
  })

  it("writes every case the Rust build is held to", () => {
    for (const [locale, currency, amountMinor, display, value, formatted] of CASES.cases as [string, string, number, CurrencyDisplay, string, string][]) {
      const money = { amountMinor, currency }
      expect([moneyValue(money), formatMoney(money, locale, display)], `${locale} ${currency}`).toEqual([value, formatted])
    }
  })

  it("takes the minor unit from ISO 4217, not from how a currency is usually written", () => {
    for (const [code, digits] of Object.entries(CASES.digits)) expect(currencyDigits(code), code).toBe(digits)
    for (const code of ["USD", "ZWG", "COP", "SOS", "PKR"]) expect(currencyDigits(code), code).toBe(2)
    expect(moneyValue({ amountMinor: 1250, currency: "COP" })).toBe("12.50")
  })

  it("refuses a code that is not ISO 4217 and an amount that is not an integer", () => {
    expect(isCurrencyCode("usd")).toBe(false)
    expect(() => formatMoney({ amountMinor: 1, currency: "usd" }, "en")).toThrow(RangeError)
    expect(() => formatMoney({ amountMinor: 1, currency: "" }, "en")).toThrow(RangeError)
    expect(() => moneyValue({ amountMinor: 12.5, currency: "USD" })).toThrow(RangeError)
  })
})

describe("a payment's state", () => {
  it("is not confirmed when its word is not a state, and never failed", () => {
    for (const word of ["", "settling", "FAILED", "toString", "__proto__"]) expect(paymentState(word), word).toBe("unconfirmed")
    for (const state of Object.keys(PAYMENT_STATES)) expect(paymentState(state)).toBe(state)
    expect(JSON.stringify(PAYMENT_STATES.unconfirmed)).not.toMatch(/fail/i)
  })

  it("has the picture and the words the Rust build has", () => {
    const rust = readFileSync(path.join(ROOT, "components/registry/n2-primitives/payment-status.rs"), "utf8")
    for (const { icon, title, message } of Object.values(PAYMENT_STATES))
      for (const word of [icon, title, message]) expect(rust).toContain(`"${word}"`)
  })
})

describe("OrderSummary's deprecated props", () => {
  it("draw what they drew before the contract", () => {
    const html = renderToStaticMarkup(
      createElement(OrderSummary, { items: [{ label: "Ticket", amount: 12.5 }], total: 12.5, className: "mine" }),
    )
    expect(html).toMatch(/^<div data-slot="order-summary" data-portal="[^"]+" class="flex flex-col gap-3 mine">/)
    expect(html.match(/12\.50/g)).toHaveLength(2)
  })
})
