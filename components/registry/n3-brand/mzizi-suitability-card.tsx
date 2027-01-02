"use client"

import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   NYUCHI SUITABILITY CARD — Layer 3 Brand Component (Pre-Wired)
   
   Scored recommendation card with mineral color mapping.
   ✅ HARNESS  ✅ TOKENS  ✅ ARIA  ✅ LOADING  ✅ MOTION
   ═══════════════════════════════════════════════════════════════ */

type SuitabilityLevel = "excellent" | "good" | "fair" | "poor" | "unsuitable"

const levelConfig: Record<SuitabilityLevel, { color: string; label: string }> = {
  excellent: { color: "var(--status-success)", label: "Excellent" },
  good: { color: "var(--status-info)", label: "Good" },
  fair: { color: "var(--status-warning)", label: "Fair" },
  poor: { color: "var(--status-danger)", label: "Poor" },
  unsuitable: { color: "var(--destructive)", label: "Unsuitable" },
}

interface MziziSuitabilityCardProps {
  loading?: boolean
  /** Draws the failed or the not found version: the request for the answer went wrong. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  icon?: React.ReactNode
  title: string
  description?: string
  level: SuitabilityLevel
  score?: number
  className?: string
}

export function MziziSuitabilityCard({
  state: asked,
  onRetry,
  ...card
}: MziziSuitabilityCardProps) {
  // While it is asked for again it is loading, whatever the last answer was.
  const state = card.loading ? undefined : asked
  return (
    <SectionErrorBoundary
      section={card.title || "This"}
      size="inline"
      state={state}
      onRetry={onRetry}
      resetKey={card}
      // The app's own class places it in its list, so the failed version keeps it.
      frame={
        <div
          data-slot="mzizi-suitability-card"
          role="article"
          className={cn(
            "flex flex-wrap items-center gap-x-3 rounded-[var(--radius-lg,14px)] bg-card px-4 py-3 shadow-soft",
            card.className
          )}
        >
          {state !== "missing" && (
            <span className="min-w-0 flex-auto text-sm font-medium text-foreground">{`${card.title ?? ""}`}</span>
          )}
        </div>
      }
    >
      <Suitability {...card} />
    </SectionErrorBoundary>
  )
}

/** Drawn inside the boundary. */
function Suitability({
  loading = false,
  icon,
  title,
  description,
  level,
  score,
  className,
}: Omit<MziziSuitabilityCardProps, "state" | "onRetry">) {
  const { motion } = useMziziHarness("suitability-card")
  const animStyle = React.useMemo(
    () =>
      motion.prefersReduced
        ? {}
        : {
            animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both`,
          },
    [motion]
  )

  const config = levelConfig[level]

  if (loading) {
    return (
      <div
        data-slot="mzizi-suitability-card"
        data-portal="https://mzizi.dev/components/mzizi-suitability-card"
        data-loading
        role="article"
        className={cn("flex animate-pulse items-center gap-3 rounded-[var(--radius-lg,14px)] bg-card p-4 shadow-soft", className)}
      >
        <div className="size-10 rounded-[var(--radius-sm,7px)] bg-muted" />
        <div className="flex-1 space-y-2">
          <div className="h-3.5 w-1/2 rounded bg-muted" />
          <div className="h-2.5 w-2/3 rounded bg-muted" />
        </div>
        <div className="h-6 w-16 rounded-full bg-muted" />
      </div>
    )
  }

  return (
    <div
      data-slot="mzizi-suitability-card"
      role="article"
      style={animStyle}
      className={cn(
        "flex items-center gap-3 rounded-[var(--radius-lg,14px)] bg-card p-4 shadow-soft transition-shadow hover:ring-1 hover:ring-border focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
        className
      )}
    >
      {icon && (
        <div
          className="flex size-10 shrink-0 items-center justify-center rounded-[var(--radius-sm,7px)] text-lg"
          style={{
            backgroundColor: `color-mix(in srgb, ${config.color} 15%, transparent)`,
            color: config.color,
          }}
        >
          {icon}
        </div>
      )}
      <div className="min-w-0 flex-1">
        <p className="text-sm font-medium text-foreground">{title}</p>
        {description && <p className="mt-0.5 text-xs text-muted-foreground">{description}</p>}
      </div>
      <span
        className="shrink-0 rounded-full px-2.5 py-0.5 text-xs font-semibold"
        style={{
          backgroundColor: `color-mix(in srgb, ${config.color} 15%, transparent)`,
          color: config.color,
        }}
      >
        {score != null ? `${score}%` : config.label}
      </span>
    </div>
  )
}
