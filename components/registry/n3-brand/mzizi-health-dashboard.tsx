"use client"

import * as React from "react"
import { cn } from "@/lib/utils"
import { ArrowDown, ArrowRight, ArrowUp, Building2, Check } from "@/lib/icons"
import { useMziziHarness } from "@/lib/harness"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   NYUCHI HEALTH DASHBOARD — Brand Component (Pre-Wired)
   Mineral: Malachite (wellness, health, vitality).
   Sovereign health data overview — all data stays in user pod.
   ✅ HARNESS  ✅ TOKENS  ✅ STRICT MINERAL RULES  ✅ TOUCH 45px+
   ═══════════════════════════════════════════════════════════════ */

interface Vital {
  label: string
  value: string
  unit?: string
  trend?: "up" | "down" | "stable"
}
interface Appointment {
  provider: string
  specialty: string
  date: string
  time: string
}
interface Medication {
  name: string
  dosage: string
  nextDue?: string
  taken?: boolean
}

interface MziziHealthDashboardProps {
  /** Renders the skeleton branch this component already implements. */
  loading?: boolean
  /** Draws the failed or the not found version: the health record didn't come. */
  state?: "failed" | "missing"
  /** Asks for the record again. Without it the failed version has no button. */
  onRetry?: () => void
  vitals?: Vital[]
  appointments?: Appointment[]
  medications?: Medication[]
  lastSync?: string
  onViewAll?: () => void
  className?: string
}

const trendIcons = { up: ArrowUp, down: ArrowDown, stable: ArrowRight } as const

/* Each list is held by itself: one reading that can't be drawn leaves the medicines up. */

function Vitals({ vitals }: { vitals: Vital[] }) {
  return (
    <div className="grid grid-cols-2 gap-px bg-border">
      {vitals.slice(0, 4).map((v, i) => (
        <div key={i} className="space-y-2 bg-card p-3.5">
          <p className="text-sm text-muted-foreground">{v.label}</p>
          <p className="text-lg font-bold text-foreground">
            {v.value}
            <span className="ml-1 text-xs font-normal text-muted-foreground">{v.unit}</span>
          </p>
          {v.trend && (
            <span
              className={cn(
                "inline-flex items-center gap-2 text-sm font-medium",
                v.trend === "up"
                  ? "text-status-success-text"
                  : v.trend === "down"
                    ? "text-destructive-text"
                    : "text-muted-foreground"
              )}
            >
              {React.createElement(trendIcons[v.trend], { className: "size-4", "aria-hidden": true })}
              {v.trend}
            </span>
          )}
        </div>
      ))}
    </div>
  )
}

function Appointments({ appointments }: { appointments: Appointment[] }) {
  return (
    <div className="space-y-2 border-t border-border px-4 py-3">
      <p className="text-sm font-semibold text-muted-foreground">Upcoming</p>
      {appointments.slice(0, 2).map((a, i) => (
        <div key={i} className="flex items-center gap-3">
          <div className="flex size-8 items-center justify-center rounded-full bg-status-success/10 text-sm">
            <Building2 className="size-4" aria-hidden="true" />
          </div>
          <div className="min-w-0 flex-1">
            <p className="truncate text-xs font-medium text-foreground">{a.provider}</p>
            <p className="text-sm text-muted-foreground">
              {a.specialty} · {a.date} {a.time}
            </p>
          </div>
        </div>
      ))}
    </div>
  )
}

function Medications({ medications }: { medications: Medication[] }) {
  return (
    <div className="space-y-2 border-t border-border px-4 py-3">
      <p className="text-sm font-semibold text-muted-foreground">Medications</p>
      {medications.slice(0, 3).map((m, i) => (
        <div key={i} className="flex items-center gap-3">
          <div
            className={cn(
              "flex h-6 min-w-6 items-center justify-center rounded-full border-2 text-sm leading-none",
              m.taken
                ? "border-status-success bg-status-success-container text-status-success-on-container"
                : "border-border text-transparent"
            )}
          >
            <Check className="size-4" aria-hidden="true" />
            {m.taken && <span className="sr-only">Taken</span>}
          </div>
          <div className="flex-1">
            <p className="text-xs text-foreground">
              {m.name} · {m.dosage}
            </p>
            {m.nextDue && !m.taken && (
              <p className="text-sm text-muted-foreground">Due: {m.nextDue}</p>
            )}
          </div>
        </div>
      ))}
    </div>
  )
}

export function MziziHealthDashboard({
  loading = false,
  state,
  onRetry,
  vitals = [],
  appointments = [],
  medications = [],
  lastSync,
  onViewAll,
  className,
}: MziziHealthDashboardProps) {
  const { motion } = useMziziHarness("health-dashboard")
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
        data-slot="mzizi-health-dashboard"
        data-portal="https://mzizi.dev/components/mzizi-health-dashboard"
        data-loading
        role="region"
        aria-label="Health overview"
        className={cn("animate-pulse overflow-hidden rounded-[var(--radius-lg,14px)] bg-card shadow-soft", className)}
      >
        <div className="border-b border-border px-4 py-3">
          <div className="h-4 w-1/3 rounded bg-muted" />
        </div>
        <div className="grid grid-cols-2 gap-px bg-border">
          {Array.from({ length: 4 }).map((_, i) => (
            <div key={i} className="space-y-2 bg-card p-3.5">
              <div className="h-2.5 w-1/2 rounded bg-muted" />
              <div className="h-5 w-2/3 rounded bg-muted" />
            </div>
          ))}
        </div>
      </div>
    )
  return (
    <div
      data-slot="mzizi-health-dashboard"
      style={animStyle}
      role="region"
      aria-label="Health overview"
      className={cn(
        "overflow-hidden rounded-[var(--radius-lg,14px)] shadow-soft bg-card",
        className
      )}
    >
      <div className="flex items-center justify-between border-b border-border px-4 py-3">
        <h3
          className="text-sm font-semibold text-foreground"
        >
          Health Overview
        </h3>
        {lastSync && <span className="text-sm text-muted-foreground">Synced {lastSync}</span>}
      </div>
      <SectionErrorBoundary
        section="Your health record"
        look="plain"
        level={4}
        state={state}
        onRetry={onRetry}
      >
        {vitals.length > 0 && (
          <SectionErrorBoundary
            section="Vitals"
            look="plain"
            level={4}
            onRetry={onRetry}
            resetKey={vitals}
          >
            <Vitals vitals={vitals} />
          </SectionErrorBoundary>
        )}
        {appointments.length > 0 && (
          <SectionErrorBoundary
            section="Appointments"
            look="plain"
            level={4}
            onRetry={onRetry}
            resetKey={appointments}
          >
            <Appointments appointments={appointments} />
          </SectionErrorBoundary>
        )}
        {medications.length > 0 && (
          <SectionErrorBoundary
            section="Medications"
            look="plain"
            level={4}
            onRetry={onRetry}
            resetKey={medications}
          >
            <Medications medications={medications} />
          </SectionErrorBoundary>
        )}
      </SectionErrorBoundary>
      {onViewAll && (
        <div className="border-t border-border p-3">
          <button
            onClick={onViewAll}
            className="flex h-12 w-full items-center justify-center rounded-full bg-primary text-sm font-medium text-primary-foreground transition-opacity hover:opacity-80 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
          >
            View All Health Data
          </button>
        </div>
      )}
    </div>
  )
}
