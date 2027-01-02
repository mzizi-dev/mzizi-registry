"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { PageErrorBoundary, SectionErrorBoundary } from "@/components/ui/section-error-boundary"

interface KPICard {
  label: string
  value: string | number
  change?: number
  trend?: "up" | "down" | "flat"
}
interface AnalyticsDashboardPageProps {
  title?: string
  dateRange?: React.ReactNode
  kpis?: KPICard[]
  exportAction?: () => void
  filters?: React.ReactNode
  children?: React.ReactNode
  loading?: boolean
  /** Draws the failed or the not found version: the page's data didn't come. */
  state?: "failed" | "missing"
  /** Asks for the data again. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}

/** Drawn inside its own boundary, so a figure with something missing leaves the charts up. */
function Metrics({ kpis }: { kpis: KPICard[] }) {
  return kpis.map((kpi, i) => (
    <div
      key={i}
      className="rounded-[var(--radius-lg,14px)] shadow-soft bg-card p-4"
    >
      <p className="text-xs text-muted-foreground">{kpi.label}</p>
      <p className="mt-1 text-2xl font-bold">
        {typeof kpi.value === "number" ? kpi.value.toLocaleString() : kpi.value}
      </p>
      {kpi.change != null && (
        <p
          className={cn(
            "mt-0.5 text-xs font-medium",
            kpi.change >= 0
              ? "text-status-success-text"
              : "text-destructive-text"
          )}
        >
          {kpi.change >= 0 ? "+" : ""}
          {kpi.change}%
        </p>
      )}
    </div>
  ))
}

export function AnalyticsDashboardPage({
  title = "Analytics",
  dateRange,
  kpis,
  exportAction,
  filters,
  children,
  loading = false,
  state,
  onRetry,
  className,
}: AnalyticsDashboardPageProps) {
  const { motion } = useMziziHarness("analytics-dashboard-page")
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
        data-slot="analytics-dashboard-page"
        data-portal="https://mzizi.dev/components/analytics-dashboard-page"
        data-loading
        role="main"
        className={cn("animate-pulse space-y-4 p-4", className)}
      >
        <div className="h-8 w-1/3 rounded bg-muted" />
        <div className="grid grid-cols-2 gap-3 lg:grid-cols-4">
          {[1, 2, 3, 4].map((i) => (
            <div key={i} className="h-24 rounded-[var(--radius-lg,14px)] bg-muted" />
          ))}
        </div>
        <div className="h-72 rounded-[var(--radius-lg,14px)] bg-muted" />
      </main>
    )
  return (
    <main
      data-slot="analytics-dashboard-page"
      role="main"
      aria-label={title}
      style={animStyle}
      className={cn("flex flex-col gap-6 p-4 lg:p-6", className)}
    >
      <header className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
        <h1 className="text-xl font-bold">{title}</h1>
        <div className="flex items-center gap-2">
          <SectionErrorBoundary section="Dates" size="inline">
            {dateRange}
          </SectionErrorBoundary>
          {exportAction && (
            <button
              onClick={exportAction}
              className="min-h-[48px] rounded-[var(--radius-lg,14px)] border border-border px-4 text-sm font-medium transition-colors hover:bg-foreground/6 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
            >
              Export
            </button>
          )}
        </div>
      </header>
      <SectionErrorBoundary section={title} state={state} onRetry={onRetry}>
        {kpis && kpis.length > 0 && (
          <SectionErrorBoundary section="Key metrics" onRetry={onRetry} resetKey={kpis}>
            <section aria-label="Key metrics" className="grid grid-cols-2 gap-3 lg:grid-cols-4">
              <Metrics kpis={kpis} />
            </section>
          </SectionErrorBoundary>
        )}
        {filters && (
          <section aria-label="Filters">
            <SectionErrorBoundary section="Filters" size="inline">
              {filters}
            </SectionErrorBoundary>
          </section>
        )}
        <section aria-label="Charts and data" className="flex flex-col gap-4">
          <PageErrorBoundary section="The charts and data" onRetry={onRetry}>{children}</PageErrorBoundary>
        </section>
      </SectionErrorBoundary>
    </main>
  )
}
export type { KPICard, AnalyticsDashboardPageProps }
