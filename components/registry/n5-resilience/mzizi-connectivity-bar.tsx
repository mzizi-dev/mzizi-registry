"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"

type ConnectionState = "online" | "syncing" | "cached" | "offline"

interface MziziConnectivityBarProps {
  state?: ConnectionState
  message?: string
  autoHideOnline?: boolean
  autoHideDelay?: number
  onRetry?: () => void
  className?: string
}

const STATE_CONFIG: Record<ConnectionState, { label: string; tone: string }> = {
  online: { label: "Connected", tone: "bg-status-success-container text-status-success-on-container" },
  syncing: { label: "Syncing...", tone: "bg-status-info-container text-status-info-on-container" },
  cached: {
    label: "Using cached data",
    tone: "bg-status-warning-container text-status-warning-on-container",
  },
  offline: {
    label: "No connection",
    tone: "bg-destructive-container text-destructive-text",
  },
}

export function MziziConnectivityBar({
  state = "online",
  message,
  autoHideOnline = true,
  autoHideDelay = 2000,
  onRetry,
  className,
}: MziziConnectivityBarProps) {
  const { log } = useMziziHarness("connectivity-bar")
  const [visible, setVisible] = React.useState(state !== "online")

  React.useEffect(() => {
    if (state === "online" && autoHideOnline) {
      setVisible(true)
      const t = setTimeout(() => setVisible(false), autoHideDelay)
      return () => clearTimeout(t)
    }
    setVisible(true)
  }, [state, autoHideOnline, autoHideDelay])

  React.useEffect(() => {
    if (state !== "online") log.warn(`connectivity: ${state}`)
  }, [state, log])

  if (!visible) return null
  const config = STATE_CONFIG[state]

  return (
    <div
      data-slot="mzizi-connectivity-bar"
      data-portal="https://mzizi.dev/components/mzizi-connectivity-bar"
      data-state={state}
      role="status"
      aria-live="polite"
      className={cn(
        "flex items-center justify-center gap-2 px-4 py-1.5 text-xs font-medium transition-all",
        config.tone,
        className
      )}
    >
      {state === "syncing" && (
        <div className="size-3 animate-spin rounded-full border-2 border-current/30 border-t-current" />
      )}
      <span>{message || config.label}</span>
      {state === "offline" && onRetry && (
        <button
          onClick={onRetry}
          className="ml-2 min-h-control-sm pointer-coarse:min-h-touch-min underline hover:no-underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-current"
        >
          Retry
        </button>
      )}
    </div>
  )
}

export type { ConnectionState, MziziConnectivityBarProps }
