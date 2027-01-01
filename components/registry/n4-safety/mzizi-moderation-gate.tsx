"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { Loader2, Shield } from "@/lib/icons"

type ModerationStatus = "approved" | "pending" | "reviewing" | "flagged" | "rejected"

const STATUS_CONFIG: Record<
  ModerationStatus,
  { color: string; label: string; showContent: boolean }
> = {
  approved: { color: "var(--moderation-approved, #22C55E)", label: "Approved", showContent: true },
  pending: {
    color: "var(--moderation-pending, #F59E0B)",
    label: "Under Review",
    showContent: false,
  },
  reviewing: {
    color: "var(--moderation-pending, #3B82F6)",
    label: "Being Reviewed",
    showContent: false,
  },
  flagged: {
    color: "var(--moderation-flagged, #F97316)",
    label: "Flagged for Review",
    showContent: false,
  },
  rejected: {
    color: "var(--moderation-rejected, #EF4444)",
    label: "Content Removed",
    showContent: false,
  },
}

interface MziziModerationGateProps {
  children: React.ReactNode
  status: ModerationStatus
  moderationSource?: "device" | "edge" | "cloud"
  reason?: string
  estimatedWait?: string
  onAppeal?: () => void
  loading?: boolean
  className?: string
}

export function MziziModerationGate({
  children,
  status,
  moderationSource,
  reason,
  estimatedWait,
  onAppeal,
  loading = false,
  className,
}: MziziModerationGateProps) {
  const { motion } = useMziziHarness("moderation-gate")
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
        data-slot="mzizi-moderation-gate"
        data-portal="https://mzizi.dev/components/mzizi-moderation-gate"
        data-loading
        role="status"
        className="h-28 animate-pulse rounded-[var(--radius-lg,14px)] bg-muted"
      />
    )

  const config = STATUS_CONFIG[status]
  if (config.showContent) return <>{children}</>

  return (
    <div
      data-slot="mzizi-moderation-gate"
      role="status"
      aria-live="polite"
      style={animStyle}
      className={cn(
        "flex flex-col items-center gap-3 rounded-[var(--radius-lg,14px)] bg-card p-5 text-center ring-1 ring-border",
        className
      )}
    >
      <div
        className="flex size-12 items-center justify-center rounded-full"
        style={{ backgroundColor: `color-mix(in srgb, ${config.color} 15%, transparent)` }}
      >
        {status === "reviewing" || status === "pending" ? (
          <Loader2 className="animate-spin" size={24} color={config.color} />
        ) : (
          <Shield size={24} color={config.color} />
        )}
      </div>
      <p className="text-sm font-semibold" style={{ color: config.color }}>
        {config.label}
      </p>
      {reason && <p className="text-xs text-muted-foreground">{reason}</p>}
      {estimatedWait && (status === "pending" || status === "reviewing") && (
        <p className="text-xs text-muted-foreground">Estimated wait: {estimatedWait}</p>
      )}
      {moderationSource && (
        <p className="text-xs text-muted-foreground/60">
          Checked by:{" "}
          {moderationSource === "device"
            ? "On-device AI"
            : moderationSource === "edge"
              ? "Edge AI"
              : "Shamwari Cloud"}
        </p>
      )}
      {onAppeal && status === "rejected" && (
        <button
          onClick={onAppeal}
          className="min-h-[48px] rounded-full bg-secondary px-5 text-xs font-medium text-foreground transition-colors hover:bg-secondary/80 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--color-primary,#00B0FF)]"
        >
          Appeal Decision
        </button>
      )}
    </div>
  )
}
export type { ModerationStatus, MziziModerationGateProps }
