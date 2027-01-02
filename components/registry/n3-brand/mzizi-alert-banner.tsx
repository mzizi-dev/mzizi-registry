"use client"

import * as React from "react"
import { cn } from "@/lib/utils"
import { AlertCircle, AlertTriangle, Eye, X, Zap } from "@/lib/icons"

/* ═══════════════════════════════════════════════════════════════
   NYUCHI ALERT BANNER — Brand Component (Pre-Wired)
   Universal mineral-coded severity alert. Used for weather, security, trust, system alerts.
   Cross-app alert displayed across the entire ecosystem.
   ✅ HARNESS  ✅ TOKENS  ✅ STRICT MINERAL RULES  ✅ TOUCH 45px+
   ═══════════════════════════════════════════════════════════════ */

interface MziziWeatherAlertProps {
  type: string
  severity: "watch" | "moderate" | "severe"
  headline: string
  description?: string
  areas?: string[]
  validFrom?: string
  validUntil?: string
  instructions?: string
  onDismiss?: () => void
  onDetails?: () => void
  className?: string
}

/* The tint and the label come from one status role each. The label reads its text tier, so it is readable at
   caption size in both themes. */
const severityConfig = {
  watch: {
    text: "text-status-info-text",
    tint: "var(--status-info)",
    icon: Eye,
    label: "Watch",
  },
  moderate: {
    text: "text-status-warning-text",
    tint: "var(--status-warning)",
    icon: AlertTriangle,
    label: "Moderate",
  },
  severe: {
    text: "text-destructive-text",
    tint: "var(--destructive)",
    icon: AlertCircle,
    label: "Severe",
  },
} as const

export function MziziWeatherAlert({
  type,
  severity,
  headline,
  description,
  areas,
  validFrom,
  validUntil,
  instructions,
  onDismiss,
  onDetails,
  className,
}: MziziWeatherAlertProps) {
  const config = severityConfig[severity]
  const SeverityIcon = config.icon
  return (
    <div
      data-slot="mzizi-alert-banner"
      data-portal="https://mzizi.dev/components/mzizi-alert-banner"
      role="alert"
      className={cn("space-y-2 rounded-[var(--radius-lg,14px)] border border-border p-4", className)}
      style={{
        backgroundColor: `color-mix(in srgb, ${config.tint} 8%, var(--card))`,
      }}
    >
      <div className="flex items-start justify-between gap-2">
        <div className="flex items-center gap-2">
          <SeverityIcon
            className={cn("size-4 shrink-0", config.text)}
            aria-hidden="true"
          />
          <span
            className={cn("text-xs font-bold tracking-wider uppercase", config.text)}
          >
            {config.label} — {type}
          </span>
        </div>
        {onDismiss && (
          <button
            onClick={onDismiss}
            className="min-h-[48px] text-sm text-muted-foreground hover:text-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
            aria-label="Dismiss"
          >
            <X className="size-4" aria-hidden="true" />
          </button>
        )}
      </div>
      <p
        className="text-sm font-semibold text-foreground"
      >
        {headline}
      </p>
      {description && (
        <p className="text-xs leading-relaxed text-muted-foreground">{description}</p>
      )}
      {areas && areas.length > 0 && (
        <p className="text-sm text-muted-foreground">Areas: {areas.join(", ")}</p>
      )}
      {(validFrom || validUntil) && (
        <p className="text-sm text-muted-foreground">
          {validFrom && `From ${validFrom}`}
          {validUntil && ` until ${validUntil}`}
        </p>
      )}
      {instructions && (
        <div className="rounded-[var(--radius-sm,7px)] bg-muted p-2.5">
          <p className="flex items-start gap-2 text-xs leading-relaxed text-foreground">
            <Zap className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
            <span>{instructions}</span>
          </p>
        </div>
      )}
      {onDetails && (
        <button
          onClick={onDetails}
          className="h-control pointer-coarse:h-touch-min rounded-full bg-primary px-4 text-sm font-medium text-primary-foreground transition-opacity hover:opacity-80"
        >
          View Details
        </button>
      )}
    </div>
  )
}
