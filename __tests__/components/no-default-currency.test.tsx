/**
 * No component guesses a currency, a payment provider or a platform token
 * (mzizi-registry#569, phase 2; owner, 2026-10-24: "mzizi should never limit to
 * our providers"). A part that shows an amount takes its currency from the app:
 * the type requires it, or the render stops with the name of the part and the
 * prop. It never falls back to one.
 */
import { readdirSync, readFileSync } from "node:fs"
import path from "node:path"
import * as React from "react"
import { renderToStaticMarkup } from "react-dom/server"
import { afterEach, describe, expect, it, vi } from "vitest"

import { CurrencyInput } from "@/components/registry/n2-primitives/currency-input"
import { EscrowStatus } from "@/components/registry/n3-brand/escrow-status"
import { FareCalculator } from "@/components/registry/n3-brand/fare-calculator"
import { GasEstimator } from "@/components/registry/n3-brand/gas-estimator"
import { MobileMoneySelector } from "@/components/registry/n3-brand/mobile-money-selector"
import { RevenueDashboardWidget } from "@/components/registry/n3-brand/revenue-dashboard-widget"
import { RouteCard } from "@/components/registry/n3-brand/route-card"
import { SendMoneyFlow } from "@/components/registry/n3-brand/send-money-flow"
import { SplitBill } from "@/components/registry/n3-brand/split-bill"
import { TokenBalanceCard } from "@/components/registry/n3-brand/token-balance-card"
import { TokenRow } from "@/components/registry/n3-brand/token-row"
import { TransactionReceipt } from "@/components/registry/n3-brand/transaction-receipt"
import { VehicleCard } from "@/components/registry/n3-brand/vehicle-card"
import { WalletCard } from "@/components/registry/n3-brand/wallet-card"
import { MziziBalanceDisplay } from "@/components/registry/n3-brand/mzizi-balance-display"
import { MziziJobCard } from "@/components/registry/n3-brand/mzizi-job-card"
import { setAppCountry } from "@/components/registry/n3-brand/money"
import { MziziListingCard } from "@/components/registry/n3-brand/mzizi-listing-card"
import { MziziRoutePlanner } from "@/components/registry/n3-brand/mzizi-route-planner"
import { MziziTicketCard } from "@/components/registry/n3-brand/mzizi-ticket-card"
import { MziziTransactionRow } from "@/components/registry/n3-brand/mzizi-transaction-row"
import { MziziWalletGate } from "@/components/registry/n4-safety/mzizi-wallet-gate"
import { SubscriptionGate } from "@/components/registry/n4-safety/subscription-gate"
import { PaymentPage } from "@/components/registry/n6-pages/payment-page"
import { WalletPage } from "@/components/registry/n6-pages/wallet-page"

vi.mock("@/lib/harness", () => ({
  useMziziHarness: () => ({
    motion: { prefersReduced: true, staggerDelay: () => 0 },
    log: { info: () => {}, warn: () => {}, error: () => {} },
    announce: () => {},
    trackRender: () => {},
    LiveRegion: null,
  }),
}))

