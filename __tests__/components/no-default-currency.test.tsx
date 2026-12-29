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
import { describe, expect, it, vi } from "vitest"

import { CurrencyInput } from "@/components/registry/n2-primitives/currency-input"
import { EscrowStatus } from "@/components/registry/n2-primitives/escrow-status"
import { FareCalculator } from "@/components/registry/n2-primitives/fare-calculator"
import { GasEstimator } from "@/components/registry/n2-primitives/gas-estimator"
import { MobileMoneySelector } from "@/components/registry/n2-primitives/mobile-money-selector"
import { RevenueDashboardWidget } from "@/components/registry/n2-primitives/revenue-dashboard-widget"
import { RouteCard } from "@/components/registry/n2-primitives/route-card"
import { SendMoneyFlow } from "@/components/registry/n2-primitives/send-money-flow"
import { SplitBill } from "@/components/registry/n2-primitives/split-bill"
import { TokenBalanceCard } from "@/components/registry/n2-primitives/token-balance-card"
import { TokenRow } from "@/components/registry/n2-primitives/token-row"
import { TransactionReceipt } from "@/components/registry/n2-primitives/transaction-receipt"
import { VehicleCard } from "@/components/registry/n2-primitives/vehicle-card"
import { WalletCard } from "@/components/registry/n2-primitives/wallet-card"
import { MziziBalanceDisplay } from "@/components/registry/n3-brand/mzizi-balance-display"
import { MziziJobCard } from "@/components/registry/n3-brand/mzizi-job-card"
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
const NAMES_ONE = new Set(["n2-primitives/node-status-card.tsx", "n2-primitives/pod-storage-meter.tsx", "n4-safety/ai-safety.tsx"])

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

/** A caller without types: `without` drops the currency the way plain JavaScript can. */
const without = {} as { currency: string }
const at = "2026-12-29T10:00:00Z"
const html = (node: React.ReactElement) => renderToStaticMarkup(node)

describe("a part given an amount and no currency stops, and says which prop", () => {
  it.each<[string, () => React.ReactElement]>([
    ["currency-input", () => <CurrencyInput {...without} />],
    ["escrow-status", () => <EscrowStatus state="held" amount="12.00" {...without} />],
    ["fare-calculator", () => <FareCalculator segments={[{ label: "Harare to Mutare", amount: 12 }]} {...without} />],
    ["revenue-dashboard-widget", () => <RevenueDashboardWidget totalEarnings={12} {...without} />],
    ["send-money-flow", () => <SendMoneyFlow {...without} />],
    ["split-bill", () => <SplitBill totalAmount={12} participants={[]} {...without} />],
    ["transaction-receipt", () => <TransactionReceipt type="send" amount="12.00" txId="T1" timestamp={at} status="confirmed" {...without} />],
    ["mzizi-balance-display", () => <MziziBalanceDisplay balance={12} {...without} />],
    ["mzizi-transaction-row", () => <MziziTransactionRow type="send" amount={12} timestamp={at} {...without} />],
    ["route-card", () => <RouteCard routeName="1" mode="bus" from={{ name: "A" }} to={{ name: "B" }} duration={12} fare="2" />],
    ["vehicle-card", () => <VehicleCard name="Van" type="Van" pricePerDay="40" />],
    ["subscription-gate", () => <SubscriptionGate price="5" />],
    ["mzizi-job-card", () => <MziziJobCard title="Guide" company="Tariro Tours" salary="500" />],
    ["mzizi-route-planner", () => <MziziRoutePlanner origin="Harare" destination="Mutare" fare="12" />],
    ["mzizi-listing-card", () => <MziziListingCard title="Chair" price={12} />],
    ["mzizi-ticket-card", () => <MziziTicketCard eventTitle="Fair" eventDate="1 May" tierPrice={12} />],
    ["payment-page", () => <PaymentPage step="amount" amount={12} />],
    ["wallet-page", () => <WalletPage tokens={[{ symbol: "AAA", balance: 1, value: 12 }]} />],
    ["token-row", () => <TokenRow symbol="AAA" balance={1} value={12} />],
    ["token-balance-card", () => <TokenBalanceCard tokens={[]} totalFiatValue={12} />],
    ["wallet-card", () => <WalletCard symbol="AAA" balance={1} fiatValue={12} />],
    ["gas-estimator", () => <GasEstimator estimatedFee={0.1} feeUnit="AAA" fiatEquivalent="0.02" />],
  ])("%s", (name, node) => {
    expect(() => html(node())).toThrow(new RegExp(`^${name}: \`\\w+\` is missing`))
  })

  it("a currency switch needs its own list", () => {
    expect(() => html(<CurrencyInput currency="ZAR" onCurrencyChange={() => {}} />)).toThrow(/needs `currencies`/)
    const out = html(<CurrencyInput currency="ZAR" onCurrencyChange={() => {}} currencies={["ZAR", "KES"]} />)
    expect(out).toContain('<option value="ZAR" selected="">ZAR</option><option value="KES">KES</option>')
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
