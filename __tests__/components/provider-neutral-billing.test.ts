/**
 * Provider-neutral billing (mzizi-registry#569; owner, 2026-10-24: "mzizi is not
 * an internal architecture it's also public so mzizi should never limit to our
 * providers"). The money module and the components built on it name no payment
 * provider, no platform token and no brand, and guess no currency and no
 * locale. An amount with no currency of its own takes that of the country it is
 * priced in (owner, 2027-01-02: "every currency should be displayed based on the
 * country"), and one that has its own keeps it.
 */
import { readFileSync } from "node:fs"
import path from "node:path"
import { createElement } from "react"
import { renderToStaticMarkup } from "react-dom/server"
import { afterEach, describe, expect, it } from "vitest"

import { OrderSummary } from "@/components/registry/n3-brand/order-summary"
import { PaymentMethodCard } from "@/components/registry/n3-brand/payment-method-card"
import {
  INVOICE_STATES,
  PAYMENT_STATES,
  PLAN_PER,
  SUBSCRIPTION_STATES,
  USAGE_WORDS,
  invoiceState,
  paymentState,
  subscriptionState,
  usageState,
} from "@/components/registry/n3-brand/payment-parts"

import CASES from "../fixtures/money.cases.json"
import {
  type CurrencyDisplay,
  appCountry,
  currencyDigits,
  currencyOf,
  formatMoney,
  isCurrencyCode,
  localeIn,
  moneyValue,
  requireCurrency,
  setAppCountry,
} from "@/components/registry/n3-brand/money"
import { draw } from "@/components/registry/n2-primitives/mzizi-part"

const ROOT = path.resolve(__dirname, "../..")
const FILES = [
  "components/registry/n3-brand/money.ts",
  "components/registry/n3-brand/app-money.astro",
  "components/registry/n3-brand/app-money.tsx",
  "components/registry/n3-brand/app-plan-summary.astro",
  "components/registry/n3-brand/app-plan-summary.tsx",
  "components/registry/n3-brand/money.rs",
  "components/registry/n3-brand/payment-parts.ts",
  ...["order-summary", "payment-method-picker", "payment-status", "payment-receipt", "payment-method-card", "subscription-status", "invoice", "plan-picker", "usage-meter"].flatMap((name) =>
    ["astro", "tsx", "rs"].map((ext) => `components/registry/n3-brand/${name}.${ext}`),
  ),
]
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
    expect(code(f)).not.toMatch(/\b(?:currency|locale)\s*(?:=|\?\?|\|\|)\s*["']/)
  })
})

