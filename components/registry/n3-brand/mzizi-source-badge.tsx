"use client"

// ── INFRASTRUCTURE HARNESS (auto-wired) ──
// Every brand component participates in observability, motion, a11y,
// and health monitoring via the harness. Zero manual config.
import { useMziziHarness } from "@/lib/harness"

import * as React from "react"
import { Newspaper, CheckCircle, AlertCircle, HelpCircle } from "@/lib/icons"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { cn } from "@/lib/utils"

type SourceCredibility = "verified" | "community" | "unverified" | "disputed"

const credibilityConfig: Record<
  SourceCredibility,
  { color: string; icon: React.ComponentType<React.SVGProps<SVGSVGElement>>; label: string }
> = {
  verified: {
    color: "var(--status-success)",
    icon: CheckCircle,
    label: "Verified Source",
  },
  community: {
    color: "var(--color-terracotta)",
    icon: CheckCircle,
    label: "Community Source",
  },
  unverified: {
    color: "var(--status-neutral)",
    icon: HelpCircle,
    label: "Unverified Source",
  },
  disputed: { color: "var(--destructive)", icon: AlertCircle, label: "Disputed Source" },
}

interface MziziSourceBadgeProps {
  loading?: boolean
  /** Draws the failed or the not found version: the check on the source didn't come. */
  state?: "failed" | "missing"
  /** Asks for the check again. Without it the failed version has no button. */
  onRetry?: () => void
  sourceName: string
  credibility?: SourceCredibility
  showLabel?: boolean
  className?: string
}

function MziziSourceBadge({
  loading = false,
  state,
  onRetry,
  sourceName,
  credibility = "unverified",
  showLabel = false,
  className,
}: MziziSourceBadgeProps) {
  const { motion } = useMziziHarness("source-badge")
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
        data-slot="mzizi-source-badge"
        style={animStyle}
        data-portal="https://mzizi.dev/components/mzizi-source-badge"
        data-loading
        role="status"
        className={cn("inline-flex animate-pulse items-center gap-2", className)}
      >
        <div className="size-4 rounded-full bg-muted" />
        <div className="h-2.5 w-12 rounded bg-muted" />
      </div>
    )

  // A rating that Mzizi doesn't know says no more than "unverified".
  const config = credibilityConfig[credibility] ?? credibilityConfig.unverified
  const Icon = config.icon
  // The name stays. No rating is shown, because "unverified" would be a claim that nobody made.
  if (state)
    return (
      <span
        data-slot="mzizi-source-badge"
        className={cn("inline-flex items-center gap-2 text-xs", className)}
      >
        <Newspaper className="size-3 text-muted-foreground" />
        <span className="font-medium text-foreground">{sourceName}</span>
        <SectionErrorBoundary
          section={`The check on ${sourceName}`}
          size="inline"
          state={state}
          onRetry={onRetry}
        />
      </span>
    )
  return (
    <span
      data-slot="mzizi-source-badge"
      role="status"
      className={cn("inline-flex items-center gap-2 text-xs", className)}
      title={config.label}
    >
      <Newspaper className="size-3 text-muted-foreground" />
      <span className="font-medium text-foreground">{sourceName}</span>
      <Icon className="size-3" style={{ color: config.color }} />
      {showLabel && (
        <span className="text-sm" style={{ color: config.color }}>
          {config.label}
        </span>
      )}
    </span>
  )
}

export { MziziSourceBadge }
export type { MziziSourceBadgeProps, SourceCredibility }
