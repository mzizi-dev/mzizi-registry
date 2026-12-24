"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { WifiOff } from "@/lib/icons"

type ConnectivityRequirement = "none" | "cached" | "edge" | "cloud"
type ConnectivityState = "online" | "edge-only" | "cached-only" | "offline"

const CONNECTIVITY_ORDER: Record<ConnectivityState, number> = {
  online: 3,
  "edge-only": 2,
  "cached-only": 1,
  offline: 0,
}
const REQUIREMENT_ORDER: Record<ConnectivityRequirement, number> = {
  none: 0,
  cached: 1,
  edge: 2,
  cloud: 3,
}

const STATE_CONFIG: Record<ConnectivityState, { color: string; label: string }> = {
  online: { color: "var(--connection-online, #22C55E)", label: "Connected" },
  "edge-only": { color: "var(--connection-syncing, #3B82F6)", label: "Edge Connected" },
  "cached-only": { color: "var(--connection-cached, #F59E0B)", label: "Using Saved Data" },
  offline: { color: "var(--connection-offline, #EF4444)", label: "Offline" },
}

interface MziziOfflineGateProps {
  children: React.ReactNode
  requires: ConnectivityRequirement
  currentState: ConnectivityState
  featureName?: string
  offlineAlternative?: React.ReactNode
  loading?: boolean
  className?: string
}

export function MziziOfflineGate({
  children,
  requires,
  currentState,
  featureName = "This feature",
  offlineAlternative,
  loading = false,
  className,
}: MziziOfflineGateProps) {
  const { motion } = useMziziHarness("offline-gate")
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
        data-slot="mzizi-offline-gate"
        data-portal="https://mzizi.dev/components/mzizi-offline-gate"
        data-loading
        role="status"
        className="h-24 animate-pulse rounded-[var(--radius-lg,14px)] bg-muted"
      />
    )

  const hasEnoughConnectivity = CONNECTIVITY_ORDER[currentState] >= REQUIREMENT_ORDER[requires]
  if (hasEnoughConnectivity) return <>{children}</>
  if (offlineAlternative) return <>{offlineAlternative}</>

  const stateConfig = STATE_CONFIG[currentState]
  return (
    <div
      data-slot="mzizi-offline-gate"
      role="status"
      aria-live="polite"
      style={animStyle}
      className={cn(
        "flex items-center gap-3 rounded-[var(--radius-lg,14px)] bg-card p-4 ring-1 ring-foreground/10",
        className
      )}
    >
      <div
        className="flex size-10 shrink-0 items-center justify-center rounded-full"
        style={{ backgroundColor: `color-mix(in srgb, ${stateConfig.color} 15%, transparent)` }}
      >
        <WifiOff size={20} color={stateConfig.color} />
      </div>
      <div className="min-w-0 flex-1">
        <p className="text-sm font-medium text-foreground">{featureName} requires a connection</p>
        <p className="text-xs text-muted-foreground">
          Status: <strong style={{ color: stateConfig.color }}>{stateConfig.label}</strong> — needs{" "}
          {requires === "cloud"
            ? "full internet"
            : requires === "edge"
              ? "edge connectivity"
              : "cached data"}
        </p>
      </div>
    </div>
  )
}
export type { ConnectivityRequirement, ConnectivityState, MziziOfflineGateProps }
