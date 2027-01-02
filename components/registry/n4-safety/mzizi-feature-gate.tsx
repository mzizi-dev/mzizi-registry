"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { Zap } from "@/lib/icons"

interface FeatureFlag {
  key: string
  enabled: boolean
  source: "local" | "remote" | "default"
  variant?: string
  rolloutPercent?: number
}

interface MziziFeatureGateProps {
  children: React.ReactNode
  flag: FeatureFlag
  /** Show nothing when disabled (default: false shows a fallback) */
  silent?: boolean
  fallback?: React.ReactNode
  /** Show "coming soon" instead of hiding */
  showComingSoon?: boolean
  loading?: boolean
  /** Draws the failed or the not found version: the check could not be made. */
  state?: "failed" | "missing"
  /** Makes the check again. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}

export function MziziFeatureGate({
  children,
  flag,
  silent = false,
  fallback,
  showComingSoon = false,
  loading = false,
  state,
  onRetry,
  className,
}: MziziFeatureGateProps) {
  const { log, motion } = useMziziHarness("feature-gate")
  const animStyle = React.useMemo(
    () =>
      motion.prefersReduced
        ? {}
        : {
            animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both`,
          },
    [motion]
  )

  React.useEffect(() => {
    if (!state && !flag.enabled) log.info(`feature_disabled: key=${flag.key}, source=${flag.source}`)
  }, [flag, log, state])

  if (loading)
    return (
      <div
        data-slot="mzizi-feature-gate"
        data-portal="https://mzizi.dev/components/mzizi-feature-gate"
        data-loading
        role="status"
        className={cn("h-16 animate-pulse rounded-[var(--radius-lg,14px)] bg-muted", className)}
      />
    )

  // A check that failed lets nobody through: what it guards is not drawn.
  if (state)
    return silent ? null : (
      <div data-slot="mzizi-feature-gate" className={className}>
        <SectionErrorBoundary
          section="The feature check"
          message="This part stays closed until the check is done."
          level={3}
          state={state}
          onRetry={onRetry}
        />
      </div>
    )
  if (flag.enabled) return <SectionErrorBoundary section="This part">{children}</SectionErrorBoundary>
  if (silent) return null
  if (fallback) return <>{fallback}</>
  if (!showComingSoon) return null

  return (
    <div
      data-slot="mzizi-feature-gate"
      role="status"
      style={animStyle}
      className={cn(
        "flex items-center gap-3 rounded-[var(--radius-lg,14px)] bg-card p-4 opacity-60 shadow-soft",
        className
      )}
    >
      <div className="flex size-10 shrink-0 items-center justify-center rounded-full bg-status-info/15">
        <Zap size={20} color="var(--status-info)" />
      </div>
      <div className="min-w-0 flex-1">
        <p className="text-sm font-medium text-foreground">Coming Soon</p>
        <p className="text-xs text-muted-foreground">
          This feature is being prepared for your region.
        </p>
      </div>
    </div>
  )
}
export type { FeatureFlag, MziziFeatureGateProps }
