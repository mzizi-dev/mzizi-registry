"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { Link } from "@/lib/icons"

type ChainId =
  "nyuchi-mainnet" | "nyuchi-testnet" | "polygon" | "polygon-amoy" | "ethereum" | "unknown"

const CHAIN_INFO: Record<ChainId, { label: string; color: string }> = {
  "nyuchi-mainnet": { label: "Nyuchi Network", color: "var(--status-success)" },
  "nyuchi-testnet": { label: "Nyuchi Testnet", color: "var(--status-warning)" },
  polygon: { label: "Polygon", color: "var(--status-info)" },
  "polygon-amoy": { label: "Polygon Amoy", color: "var(--status-info)" },
  ethereum: { label: "Ethereum", color: "#627EEA" },
  unknown: { label: "Unknown Network", color: "var(--color-muted-foreground)" },
}

interface MziziChainGateProps {
  children: React.ReactNode
  currentChain: ChainId
  requiredChains: ChainId[]
  onSwitch?: (chain: ChainId) => void
  fallback?: React.ReactNode
  loading?: boolean
  /** Draws the failed or the not found version: the check could not be made. */
  state?: "failed" | "missing"
  /** Makes the check again. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}

export function MziziChainGate({
  children,
  currentChain,
  requiredChains,
  onSwitch,
  fallback,
  loading = false,
  state,
  onRetry,
  className,
}: MziziChainGateProps) {
  const { motion } = useMziziHarness("chain-gate")
  const animStyle = React.useMemo(
    () =>
      motion.prefersReduced
        ? {}
        : {
            animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both`,
          },
    [motion]
  )

  if (loading)
    return (
      <div
        data-slot="mzizi-chain-gate"
        data-portal="https://mzizi.dev/components/mzizi-chain-gate"
        data-loading
        role="status"
        className={cn("h-32 animate-pulse rounded-[var(--radius-lg,14px)] bg-muted", className)}
      />
    )

  // A check that failed lets nobody through: what it guards is not drawn.
  if (state)
    return (
      <div data-slot="mzizi-chain-gate" className={className}>
        <SectionErrorBoundary
          section="The network check"
          message="This part stays closed until the check is done."
          level={3}
          state={state}
          onRetry={onRetry}
        />
      </div>
    )
  if (requiredChains.includes(currentChain)) return <SectionErrorBoundary section="This part">{children}</SectionErrorBoundary>
  if (fallback) return <>{fallback}</>

  return (
    <div
      data-slot="mzizi-chain-gate"
      role="alert"
      aria-live="polite"
      style={animStyle}
      className={cn(
        "flex flex-col items-center gap-4 rounded-[var(--radius-lg,14px)] bg-card p-6 text-center shadow-soft",
        className
      )}
    >
      <div className="flex size-14 items-center justify-center rounded-full bg-status-info/15">
        <Link size={28} color="var(--status-info)" />
      </div>
      <div>
        <p
          className="text-base font-semibold text-foreground"
          style={{ fontFamily: "var(--font-serif)" }}
        >
          Wrong Network
        </p>
        <p className="mt-1 text-sm text-muted-foreground">
          Currently on <strong>{CHAIN_INFO[currentChain].label}</strong>.{" "}
          {requiredChains.length > 0 ? "Switch to:" : "No network is open for this yet."}
        </p>
      </div>
      <div className="flex flex-wrap justify-center gap-2">
        {requiredChains.map((chain) => (
          <button
            key={chain}
            onClick={() => onSwitch?.(chain)}
            className="min-h-[48px] rounded-full px-4 text-sm font-medium transition-colors hover:opacity-90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
            style={{
              backgroundColor: `color-mix(in srgb, ${CHAIN_INFO[chain].color} 15%, transparent)`,
              color: CHAIN_INFO[chain].color,
            }}
          >
            {CHAIN_INFO[chain].label}
          </button>
        ))}
      </div>
    </div>
  )
}
export type { ChainId, MziziChainGateProps }
