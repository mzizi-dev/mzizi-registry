"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
interface DataExplorerPageProps {
  datasetName?: string
  description?: string
  queryBuilder?: React.ReactNode
  columns?: React.ReactNode
  exportFormats?: ("csv" | "json" | "xlsx" | "parquet")[]
  onExport?: (format: string) => void
  totalRows?: number
  children?: React.ReactNode
  loading?: boolean
  /** Draws the failed or the not found version: the request for the data went wrong. */
  state?: "failed" | "missing"
  /** Asks for the data again. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}
export function DataExplorerPage({
  datasetName,
  description,
  queryBuilder,
  columns,
  exportFormats = ["csv", "json"],
  onExport,
  totalRows,
  children,
  loading = false,
  state,
  onRetry,
  className,
}: DataExplorerPageProps) {
  const { motion } = useMziziHarness("data-explorer-page")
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
        data-slot="data-explorer-page"
        data-portal="https://mzizi.dev/components/data-explorer-page"
        data-loading
        role="main"
        className={cn("animate-pulse space-y-4 p-4", className)}
      >
        <div className="h-8 w-1/2 rounded bg-muted" />
        <div className="h-12 rounded-[var(--radius-lg,14px)] bg-muted" />
        <div className="h-96 rounded-[var(--radius-lg,14px)] bg-muted" />
      </main>
    )
  return (
    <main
      data-slot="data-explorer-page"
      role="main"
      aria-label={datasetName || "Data Explorer"}
      style={animStyle}
      className={cn("flex flex-col gap-4 p-4 lg:p-6", className)}
    >
      <header>
        {datasetName && <h1 className="text-xl font-bold">{datasetName}</h1>}
        {description && <p className="mt-1 text-sm text-muted-foreground">{description}</p>}
        <div className="mt-2 flex items-center gap-3 text-xs text-muted-foreground">
          {totalRows != null && <span>{totalRows.toLocaleString()} rows</span>}
          {exportFormats.length > 0 && (
            <div className="flex gap-2">
              {exportFormats.map((f) => (
                <button
                  key={f}
                  onClick={() => onExport?.(f)}
                  className="min-h-control-sm pointer-coarse:min-h-touch-min rounded bg-secondary px-2 py-1 font-mono text-xs transition-colors hover:bg-foreground/10 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
                >
                  {f.toUpperCase()}
                </button>
              ))}
            </div>
          )}
        </div>
      </header>
      {queryBuilder && (
        <section aria-label="Query">
          <SectionErrorBoundary section="The query">{queryBuilder}</SectionErrorBoundary>
        </section>
      )}
      {columns && (
        <section aria-label="Columns">
          <SectionErrorBoundary section="Columns">{columns}</SectionErrorBoundary>
        </section>
      )}
      {/* Only the rows are replaced: a query that went wrong is changed in the part above. */}
      <section aria-label="Data" className="overflow-x-auto">
        <SectionErrorBoundary section={datasetName ?? "The data"} state={state} onRetry={onRetry}>
          {children}
        </SectionErrorBoundary>
      </section>
    </main>
  )
}
export type { DataExplorerPageProps }
