import * as React from "react"
import { requireCurrency } from "@/lib/money"
import { cn } from "@/lib/utils"

interface GasEstimatorProps extends React.ComponentProps<"div"> {
  /** The estimated fee, in `feeUnit`. */
  estimatedFee: number
  /** The symbol of what the fee is paid in. Or pass `country`: there is no default. */
  feeUnit: string
  fiatEquivalent?: string
  /** An ISO 4217 code. Required with `fiatEquivalent`: there is no default. */
  fiatCurrency?: string
  /** The country the amount is priced in, as two letters ("ZW"), where it has no currency of its own. Not the reader's. */
  country?: string
  /** Whether this person pays a fixed fee. */
  isStaticPrice?: boolean
  /** The fixed fee, in `feeUnit`. */
  staticPrice?: number
}

function GasEstimator({
  estimatedFee,
  feeUnit,
  fiatEquivalent,
  fiatCurrency,
  country,
  isStaticPrice = false,
  staticPrice,
  className,
  ...props
}: GasEstimatorProps) {
  const unit = requireCurrency(feeUnit, "gas-estimator", "feeUnit")
  return (
    <div
      data-slot="gas-estimator"
      data-portal="https://mzizi.dev/components/gas-estimator"
      role="article"
      className={cn(
        "flex items-center justify-between rounded-[var(--radius-md,12px)] border border-border bg-muted/30 px-3 py-2 text-sm",
        className
      )}
      {...props}
    >
      <div className="flex items-center gap-2">
        <span className="text-xs text-muted-foreground">Est. fee</span>
        <span className="font-medium tabular-nums">{estimatedFee.toFixed(4)} {unit}</span>
        {fiatEquivalent && (
          <span className="text-xs text-muted-foreground">
            (~{fiatEquivalent} {requireCurrency(fiatCurrency, "gas-estimator", "fiatCurrency", country)})
          </span>
        )}
      </div>
      {/* `staticPrice` was destructured and never rendered: the badge announced
          that a static price applies without ever saying what it is. */}
      {isStaticPrice && (
        <span className="rounded-full bg-status-warning-container px-2 py-0.5 text-sm font-medium text-status-warning-on-container">
          {staticPrice !== undefined ? `Static ${staticPrice.toFixed(4)} ${unit}` : "Static price"}
        </span>
      )}
    </div>
  )
}

export { GasEstimator }
export type { GasEstimatorProps }
