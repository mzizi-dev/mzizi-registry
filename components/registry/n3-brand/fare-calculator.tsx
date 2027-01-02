import * as React from "react"
import { requireCurrency } from "@/lib/money"
import { cn } from "@/lib/utils"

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
}

function FareCalculator({
  segments,
  currency: currencyProp,
  country,
  discount,
  total,
  className,
  ...props
}: FareCalculatorProps) {
  const currency = requireCurrency(currencyProp, "fare-calculator", "currency", country)
  const computedTotal =
    total ?? segments.reduce((sum, s) => sum + s.amount, 0) - (discount?.amount ?? 0)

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
