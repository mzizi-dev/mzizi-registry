"use client"

import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { Clock, EyeOff, MapPin, TriangleAlert, type LucideIcon } from "@/lib/icons"

/* ═══════════════════════════════════════════════════════════════
   NYUCHI CONTENT GATE — Layer 4 Safety & Trust
   
   Age gates, location gates, content sensitivity filters.
   ✅ HARNESS  ✅ TOKENS  ✅ ARIA  ✅ LOADING  ✅ MOTION
   ═══════════════════════════════════════════════════════════════ */

type GateType = "age" | "location" | "sensitivity" | "custom"

interface GateCheck {
  type: GateType
  passed: boolean
  reason?: string
  /** Minimum age required (for age gates) */
  minAge?: number
  /** Sensitivity level (for sensitivity gates) */
  level?: "mild" | "moderate" | "mature" | "restricted"
}

interface MziziContentGateProps {
  children: React.ReactNode
  checks: GateCheck[]
  fallback?: React.ReactNode
  /** Whether to show which specific check failed */
  showReason?: boolean
  onAction?: (failedCheck: GateCheck) => void
  loading?: boolean
  className?: string
}

const GATE_ICONS: Record<GateType, LucideIcon> = {
  age: Clock,
  location: MapPin,
  sensitivity: EyeOff,
  custom: TriangleAlert,
}

const GATE_LABELS: Record<GateType, string> = {
  age: "Age Restriction",
  location: "Location Restricted",
  sensitivity: "Content Warning",
  custom: "Access Restricted",
}

export function MziziContentGate({
  children,
  checks,
  fallback,
  showReason = true,
  onAction,
  loading = false,
  className,
}: MziziContentGateProps) {
  const { log, motion } = useMziziHarness("content-gate")
  const animStyle = React.useMemo(
    () =>
      motion.prefersReduced
        ? {}
        : {
            animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both`,
          },
    [motion]
  )

  const failedCheck = checks.find((c) => !c.passed)

  React.useEffect(() => {
    if (failedCheck)
      log.info(`blocked: type=${failedCheck.type}, reason=${failedCheck.reason || "unspecified"}`)
  }, [failedCheck, log])

  if (loading)
    return (
      <div
        data-slot="mzizi-content-gate"
        data-portal="https://mzizi.dev/components/mzizi-content-gate"
        data-loading
        role="status"
        className="h-32 animate-pulse rounded-[var(--radius-lg,14px)] bg-muted"
      />
    )

  if (!failedCheck) return <>{children}</>
  if (fallback) return <>{fallback}</>

  const GateIcon = GATE_ICONS[failedCheck.type]
  const label = GATE_LABELS[failedCheck.type]

  return (
    <div
      data-slot="mzizi-content-gate"
      role="alert"
      aria-live="polite"
      style={animStyle}
      className={cn(
        "flex flex-col items-center gap-4 rounded-[var(--radius-lg,14px)] bg-card p-6 text-center ring-1 ring-border",
        className
      )}
    >
      <div className="flex size-14 items-center justify-center rounded-full bg-[var(--status-warning,#F59E0B)]/15">
        <GateIcon size={28} color="var(--status-warning, #F59E0B)" />
      </div>
      <div>
        <p
          className="text-base font-semibold text-foreground"
          style={{ fontFamily: "var(--font-serif)" }}
        >
          {label}
        </p>
        {showReason && failedCheck.reason && (
          <p className="mt-1 text-sm text-muted-foreground">{failedCheck.reason}</p>
        )}
        {failedCheck.type === "age" && failedCheck.minAge && (
          <p className="mt-1 text-sm text-muted-foreground">
            You must be at least {failedCheck.minAge} years old to view this content.
          </p>
        )}
      </div>
      {onAction && (
        <button
          onClick={() => onAction(failedCheck)}
          className="min-h-[48px] rounded-full bg-secondary px-6 text-sm font-medium text-foreground transition-colors hover:bg-secondary/80 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--color-primary,#00B0FF)]"
        >
          {failedCheck.type === "age"
            ? "Verify Age"
            : failedCheck.type === "location"
              ? "Change Location"
              : "Learn More"}
        </button>
      )}
    </div>
  )
}

export type { GateType, GateCheck, MziziContentGateProps }
