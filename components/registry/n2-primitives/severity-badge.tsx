"use client"

import * as React from "react"
import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   SEVERITY BADGE — Layer 2 Primitive
   Mineral-mapped severity levels.
   ✅ TOKENS  ✅ ARIA  ✅ LOADING
   ═══════════════════════════════════════════════════════════════ */

type Severity = "low" | "moderate" | "high" | "severe" | "extreme" | "cold"

const severityColors: Record<Severity, { bg: string; text: string; dot: string }> = {
  low: {
    bg: "bg-status-success/10",
    text: "text-status-success-text",
    dot: "bg-status-success",
  },
  moderate: {
    bg: "bg-status-warning/10",
    text: "text-status-warning-text",
    dot: "bg-status-warning",
  },
  high: {
    bg: "bg-status-danger/10",
    text: "text-destructive-text",
    dot: "bg-status-danger",
  },
  severe: {
    bg: "bg-destructive/10",
    text: "text-destructive-text",
    dot: "bg-destructive",
  },
  extreme: {
    bg: "bg-destructive/15",
    text: "text-destructive-text",
    dot: "bg-destructive",
  },
  cold: {
    bg: "bg-status-info/10",
    text: "text-status-info-text",
    dot: "bg-status-info",
  },
}

interface SeverityBadgeProps {
  severity: Severity
  label?: string
  showDot?: boolean
  loading?: boolean
  /** Draws the failed or the not found version: the request for it went wrong. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}

export function SeverityBadge({ state: asked, onRetry, ...card }: SeverityBadgeProps) {
  // While it is asked for again it is loading, whatever the last answer was.
  const state = card.loading ? undefined : asked
  const held = (
    <SectionErrorBoundary
      section="The severity"
      size="inline"
      state={state}
      onRetry={onRetry}
      resetKey={card.severity}
    >
      <Badge {...card} />
    </SectionErrorBoundary>
  )
  // The app's own class places it in its list, so the failed version keeps it.
  return state ? (
    <div
      data-slot="severity-badge"
      className={cn("inline-flex items-center text-xs text-muted-foreground", card.className)}
    >
      {held}
    </div>
  ) : (
    held
  )
}

/** Drawn inside the boundary. */
function Badge({
  severity,
  label,
  showDot = true,
  loading = false,
  className,
}: Omit<SeverityBadgeProps, "state" | "onRetry">) {
  const colors = severityColors[severity]
  const displayLabel = label || severity.charAt(0).toUpperCase() + severity.slice(1)

  if (loading)
    return (
      <div
        data-slot="severity-badge"
        data-portal="https://mzizi.dev/components/severity-badge"
        data-loading
        className="h-6 w-16 animate-pulse rounded-full bg-muted"
      />
    )

  return (
    <span
      data-slot="severity-badge"
      role="status"
      aria-label={`Severity: ${displayLabel}`}
      className={cn(
        "inline-flex items-center gap-2 rounded-full px-2.5 py-0.5 text-xs font-medium",
        colors.bg,
        colors.text,
        className
      )}
    >
      {showDot && <span className={cn("size-1.5 rounded-full", colors.dot)} aria-hidden="true" />}
      {displayLabel}
    </span>
  )
}