describe("a country says the currency", () => {
  afterEach(() => setAppCountry(null))

  it("writes an amount as its country does, like the Rust build", () => {
    for (const [country, currency, language, locale, amountMinor, formatted] of CASES.countries as [string, string, string, string, number, string][]) {
      expect(currencyOf(country), country).toBe(currency)
      expect(localeIn(language, country), country).toBe(locale)
      expect(formatMoney({ amountMinor, currency }, locale), country).toBe(formatted)
    }
    for (const no of ["", "Z", "ZZ", "ZWE", "4W", "Zimbabwe"]) expect(currencyOf(no), no).toBeUndefined()
    for (const own of ["en-US", "es-419", "x-test"]) expect(localeIn(own, "ZW"), own).toBe(own)
    expect(localeIn("sn-Latn", "ZW")).toBe("sn-Latn-ZW")
  })

  it("has the list the Rust build has", () => {
    const text = (f: string, at: RegExp) => code(`components/registry/n3-brand/${f}`).match(at)![1]!.replace(/["+\\]/g, "").split(/\s+/).filter(Boolean)
    const ts = text("money.ts", /COUNTRIES =([\s\S]*?)\n\n/)
    expect(ts).toEqual(text("money.rs", /COUNTRIES: &str =([\s\S]*?);/))
    const countries = ts.flatMap((row) => row.slice(3).match(/../g)!)
    expect(new Set(countries).size).toBe(countries.length)
    expect(ts.every((row) => isCurrencyCode(row.slice(0, 3)) && row.length % 2 === 1)).toBe(true)
  })

  it("keeps an amount's own currency, whatever the country", () => {
    setAppCountry("ZW")
    expect(requireCurrency("ZWG", "x", "currency", "ZW")).toBe("ZWG")
    expect(requireCurrency("ZAR", "x")).toBe("ZAR")
  })

  it("takes the country passed in, then the app's own, and then asks", () => {
    expect(() => requireCurrency(undefined, "x")).toThrow("x: `currency` is missing")
    setAppCountry("zw")
    expect(appCountry()).toBe("ZW")
    expect(requireCurrency(undefined, "x")).toBe("USD")
    expect(requireCurrency("", "x", "currency", "SG")).toBe("SGD")
    expect(() => requireCurrency(undefined, "x", "currency", "Zimbabwe")).toThrow('x: "Zimbabwe" is not a country')
  })

  it("is set once, because it is the app's country and not the reader's", () => {
    expect(() => setAppCountry("Zimbabwe")).toThrow(RangeError)
    setAppCountry("ZW")
    setAppCountry("ZW")
    expect(() => setAppCountry("ZA")).toThrow(/already/)
  })

  it("reaches a part that is drawn in Rust", () => {
    const card = () => draw("mzizi-ticket-card", { title: "Fair", priceMinor: 1500, locale: "en" })
    expect(card).toThrow(/currency is missing/)
    setAppCountry("ZW")
    expect(card()).toContain("US$15.00")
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
    const rust = readFileSync(path.join(ROOT, "components/registry/n3-brand/payment-status.rs"), "utf8")
    for (const { icon, title, message } of Object.values(PAYMENT_STATES))
      for (const word of [icon, title, message]) expect(rust).toContain(`"${word}"`)
  })
})

describe("a plan's states", () => {
  const rust = (name: string) => readFileSync(path.join(ROOT, `components/registry/n3-brand/${name}.rs`), "utf8")

  it("is not checked when its word is not a state, and never ended", () => {
    for (const word of ["", "incomplete", "EXPIRED", "none", "toString", "__proto__"]) expect(subscriptionState(word), word).toBe("unconfirmed")
    for (const state of Object.keys(SUBSCRIPTION_STATES)) expect(subscriptionState(state)).toBe(state)
    expect(JSON.stringify(SUBSCRIPTION_STATES.unconfirmed)).not.toMatch(/ended|expired/i)
  })

  it("an invoice in a state nobody knows has none", () => {
    for (const word of [undefined, "", "uncollectible", "toString"]) expect(invoiceState(word)).toBeUndefined()
    for (const state of Object.keys(INVOICE_STATES)) expect(invoiceState(state)).toBe(state)
  })

  it("has the pictures and the words the Rust builds have", () => {
    const status = rust("subscription-status")
    for (const [slug, words] of Object.entries(SUBSCRIPTION_STATES))
      for (const word of [slug, ...Object.values(words)]) expect(status).toContain(`"${word}"`)
    for (const [slug, word] of Object.entries(INVOICE_STATES)) for (const w of [slug, word]) expect(rust("invoice")).toContain(`"${w}"`)
    for (const word of Object.values(PLAN_PER)) expect(rust("plan-picker")).toContain(`"${word}"`)
    for (const word of Object.values(USAGE_WORDS).filter(Boolean)) expect(rust("usage-meter")).toContain(`"${word}"`)
  })

  it("a limit is near from four fifths of it, and none is never near", () => {
    const cases: [number, number | undefined, string][] = [
      [7, 10, "ok"], [8, 10, "near"], [10, 10, "full"], [11, 10, "over"], [0, 0, "full"], [1, 0, "over"], [9, undefined, "ok"], [9, NaN, "ok"], [9, -1, "ok"],
    ]
    for (const [value, max, state] of cases) expect(usageState(value, max), `${value} of ${max}`).toBe(state)
  })
})

describe("PaymentMethodCard's deprecated props", () => {
  it("draw what they drew before the contract", () => {
    const html = renderToStaticMarkup(createElement(PaymentMethodCard, { brand: "Blue Bank", lastFour: "4242", expiry: "04/28", className: "mine" }))
    expect(html).toMatch(/^<div data-slot="payment-method-card" role="article" class="[^"]*mine">/)
    expect(html).toContain("•••• •••• •••• 4242")
  })
})

describe("OrderSummary's deprecated props", () => {
  it("draw what they drew before the contract", () => {
    const html = renderToStaticMarkup(
      createElement(OrderSummary, { items: [{ label: "Ticket", amount: 12.5 }], total: 12.5, currency: "USD", className: "mine" }),
    )
    expect(html).toMatch(/^<div data-slot="order-summary" data-portal="[^"]+" class="[^"]* mine">/)
    expect(html.match(/12\.50/g)).toHaveLength(2)
  })
})
