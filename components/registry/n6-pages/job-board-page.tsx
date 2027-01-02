"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { PageErrorBoundary, SectionErrorBoundary } from "@/components/ui/section-error-boundary"
interface JobBoardPageProps {
  search?: React.ReactNode
  filters?: React.ReactNode
  resultCount?: number
  children?: React.ReactNode
  loading?: boolean
  /** Draws the failed or the not found version: the jobs didn't come. */
  state?: "failed" | "missing"
  /** Asks for the jobs again. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}
export function JobBoardPage({
  search,
  filters,
  resultCount,
  children,
  loading = false,
  state,
  onRetry,
  className,
}: JobBoardPageProps) {
  const { motion } = useMziziHarness("job-board-page")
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
        data-slot="job-board-page"
        data-portal="https://mzizi.dev/components/job-board-page"
        data-loading
        role="main"
        className={cn("animate-pulse space-y-4 p-4", className)}
      >
        <div className="h-12 rounded-full bg-muted" />
        <div className="flex gap-2">
          {[1, 2, 3].map((i) => (
            <div key={i} className="h-8 w-20 rounded-full bg-muted" />
          ))}
        </div>
        {[1, 2, 3].map((i) => (
          <div key={i} className="h-28 rounded-[var(--radius-lg,14px)] bg-muted" />
        ))}
      </main>
    )
  return (
    <main
      data-slot="job-board-page"
      role="main"
      aria-label="Job Board"
      style={animStyle}
      className={cn("flex flex-col gap-4 p-4", className)}
    >
      <h1 className="text-xl font-bold">Jobs</h1>
      {search && (
        <section aria-label="Job search">
          <SectionErrorBoundary section="Search" size="inline">
            {search}
          </SectionErrorBoundary>
        </section>
      )}
      {filters && (
        <section aria-label="Filters" className="flex gap-2 overflow-x-auto">
          <SectionErrorBoundary section="Filters" size="inline">
            {filters}
          </SectionErrorBoundary>
        </section>
      )}
      {resultCount != null && !state && (
        <p className="text-sm text-muted-foreground">
          {resultCount.toLocaleString()} {resultCount === 1 ? "job" : "jobs"} found
        </p>
      )}
      <section aria-label="Job listings" className="flex flex-col gap-3">
        {/* Search and filters stay, so a reader can look for something else. */}
        <SectionErrorBoundary section="The jobs" state={state} onRetry={onRetry}>
          <PageErrorBoundary section="The jobs" onRetry={onRetry}>{children}</PageErrorBoundary>
        </SectionErrorBoundary>
      </section>
    </main>
  )
}
export type { JobBoardPageProps }
