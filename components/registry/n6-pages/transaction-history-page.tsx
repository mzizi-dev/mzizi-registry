"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { PageErrorBoundary, SectionErrorBoundary } from "@/components/ui/section-error-boundary"

interface TransactionHistoryPageProps {
  filters?: React.ReactNode
  children?: React.ReactNode
  loading?: boolean
  /** Draws the failed or the not found version: the request for the transactions went wrong. The filters stay. */
  state?: "failed" | "missing"
  /** Asks for the transactions again. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}

export function TransactionHistoryPage({
  filters,
  children,
  loading = false,
  state,
  onRetry,
  className,
}: TransactionHistoryPageProps) {
  const { motion } = useMziziHarness("transaction-history-page")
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
        data-slot="transaction-history-page"
        data-portal="https://mzizi.dev/components/transaction-history-page"
        data-loading
        role="main"
        className={cn("animate-pulse space-y-3 p-4", className)}
      >
        {[1, 2, 3, 4, 5].map((i) => (
          <div key={i} className="h-16 rounded-[var(--radius-lg,14px)] bg-muted" />
        ))}
      </main>
    )
  return (
    <main
      data-slot="transaction-history-page"
      role="main"
      aria-label="Transaction History"
      style={animStyle}
      className={cn("flex flex-col gap-4 p-4", className)}
    >
      <h1 className="text-xl font-bold">Transactions</h1>
      {filters && (
        <section aria-label="Filters">
          <SectionErrorBoundary section="Filters" size="inline">
            {filters}
          </SectionErrorBoundary>
        </section>
      )}
      <section aria-label="Transaction list" className="flex flex-col gap-2">
        <SectionErrorBoundary section="Your transactions" state={state} onRetry={onRetry}>
          <PageErrorBoundary section="Your transactions" onRetry={onRetry}>
            {children}
          </PageErrorBoundary>
        </SectionErrorBoundary>
      </section>
    </main>
  )
}
export type { TransactionHistoryPageProps }
