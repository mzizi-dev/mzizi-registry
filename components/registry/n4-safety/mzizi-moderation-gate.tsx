"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { Loader2, Shield } from "@/lib/icons"

type ModerationStatus = "approved" | "pending" | "reviewing" | "flagged" | "rejected"

const STATUS_CONFIG: Record<
  ModerationStatus,
  { color: string; label: string; showContent: boolean }
> = {
  approved: { color: "var(--status-success)", label: "Approved", showContent: true },
  pending: {
    color: "var(--status-warning)",
    label: "Under Review",
    showContent: false,
  },
  reviewing: {
    color: "var(--status-info)",
    label: "Being Reviewed",
    showContent: false,
  },
  flagged: {
    color: "var(--status-danger)",
    label: "Flagged for Review",
    showContent: false,
  },
  rejected: {
    color: "var(--destructive)",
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
  /** Draws the failed or the not found version: the check could not be made. */
  state?: "failed" | "missing"
  /** Makes the check again. Without it the failed version has no button. */
  onRetry?: () => void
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
  state,
  onRetry,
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
        className={cn("h-28 animate-pulse rounded-[var(--radius-lg,14px)] bg-muted", className)}
      />
    )

  // A check that failed lets nobody through: what it guards is not drawn.
  if (state)
    return (
      <div data-slot="mzizi-moderation-gate" className={className}>
        <SectionErrorBoundary
          section="The review of this content"
          message="This part stays closed until the check is done."
          level={3}
          state={state}
          onRetry={onRetry}
        />
      </div>
    )

  const config = STATUS_CONFIG[status]
  if (config.showContent) return <SectionErrorBoundary section="This part">{children}</SectionErrorBoundary>

  return (
    <div
      data-slot="mzizi-moderation-gate"
      role="status"
      aria-live="polite"
      style={animStyle}
      className={cn(
        "flex flex-col items-center gap-3 rounded-[var(--radius-lg,14px)] bg-card p-5 text-center shadow-soft",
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
          className="min-h-[48px] rounded-full bg-secondary px-5 text-xs font-medium text-foreground transition-colors hover:bg-secondary/80 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
        >
          Appeal Decision
        </button>
      )}
    </div>
  )
}
export type { ModerationStatus, MziziModerationGateProps }
