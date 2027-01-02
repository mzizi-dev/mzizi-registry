import * as React from "react"

import { requireCurrency } from "@/lib/money"
import { cn } from "@/lib/utils"

function PriceDisplay({
  amount,
  currency: given,
  country,
  originalAmount,
  discount,
  className,
  ...props
}: {
  amount: number
  /** An ISO 4217 code. Or pass `country`: there is no default. */
  currency?: string
  /** The country the amount is priced in, as two letters ("ZW"), where it has no currency of its own. Not the reader's. */
  country?: string
  originalAmount?: number
  discount?: string
} & React.ComponentProps<"div">) {
  const currency = requireCurrency(given, "price-display", "currency", country)
  const formatter = new Intl.NumberFormat(undefined, { style: "currency", currency })

  return (
    <div
      data-slot="price-display"
      data-portal="https://mzizi.dev/components/price-display"
      className={cn("flex flex-wrap items-baseline gap-2", className)}
      {...props}
    >
      <span className="text-2xl font-bold text-foreground">{formatter.format(amount)}</span>
      {originalAmount != null && originalAmount > amount && (
        <span className="text-sm text-muted-foreground line-through">
          {formatter.format(originalAmount)}
        </span>
      )}
      {discount && (
        <span className="rounded-full bg-status-success-container px-2 py-0.5 text-xs font-medium text-status-success-on-container">
          {discount}
        </span>
      )}
    </div>
  )
}

export { PriceDisplay }
