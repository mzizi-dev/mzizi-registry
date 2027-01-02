"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { PageErrorBoundary, SectionErrorBoundary } from "@/components/ui/section-error-boundary"
interface HealthDashboardPageProps {
  vitals?: React.ReactNode
  activity?: React.ReactNode
  medications?: React.ReactNode
  appointments?: React.ReactNode
  children?: React.ReactNode
  loading?: boolean
  /** Draws the failed or the not found version: the health record didn't come. */
  state?: "failed" | "missing"
  /** Asks for the record again. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}
export function HealthDashboardPage({
  vitals,
  activity,
  medications,
  appointments,
  children,
  loading = false,
  state,
  onRetry,
  className,
}: HealthDashboardPageProps) {
  const { motion } = useMziziHarness("health-dashboard-page")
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
      <main
        data-slot="health-dashboard-page"
        data-portal="https://mzizi.dev/components/health-dashboard-page"
        data-loading
        role="main"
        className={cn("animate-pulse space-y-4 p-4", className)}
      >
        <div className="h-8 w-1/3 rounded bg-muted" />
        <div className="grid grid-cols-2 gap-3">
          {[1, 2, 3, 4].map((i) => (
            <div key={i} className="h-24 rounded-[var(--radius-lg,14px)] bg-muted" />
          ))}
        </div>
        <div className="h-48 rounded-[var(--radius-lg,14px)] bg-muted" />
      </main>
    )
  return (
    <main
      data-slot="health-dashboard-page"
      role="main"
      aria-label="Health Dashboard"
      style={animStyle}
      className={cn("flex flex-col gap-4 p-4", className)}
    >
      <h1 className="text-xl font-bold">Health</h1>
      <SectionErrorBoundary section="Your health record" state={state} onRetry={onRetry}>
        {vitals && (
          <section aria-label="Vitals">
            <SectionErrorBoundary section="Vitals">{vitals}</SectionErrorBoundary>
          </section>
        )}
        {activity && (
          <section aria-label="Activity">
            <SectionErrorBoundary section="Activity">{activity}</SectionErrorBoundary>
          </section>
        )}
        {medications && (
          <section aria-label="Medications">
            <SectionErrorBoundary section="Medications">{medications}</SectionErrorBoundary>
          </section>
        )}
        {appointments && (
          <section aria-label="Appointments">
            <SectionErrorBoundary section="Appointments">{appointments}</SectionErrorBoundary>
          </section>
        )}
        <PageErrorBoundary section="The rest of the dashboard" onRetry={onRetry}>{children}</PageErrorBoundary>
      </SectionErrorBoundary>
    </main>
  )
}
export type { HealthDashboardPageProps }
