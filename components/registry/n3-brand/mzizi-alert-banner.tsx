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

const severityConfig = {
  watch: {
    mineral: "var(--severity-cold, #3B82F6)",
    bg: "var(--color-cobalt,#00B0FF)",
    icon: Eye,
    label: "Watch",
  },
  moderate: {
    mineral: "var(--severity-high,var(--color-terracotta))",
    bg: "var(--color-terracotta)",
    icon: AlertTriangle,
    label: "Moderate",
  },
  severe: {
    mineral: "var(--severity-severe, #EF4444)",
    bg: "var(--color-gold,#FFD740)",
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
        backgroundColor: `color-mix(in srgb, ${config.bg} 8%, var(--card))`,
      }}
    >
      <div className="flex items-start justify-between gap-2">
        <div className="flex items-center gap-2">
          <SeverityIcon
            className="size-4 shrink-0"
            style={{ color: config.mineral }}
            aria-hidden="true"
          />
          <span
            className="text-xs font-bold tracking-wider uppercase"
            style={{ color: config.mineral }}
          >
            {config.label} — {type}
          </span>
        </div>
        {onDismiss && (
          <button
            onClick={onDismiss}
            className="min-h-[48px] text-sm text-muted-foreground hover:text-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--color-primary,#00B0FF)]"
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
          className="h-control pointer-coarse:h-touch-min rounded-full px-4 text-sm font-medium transition-opacity hover:opacity-80"
          style={{ backgroundColor: config.mineral, color: "var(--foreground, #0A0A0A)" }}
        >
          View Details
        </button>
      )}
    </div>
  )
}
