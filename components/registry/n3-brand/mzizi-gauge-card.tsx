"use client"

import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   NYUCHI GAUGE CARD — Layer 3 Brand Component (Pre-Wired)
   
   Radial arc gauge with value, label, and context.
   Universal pattern from mukoko-weather MetricCard.
   ✅ HARNESS  ✅ TOKENS  ✅ ARIA  ✅ LOADING  ✅ MOTION
   ═══════════════════════════════════════════════════════════════ */

const ARC_R = 26,
  ARC_C = 2 * Math.PI * ARC_R,
  ARC_LEN = ARC_C * 0.75

interface MziziGaugeCardProps {
  loading?: boolean
  /** Draws the failed or the not found version: the reading didn't come. */
  state?: "failed" | "missing"
  /** Asks for the reading again. Without it the failed version has no button. */
  onRetry?: () => void
  icon?: React.ReactNode
  label: string
  value: string
  percent: number
  context?: string
  contextColor?: string
  strokeColor?: string
  mineral?: "cobalt" | "tanzanite" | "malachite" | "gold" | "terracotta"
  className?: string
}

const mineralStrokes: Record<string, string> = {
  cobalt: "var(--color-cobalt)",
  tanzanite: "var(--color-tanzanite)",
  malachite: "var(--color-malachite)",
  gold: "var(--color-gold)",
  terracotta: "var(--color-terracotta)",
}

function Arc({ value, percent, color }: { value: string; percent: number; color: string }) {
  const filled = (Math.max(0, Math.min(100, percent)) / 100) * ARC_LEN
  return (
    <div
      className="relative flex shrink-0 items-center justify-center"
      role="meter"
      aria-valuenow={Math.round(percent)}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-label={value}
    >
      <svg
        width="72"
        height="72"
        viewBox="0 0 64 64"
        className="overflow-visible"
        aria-hidden="true"
      >
        <circle
          cx="32"
          cy="32"
          r={ARC_R}
          fill="none"
          className="stroke-muted-foreground/15"
          strokeWidth="5"
          strokeLinecap="round"
          strokeDasharray={`${ARC_LEN} ${ARC_C}`}
          transform="rotate(135 32 32)"
        />
        <circle
          cx="32"
          cy="32"
          r={ARC_R}
          fill="none"
          style={{ stroke: color }}
          className="transition-all duration-500"
          strokeWidth="5"
          strokeLinecap="round"
          strokeDasharray={`${filled} ${ARC_C}`}
          transform="rotate(135 32 32)"
        />
      </svg>
      <span className="absolute inset-0 flex items-center justify-center text-base font-bold text-foreground">
        {value}
      </span>
    </div>
  )
}

export function MziziGaugeCard({
  loading = false,
  state,
  onRetry,
  icon,
  label,
  value,
  percent,
  context,
  contextColor,
  strokeColor,
  mineral = "cobalt",
  className,
}: MziziGaugeCardProps) {
  const { motion } = useMziziHarness("gauge-card")
  const animStyle = React.useMemo(
    () =>
      motion.prefersReduced
        ? {}
        : {
            animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both`,
          },
    [motion]
  )

  if (loading) {
    return (
      <div
        data-slot="mzizi-gauge-card"
        data-portal="https://mzizi.dev/components/mzizi-gauge-card"
        data-loading
        role="article"
        className={cn("flex animate-pulse flex-col items-center gap-3 rounded-[var(--radius-lg,14px)] bg-card p-4 shadow-soft", className)}
      >
        <div className="size-16 rounded-full bg-muted" />
        <div className="h-3 w-16 rounded bg-muted" />
        <div className="h-2.5 w-24 rounded bg-muted" />
      </div>
    )
  }

  return (
    <div
      data-slot="mzizi-gauge-card"
      role="article"
      style={animStyle}
      className={cn(
        "flex flex-col items-center gap-2 rounded-[var(--radius-lg,14px)] bg-card p-4 text-center shadow-soft transition-shadow hover:ring-1 hover:ring-border focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
        className
      )}
    >
      {/* The label stays, so the card still says what is missing. */}
      <SectionErrorBoundary
        section={label}
        size="inline"
        state={state}
        onRetry={onRetry}
        resetKey={value}
      >
        <Arc value={value} percent={percent} color={strokeColor || mineralStrokes[mineral]} />
      </SectionErrorBoundary>
      {/* Label */}
      <div className="min-w-0">
        <div className="flex items-center justify-center gap-2">
          {icon && (
            <span className="text-muted-foreground" aria-hidden="true">
              {icon}
            </span>
          )}
          <p className="text-sm font-medium text-muted-foreground">{label}</p>
        </div>
        {context && !state && (
          <p className={cn("mt-1 text-sm", contextColor || "text-muted-foreground")}>{context}</p>
        )}
      </div>
    </div>
  )
}
