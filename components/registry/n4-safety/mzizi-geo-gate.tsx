"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { Globe } from "@/lib/icons"

interface GeoRestriction {
  allowed: boolean
  userCountry: string
  requiredJurisdictions?: string[]
  regulation?: string
  reason?: string
}

interface MziziGeoGateProps {
  children: React.ReactNode
  restriction: GeoRestriction
  fallback?: React.ReactNode
  onLearnMore?: () => void
  loading?: boolean
  /** Draws the failed or the not found version: the check could not be made. */
  state?: "failed" | "missing"
  /** Makes the check again. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}

export function MziziGeoGate({
  children,
  restriction,
  fallback,
  onLearnMore,
  loading = false,
  state,
  onRetry,
  className,
}: MziziGeoGateProps) {
  const { motion } = useMziziHarness("geo-gate")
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
        data-slot="mzizi-geo-gate"
        data-portal="https://mzizi.dev/components/mzizi-geo-gate"
        data-loading
        role="status"
        className={cn("h-28 animate-pulse rounded-[var(--radius-lg,14px)] bg-muted", className)}
      />
    )

  // A check that failed lets nobody through: what it guards is not drawn.
  if (state)
    return (
      <div data-slot="mzizi-geo-gate" className={className}>
        <SectionErrorBoundary
          section="The location check"
          message="This part stays closed until the check is done."
          level={3}
          state={state}
          onRetry={onRetry}
        />
      </div>
    )
  if (restriction.allowed) return <SectionErrorBoundary section="This part">{children}</SectionErrorBoundary>
  if (fallback) return <>{fallback}</>

  return (
    <div
      data-slot="mzizi-geo-gate"
      role="alert"
      aria-live="polite"
      style={animStyle}
      className={cn(
        "flex flex-col items-center gap-4 rounded-[var(--radius-lg,14px)] bg-card p-6 text-center shadow-soft",
        className
      )}
    >
      <div className="flex size-14 items-center justify-center rounded-full bg-status-warning/15">
        <Globe size={28} color="var(--status-warning)" />
      </div>
      <div>
        <p
          className="text-base font-semibold text-foreground"
          style={{ fontFamily: "var(--font-serif)" }}
        >
          Region Restricted
        </p>
        <p className="mt-1 text-sm text-muted-foreground">
          {restriction.reason || "This content is not available in your region."}
        </p>
        {restriction.regulation && (
          <p className="mt-1 text-xs text-muted-foreground">Regulation: {restriction.regulation}</p>
        )}
        <p className="mt-1 text-xs text-muted-foreground">
          Your location: {restriction.userCountry}
        </p>
      </div>
      {onLearnMore && (
        <button
          onClick={onLearnMore}
          className="min-h-[48px] rounded-full bg-secondary px-6 text-sm font-medium text-foreground transition-colors hover:bg-secondary/80 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
        >
          Learn More
        </button>
      )}
    </div>
  )
}
export type { GeoRestriction, MziziGeoGateProps }
