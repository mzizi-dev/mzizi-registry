"use client"

import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { Check, CircleAlert, RefreshCw, WifiOff, X, type LucideIcon } from "@/lib/icons"

/* ═══════════════════════════════════════════════════════════════
   OFFLINE BANNER — Layer 5 Resilience
   
   Connection status for local-first architecture.
   ✅ HARNESS  ✅ TOKENS  ✅ ARIA  ✅ MOTION
   ═══════════════════════════════════════════════════════════════ */

type ConnectionStatus = "online" | "offline" | "cached" | "syncing"

const STATUS_CONFIG: Record<ConnectionStatus, { label: string; tone: string; icon: LucideIcon }> =
  {
    online: {
      label: "Connected",
      tone: "bg-status-success-container text-status-success-on-container",
      icon: Check,
    },
    offline: {
      label: "You are offline",
      tone: "bg-destructive-container text-destructive-text",
      icon: WifiOff,
    },
    cached: {
      label: "Showing saved data",
      tone: "bg-status-warning-container text-status-warning-on-container",
      icon: CircleAlert,
    },
    syncing: {
      label: "Reconnecting...",
      tone: "bg-status-info-container text-status-info-on-container",
      icon: RefreshCw,
    },
  }

interface OfflineBannerProps {
  status?: ConnectionStatus
  /** Auto-detect using navigator.onLine */
  autoDetect?: boolean
  /** Show even when online (for debugging) */
  alwaysShow?: boolean
  className?: string
}

export function OfflineBanner({
  status: propStatus,
  autoDetect = true,
  alwaysShow = false,
  className,
}: OfflineBannerProps) {
  const { log, motion } = useMziziHarness("offline-banner")
  const animStyle = React.useMemo(
    () =>
      motion.prefersReduced
        ? {}
        : {
            animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both`,
          },
    [motion]
  )

  const [detected, setDetected] = React.useState<ConnectionStatus>("online")
  const [dismissed, setDismissed] = React.useState(false)

  React.useEffect(() => {
    if (!autoDetect || typeof window === "undefined") return
    const update = () => {
      const next = navigator.onLine ? "online" : "offline"
      setDetected(next)
      setDismissed(false)
      log.info(`connection_${next}`)
    }
    window.addEventListener("online", update)
    window.addEventListener("offline", update)
    update()
    return () => {
      window.removeEventListener("online", update)
      window.removeEventListener("offline", update)
    }
  }, [autoDetect, log])

  const status = propStatus ?? detected
  const config = STATUS_CONFIG[status]

  if (status === "online" && !alwaysShow) return null
  if (dismissed) return null

  return (
    <div
      data-slot="offline-banner"
      data-portal="https://mzizi.dev/components/offline-banner"
      role="status"
      aria-live="polite"
      className={cn(
        "fixed inset-x-0 top-0 z-50 flex items-center justify-center gap-2 px-4 py-2 text-sm font-medium",
        config.tone,
        className
      )}
      style={animStyle}
    >
      <config.icon className={status === "syncing" ? "animate-spin" : ""} size={16} />
      <span>{config.label}</span>
      <button
        onClick={() => setDismissed(true)}
        aria-label="Dismiss"
        className="ml-2 flex min-h-[48px] min-w-[48px] items-center justify-center rounded-full p-1 transition-colors hover:bg-foreground/6 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-current"
      >
        <X size={14} />
      </button>
    </div>
  )
}

export type { ConnectionStatus, OfflineBannerProps }
