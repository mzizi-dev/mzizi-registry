"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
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
  className?: string
}

export function MziziFeatureGate({
  children,
  flag,
  silent = false,
  fallback,
  showComingSoon = false,
  loading = false,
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
    if (!flag.enabled) log.info(`feature_disabled: key=${flag.key}, source=${flag.source}`)
  }, [flag, log])

  if (loading)
    return (
      <div
        data-slot="mzizi-feature-gate"
        data-portal="https://mzizi.dev/components/mzizi-feature-gate"
        data-loading
        role="status"
        className="h-16 animate-pulse rounded-[var(--radius-lg,14px)] bg-muted"
      />
    )
  if (flag.enabled) return <>{children}</>
  if (silent) return null
  if (fallback) return <>{fallback}</>
  if (!showComingSoon) return null

  return (
    <div
      data-slot="mzizi-feature-gate"
      role="status"
      style={animStyle}
      className={cn(
        "flex items-center gap-3 rounded-[var(--radius-lg,14px)] bg-card p-4 opacity-60 ring-1 ring-foreground/10",
        className
      )}
    >
      <div className="flex size-10 shrink-0 items-center justify-center rounded-full bg-[var(--status-info,#3B82F6)]/15">
        <Zap size={20} color="var(--status-info, #3B82F6)" />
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
