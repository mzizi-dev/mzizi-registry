/**
 * A gate whose check could not be made lets nobody through. Every gate here is given what would
 * open it, and the failed check still keeps what it guards off the page.
 */
import * as React from "react"
import { act } from "react"
import { createRoot, type Root } from "react-dom/client"
import { afterEach, describe, expect, it, vi } from "vitest"

import { MziziChainGate } from "@/components/registry/n4-safety/mzizi-chain-gate"
import { MziziContentGate } from "@/components/registry/n4-safety/mzizi-content-gate"
import { MziziCryptoGate } from "@/components/registry/n4-safety/mzizi-crypto-gate"
import { MziziDIDGate } from "@/components/registry/n4-safety/mzizi-did-gate"
import { MziziFeatureGate } from "@/components/registry/n4-safety/mzizi-feature-gate"
import { MziziGeoGate } from "@/components/registry/n4-safety/mzizi-geo-gate"
import { MziziModerationGate } from "@/components/registry/n4-safety/mzizi-moderation-gate"
import { MziziOfflineGate } from "@/components/registry/n4-safety/mzizi-offline-gate"
import { MziziPermissionGate } from "@/components/registry/n4-safety/mzizi-permission-gate"
import { MziziRateGate } from "@/components/registry/n4-safety/mzizi-rate-gate"
import { MziziTrustGate } from "@/components/registry/n4-safety/mzizi-trust-gate"
import { MziziWalletGate } from "@/components/registry/n4-safety/mzizi-wallet-gate"
import { MziziGroupCard } from "@/components/registry/n3-brand/mzizi-group-card"
import { log } from "@/lib/observability"

import { Broken } from "../fixtures/resilience/family-versions"

;(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true

interface Failing {
  state?: "failed" | "missing"
  onRetry?: () => void
  children: React.ReactNode
}

/** Each gate, with everything it needs to open. */
const GATES: Record<string, (props: Failing) => React.ReactNode> = {
  chain: (p) => <MziziChainGate currentChain="polygon" requiredChains={["polygon"]} {...p} />,
  content: (p) => <MziziContentGate checks={[{ type: "age", passed: true }]} {...p} />,
  crypto: (p) => <MziziCryptoGate currentLevel="quantum-safe" {...p} />,
  did: (p) => (
    <MziziDIDGate
      credential={{ type: "id", issuer: "x", issuanceDate: "2027-01-01", status: "verified" }}
      {...p}
    />
  ),
  feature: (p) => <MziziFeatureGate flag={{ key: "x", enabled: true, source: "remote" }} {...p} />,
  geo: (p) => <MziziGeoGate restriction={{ allowed: true, userCountry: "ZW" }} {...p} />,
  moderation: (p) => <MziziModerationGate status="approved" {...p} />,
  offline: (p) => <MziziOfflineGate requires="none" currentState="online" {...p} />,
  permission: (p) => <MziziPermissionGate requiredTier="otp" userTier="licensed" {...p} />,
  rate: (p) => <MziziRateGate isLimited={false} {...p} />,
  trust: (p) => <MziziTrustGate requiredScore={1} userScore={5} {...p} />,
  wallet: (p) => <MziziWalletGate walletStatus="connected" {...p} />,
}

const mounted: Root[] = []
function render(ui: React.ReactNode) {
  vi.stubGlobal("matchMedia", () => ({ matches: true }))
  const box = document.body.appendChild(document.createElement("div"))
  const root = createRoot(box, { onCaughtError: () => {} })
  mounted.push(root)
  act(() => root.render(ui))
  return box
}
afterEach(() => {
  for (const root of mounted.splice(0)) act(() => root.unmount())
  document.body.innerHTML = ""
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
})

describe.each(Object.entries(GATES))("the %s gate", (_name, gate) => {
  it("opens when its check passes", () => {
    expect(render(gate({ children: <p>Guarded</p> })).textContent).toBe("Guarded")
  })
  it.each(["failed", "missing"] as const)("stays shut when its check is %s", (state) => {
    const box = render(gate({ state, onRetry: () => {}, children: <p>Guarded</p> }))
    expect(box.textContent).not.toContain("Guarded")
    expect(box.textContent).toContain("stays closed until the check is done")
  })
  it("makes the check again when asked", () => {
    const onRetry = vi.fn()
    const box = render(gate({ state: "failed", onRetry, children: <p>Guarded</p> }))
    act(() => box.querySelector("button")?.click())
    expect(onRetry).toHaveBeenCalledOnce()
  })
  it("holds what it guards when that fails", () => {
    vi.spyOn(log, "error").mockImplementation(() => {})
    const box = render(
      <>
        {gate({ children: <Broken /> })}
        <p id="beside" />
      </>
    )
    expect(box.querySelector("#beside")).not.toBeNull()
  })
})

describe("the feature gate that says nothing", () => {
  it("says nothing of a failed check either", () => {
    const box = render(
      <MziziFeatureGate flag={{ key: "x", enabled: true, source: "remote" }} silent state="failed">
        Guarded
      </MziziFeatureGate>
    )
    expect(box.innerHTML).toBe("")
  })
})

describe("Try again inside a card that opens", () => {
  it("asks again, and doesn't open the card or the link around it", () => {
    const [onClick, onRetry, follow] = [vi.fn(), vi.fn(), vi.fn()]
    const box = render(
      <a href="#group">
        <MziziGroupCard name="Bees" memberCount={0} state="failed" onRetry={onRetry} onClick={onClick} />
      </a>
    )
    box.addEventListener("click", follow)
    const press = new MouseEvent("click", { bubbles: true, cancelable: true })
    act(() => void box.querySelector("button")?.dispatchEvent(press))
    expect(onRetry).toHaveBeenCalledOnce()
    expect(onClick).not.toHaveBeenCalled()
    expect(press.defaultPrevented).toBe(true)
  })
})
