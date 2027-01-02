import * as React from "react"
import { requireCurrency } from "@/lib/money"
import { cn } from "@/lib/utils"
import { EmptyState } from "@/components/ui/app-empty-state"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

interface FareSegment {
  label: string
  amount: number
}

interface FareCalculatorProps extends React.ComponentProps<"div"> {
  segments: FareSegment[]
  /** The currency's code or unit, written after each amount. Or pass `country`: there is no default. */
  currency?: string
  /** The country the amount is priced in, as two letters ("ZW"), where it has no currency of its own. Not the reader's. */
  country?: string
  discount?: { label: string; amount: number }
  total?: number
  /** The list is still on its way: it doesn't say yet that there is nothing in it. */
  loading?: boolean
  /** Draws the failed or the not found version: the list didn't come. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  /** What it says when there is nothing in it. */
  emptyTitle?: string
  emptyMessage?: string
}

function FareCalculator({
  segments,
  currency: currencyProp,
  country,
  discount,
  total,
  loading = false,
  state,
  onRetry,
  emptyTitle = "No fare yet",
  emptyMessage,
  className,
  ...props
}: FareCalculatorProps) {
  const computedTotal =
    total ?? segments.reduce((sum, s) => sum + s.amount, 0) - (discount?.amount ?? 0)

  // No sum while it is on its way: 0 would read as free.
  if (loading)
    return (
      <div
        data-slot="fare-calculator"
        data-loading
        className={cn(
          "animate-pulse space-y-3 rounded-[var(--radius-lg,14px)] bg-card p-4 shadow-soft",
          className
        )}
        {...props}
      >
        <div className="h-3 w-full rounded bg-muted" />
        <div className="h-3 w-1/2 rounded bg-muted" />
      </div>
    )
  const failed = loading ? undefined : state
  if (failed || (!loading && segments.length === 0 && total === undefined))
    return (
      <div
        data-slot="fare-calculator"
        className={cn("rounded-[var(--radius-lg,14px)] bg-card p-4 shadow-soft", className)}
        {...props}
      >
        {failed ? (
          <SectionErrorBoundary
            section="The fare"
            look="plain"
            level={3}
            state={failed}
            onRetry={onRetry}
          />
        ) : (
          <EmptyState look="plain" level={3} title={emptyTitle} message={emptyMessage} />
        )}
      </div>
    )

  // Asked for only where a sum is drawn: a fare that failed has none.
  const currency = requireCurrency(currencyProp, "fare-calculator", "currency", country)

  return (
    <div
      data-slot="fare-calculator"
      data-portal="https://mzizi.dev/components/fare-calculator"
      role="article"
      className={cn("rounded-[var(--radius-lg,14px)] shadow-soft bg-card p-4", className)}
      {...props}
    >
      <div className="text-xs font-medium text-muted-foreground">Fare breakdown</div>
      <div className="mt-2 space-y-2">
        {segments.map((seg, i) => (
          <div key={i} className="flex items-center justify-between text-sm">
            <span className="text-muted-foreground">{seg.label}</span>
            <span className="tabular-nums">
              {seg.amount.toFixed(2)} {currency}
            </span>
          </div>
        ))}
        {discount && (
          <div className="flex items-center justify-between text-sm text-status-success-text">
            <span>{discount.label}</span>
            <span className="tabular-nums">
              -{discount.amount.toFixed(2)} {currency}
            </span>
          </div>
        )}
      </div>
      <div className="mt-3 flex items-center justify-between border-t border-border pt-3">
        <span className="text-sm font-medium">Total</span>
        <span className="text-base font-bold tabular-nums">
          {computedTotal.toFixed(2)} {currency}
        </span>
      </div>
    </div>
  )
}

export { FareCalculator }
export type { FareCalculatorProps }
