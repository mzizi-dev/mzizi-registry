"use client"

import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   NYUCHI HERO STAT — Layer 3 Brand Component (Pre-Wired)
   
   Large primary value with condition, secondary stats, icon.
   Universal pattern from mukoko-weather CurrentConditions.
   ✅ HARNESS  ✅ TOKENS  ✅ ARIA  ✅ LOADING  ✅ MOTION
   ═══════════════════════════════════════════════════════════════ */

interface SecondaryStat {
  label: string
  value: string
}

interface MziziHeroStatProps {
  loading?: boolean
  /** Draws the failed or the not found version: the figure didn't come. */
  state?: "failed" | "missing"
  /** Asks for the figure again. Without it the failed version has no button. */
  onRetry?: () => void
  title: string
  value: string
  unit?: string
  condition?: string
  subtitle?: string
  secondaryStats?: SecondaryStat[]
  icon?: React.ReactNode
  onShare?: () => void
  className?: string
}

/** Drawn inside the boundary, so a figure with something missing takes only the card's own room. */
function Stat({
  title,
  value,
  unit,
  condition,
  subtitle,
  secondaryStats,
  icon,
  onShare,
}: Omit<MziziHeroStatProps, "loading" | "state" | "onRetry" | "className">) {
  return (
    <div className="flex items-start justify-between gap-2">
      <div className="min-w-0">
        <p className="text-sm font-medium text-muted-foreground">{title}</p>
        <div className="mt-1 flex items-baseline gap-2">
          <span
            className="font-mono text-6xl font-bold tracking-tighter text-foreground sm:text-7xl"
            aria-label={`${value}${unit || ""}`}
          >
            {value}
          </span>
          {unit && (
            <span className="text-2xl font-light text-muted-foreground" aria-hidden="true">
              {unit}
            </span>
          )}
        </div>
        {condition && (
          <p
            className="mt-1 text-base font-semibold text-foreground"
            style={{ fontFamily: "var(--font-serif)" }}
          >
            {condition}
          </p>
        )}
        {subtitle && <p className="mt-1 text-sm text-muted-foreground">{subtitle}</p>}
        {secondaryStats && secondaryStats.length > 0 && (
          <div className="mt-2 flex flex-wrap gap-x-3 gap-y-2 text-sm text-muted-foreground">
            {secondaryStats.map((s, i) => (
              <span key={i}>
                {s.label} <strong className="text-foreground">{s.value}</strong>
              </span>
            ))}
          </div>
        )}
      </div>
      <div className="flex shrink-0 flex-col items-end gap-2">
        {icon && (
          <div className="text-primary">{icon}</div>
        )}
        {onShare && (
          <button
            onClick={onShare}
            aria-label={`Share ${title}`}
            className="flex min-h-[48px] min-w-[48px] items-center justify-center rounded-[var(--radius-md,12px)] bg-secondary px-3 text-sm text-muted-foreground transition-colors hover:bg-secondary/80 hover:text-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
          >
            Share
          </button>
        )}
      </div>
    </div>
  )
}

export function MziziHeroStat({
  loading = false,
  state,
  onRetry,
  title,
  value,
  unit,
  condition,
  subtitle,
  secondaryStats,
  icon,
  onShare,
  className,
}: MziziHeroStatProps) {
  const { motion } = useMziziHarness("hero-stat")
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
        data-slot="mzizi-hero-stat"
        data-portal="https://mzizi.dev/components/mzizi-hero-stat"
        data-loading
        role="region"
        className={cn("animate-pulse space-y-3 rounded-[var(--radius-lg,14px)] bg-card p-5 shadow-soft", className)}
      >
        <div className="h-3 w-24 rounded bg-muted" />
        <div className="h-16 w-32 rounded bg-muted" />
        <div className="h-4 w-20 rounded bg-muted" />
        <div className="h-3 w-40 rounded bg-muted" />
      </div>
    )
  }

  return (
    <section
      data-slot="mzizi-hero-stat"
      role="region"
      aria-label={title}
      style={animStyle}
      className={cn(
        "rounded-[var(--radius-lg,14px)] bg-card p-5 shadow-soft sm:p-6",
        className
      )}
    >
      <SectionErrorBoundary
        section={title || "This reading"}
        look="plain"
        level={3}
        state={state}
        onRetry={onRetry}
      >
        <Stat
          title={title}
          value={value}
          unit={unit}
          condition={condition}
          subtitle={subtitle}
          secondaryStats={secondaryStats}
          icon={icon}
          onShare={onShare}
        />
      </SectionErrorBoundary>
    </section>
  )
}