const ROOT = path.resolve(__dirname, "../../components/registry")
const FILES = readdirSync(ROOT, { recursive: true, encoding: "utf8" }).filter((f) => /\.(tsx|astro|ts)$/.test(f))
const code = (f: string) =>
  readFileSync(path.join(ROOT, f), "utf8")
    .replace(/\/\*[\s\S]*?\*\//g, "")
    .replace(/^\s*\/\/.*$/gm, "")

/**
 * Not payment parts, and each names a thing outside this rule. `node-status-card` and
 * `pod-storage-meter` show one network's node and storage; `ai-safety` checks what an
 * assistant says about paying in Zimbabwe. #569 lists the first two as left.
 */
const NAMES_ONE = new Set(["n3-brand/node-status-card.tsx", "n3-brand/pod-storage-meter.tsx", "n4-safety/ai-safety.tsx"])

describe("every component file", () => {
  it("defaults no currency", () => {
    const guess = /\b\w*currency(?!Display)\w*\s*(?:=|\?\?|\|\|)\s*["'][A-Za-z]/i
    expect(FILES.filter((f) => guess.test(code(f)))).toEqual([])
  })

  it("names no payment provider and no platform token", () => {
    const names = /ecocash|onemoney|innbucks|paynow|\bm-?pesa\b|\bpaypal\b|["'`\s>](?:MIT|MXT|NST|NHC)\b/i
    expect(FILES.filter((f) => names.test(code(f)) && !NAMES_ONE.has(f))).toEqual([])
  })
})

const when = "2026-12-29T10:00:00Z"
const html = (node: React.ReactElement) => renderToStaticMarkup(node)

/** Each part that shows money, with an amount and no currency. */
const PRICED: [string, (country: { country?: string }) => React.ReactElement][] = [
  ["currency-input", (at) => <CurrencyInput {...at} />],
  ["escrow-status", (at) => <EscrowStatus {...at} state="held" amount="12.00" />],
  ["fare-calculator", (at) => <FareCalculator {...at} segments={[{ label: "Harare to Mutare", amount: 12 }]} />],
  ["revenue-dashboard-widget", (at) => <RevenueDashboardWidget {...at} totalEarnings={12} />],
  ["send-money-flow", (at) => <SendMoneyFlow {...at} />],
  ["split-bill", (at) => <SplitBill {...at} totalAmount={12} participants={[]} />],
  ["transaction-receipt", (at) => <TransactionReceipt {...at} type="send" amount="12.00" txId="T1" timestamp={when} status="confirmed" />],
  ["mzizi-balance-display", (at) => <MziziBalanceDisplay {...at} balance={12} />],
  ["mzizi-transaction-row", (at) => <MziziTransactionRow {...at} type="send" amount={12} timestamp={when} />],
  ["route-card", (at) => <RouteCard {...at} routeName="1" mode="bus" from={{ name: "A" }} to={{ name: "B" }} duration={12} fare="2" />],
  ["vehicle-card", (at) => <VehicleCard {...at} name="Van" type="Van" pricePerDay="40" />],
  ["subscription-gate", (at) => <SubscriptionGate {...at} price="5" />],
  ["mzizi-job-card", (at) => <MziziJobCard {...at} title="Guide" company="Tariro Tours" salary="500" />],
  ["mzizi-route-planner", (at) => <MziziRoutePlanner {...at} origin="Harare" destination="Mutare" fare="12" />],
  ["mzizi-listing-card", (at) => <MziziListingCard {...at} title="Chair" price={12} />],
  ["mzizi-ticket-card", (at) => <MziziTicketCard {...at} eventTitle="Fair" eventDate="1 May" tierPrice={12} />],
  ["payment-page", (at) => <PaymentPage {...at} step="amount" amount={12} />],
  ["wallet-page", (at) => <WalletPage {...at} tokens={[{ symbol: "AAA", balance: 1, value: 12 }]} />],
  ["token-row", (at) => <TokenRow {...at} symbol="AAA" balance={1} value={12} />],
  ["token-balance-card", (at) => <TokenBalanceCard {...at} tokens={[]} totalFiatValue={12} />],
  ["wallet-card", (at) => <WalletCard {...at} symbol="AAA" balance={1} fiatValue={12} />],
  ["gas-estimator", (at) => <GasEstimator {...at} estimatedFee={0.1} feeUnit="AAA" fiatEquivalent="0.02" />],
]

describe("a part given an amount and no currency stops, and says which prop", () => {
  it.each(PRICED)("%s", (name, node) => {
    expect(() => html(node({}))).toThrow(new RegExp(`^${name}: \`\\w+\` is missing`))
  })

  it("a currency switch needs its own list", () => {
    expect(() => html(<CurrencyInput currency="ZAR" onCurrencyChange={() => {}} />)).toThrow(/needs `currencies`/)
    const out = html(<CurrencyInput currency="ZAR" onCurrencyChange={() => {}} currencies={["ZAR", "KES"]} />)
    expect(out).toContain('<option value="ZAR" selected="">ZAR</option><option value="KES">KES</option>')
  })
})

describe("a part given an amount and a country shows that country's currency", () => {
  afterEach(() => setAppCountry(null))

  // The first step of each of these two asks for no amount yet, so there is none to see.
  const shown = PRICED.filter(([name]) => name !== "send-money-flow" && name !== "payment-page")

  it("two parts with steps are drawn", () => {
    expect(PRICED.length - shown.length).toBe(2)
    for (const [, node] of PRICED) expect(() => html(node({ country: "ZW" }))).not.toThrow()
  })

  it.each(shown)("%s", (_, node) => {
    expect(html(node({ country: "ZW" }))).toMatch(/USD|\$/)
    expect(html(node({ country: "ZA" }))).toContain("ZAR")
    setAppCountry("SG")
    expect(html(node({}))).toContain("SGD")
  })
})

describe("a part with no amount needs no currency", () => {
  it.each<[string, React.ReactElement]>([
    ["route-card", <RouteCard routeName="1" mode="bus" from={{ name: "A" }} to={{ name: "B" }} duration={12} />],
    ["vehicle-card", <VehicleCard name="Van" type="Van" />],
    ["subscription-gate", <SubscriptionGate />],
    ["mzizi-job-card", <MziziJobCard title="Guide" company="Tariro Tours" />],
    ["mzizi-listing-card, free", <MziziListingCard title="Chair" price={0} />],
    ["mzizi-listing-card, written price", <MziziListingCard title="Chair" price="Swap" />],
    ["mzizi-ticket-card, free", <MziziTicketCard eventTitle="Fair" eventDate="1 May" tierPrice={0} />],
    ["payment-page", <PaymentPage />],
    ["wallet-card", <WalletCard symbol="AAA" balance={1} />],
  ])("%s", (_, node) => {
    expect(html(node)).toContain("data-slot=")
  })
})

describe("what the app passes is what is shown", () => {
  it("a wallet and its tokens, in the app's own words", () => {
    const card = html(<WalletCard symbol="PTS" name="Travel points" mineral="gold" balance={120} fiatValue={3} fiatCurrency="BWP" />)
    for (const word of ["PTS", "Travel points", "BWP", "var(--color-gold)"]) expect(card).toContain(word)
    const list = html(
      <TokenBalanceCard fiatCurrency="ZAR" tokens={[{ symbol: "PTS", name: "Travel points", balance: 120, fiatValue: 3, fiatCurrency: "KES" }]} />,
    )
    expect(list).toContain("KES")
    expect(list).not.toContain("ZAR")
  })

  it("the ways to pay, in the app's order", () => {
    const out = html(
      <MobileMoneySelector
        providers={[
          { id: "b", name: "Blue Pay", shortName: "BP", color: "navy" },
          { id: "a", name: "Amber Pay", shortName: "AP", color: "brown" },
        ]}
      />,
    )
    expect(out.indexOf("Blue Pay")).toBeLessThan(out.indexOf("Amber Pay"))
  })

  it("the token and the networks a gate asks for", () => {
    const gate = (over: object) =>
      html(
        <MziziWalletGate walletStatus="connected" requiredToken={{ label: "Library pass" }} requiredBalance={1} {...over}>
          in
        </MziziWalletGate>,
      )
    expect(gate({})).toContain("Requires 1 Library pass. You have 0.")
    expect(gate({ currentBalance: 1 })).toBe("in")
    expect(gate({ walletStatus: "wrong-network", networks: ["Net A", "Net B"] })).toContain("Please switch to Net A or Net B.")
    expect(gate({ walletStatus: "wrong-network" })).toContain("a network this app supports")
  })
})
