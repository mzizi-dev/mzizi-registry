import * as React from "react"
import { requireCurrency } from "@/lib/money"
import { cn } from "@/lib/utils"

type EscrowState = "initiated" | "held" | "released" | "disputed" | "refunded"

interface EscrowStatusProps extends React.ComponentProps<"div"> {
  state: EscrowState
  amount: string
  /** The currency's code or unit, written after each amount. Or pass `country`: there is no default. */
  currency?: string
  /** The country the amount is priced in, as two letters ("ZW"), where it has no currency of its own. Not the reader's. */
  country?: string
  buyerName?: string
  sellerName?: string
  createdAt?: Date | string
}

const stateConfig: Record<EscrowState, { label: string; color: string; step: number }> = {
  initiated: { label: "Initiated", color: "var(--status-info)", step: 1 },
  held: { label: "Funds Held", color: "var(--status-warning)", step: 2 },
  released: { label: "Released", color: "var(--status-success)", step: 3 },
  disputed: { label: "Disputed", color: "var(--status-danger)", step: 2 },
  refunded: { label: "Refunded", color: "var(--status-danger)", step: 3 },
}

function EscrowStatus({
  state,
  amount,
  currency: currencyProp,
  country,
  buyerName,
  sellerName,
  createdAt,
  className,
  ...props
}: EscrowStatusProps) {
  const currency = requireCurrency(currencyProp, "escrow-status", "currency", country)
  const config = stateConfig[state]
  const steps = [
    "Initiated",
    "Held",
    state === "disputed" ? "Disputed" : state === "refunded" ? "Refunded" : "Released",
  ]

  return (
    <div
      data-slot="escrow-status"
      data-portal="https://mzizi.dev/components/escrow-status"
      role="status"
      aria-label={`Escrow ${config.label}: ${amount} ${currency}`}
      className={cn("rounded-[var(--radius-lg,14px)] shadow-soft bg-card p-4", className)}
      {...props}
    >
      <div className="flex items-center justify-between">
        <span className="text-sm font-medium">Escrow Payment</span>
        <span className="text-sm font-bold">
          {amount} {currency}
        </span>
      </div>

      {/* Step indicator */}
      <div className="mt-3 flex items-center gap-2">
        {steps.map((label, i) => (
          <React.Fragment key={i}>
            <div className="flex flex-col items-center gap-2">
              <div
                className={cn("size-2.5 rounded-full", i < config.step ? "" : "bg-muted")}
                style={i < config.step ? { backgroundColor: config.color } : undefined}
              />
              <span className="text-sm text-muted-foreground">{label}</span>
            </div>
            {i < steps.length - 1 && (
              <div
                className={cn("mt-[-12px] h-px flex-1", i < config.step - 1 ? "" : "bg-muted")}
                style={i < config.step - 1 ? { backgroundColor: config.color } : undefined}
              />
            )}
          </React.Fragment>
        ))}
      </div>

      {(buyerName || sellerName) && (
        <div className="mt-3 flex justify-between text-xs text-muted-foreground">
          {buyerName && <span>Buyer: {buyerName}</span>}
          {sellerName && <span>Seller: {sellerName}</span>}
        </div>
      )}

      {/* `createdAt` was destructured and never rendered. On an escrow — funds
          held pending release — how long the hold has been open is material to
          both parties, and the card dropped it. */}
      {createdAt && (
        <div className="mt-2 text-sm text-muted-foreground">
          Opened {new Date(createdAt).toLocaleDateString()}
        </div>
      )}
    </div>
  )
}

export { EscrowStatus }
export type { EscrowStatusProps, EscrowState }
