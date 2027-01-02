import * as React from "react"
import { requireCurrency } from "@/lib/money"
import { cn } from "@/lib/utils"
import { Check, Hourglass, X } from "@/lib/icons"

type TransactionType = "send" | "receive" | "purchase" | "reward" | "swap"

interface TransactionReceiptProps extends React.ComponentProps<"div"> {
  type: TransactionType
  amount: string
  /** The currency's code or unit, written after each amount. Or pass `country`: there is no default. */
  currency?: string
  /** The country the amount is priced in, as two letters ("ZW"), where it has no currency of its own. Not the reader's. */
  country?: string
  txId: string
  from?: string
  to?: string
  timestamp: Date | string
  status: "confirmed" | "pending" | "failed"
  memo?: string
  onShare?: () => void
}

const typeLabels: Record<TransactionType, string> = {
  send: "Sent",
  receive: "Received",
  purchase: "Purchase",
  reward: "Reward",
  swap: "Swap",
}

function TransactionReceipt({
  type,
  amount,
  currency: currencyProp,
  country,
  txId,
  from,
  to,
  timestamp,
  status,
  memo,
  onShare,
  className,
  ...props
}: TransactionReceiptProps) {
  const currency = requireCurrency(currencyProp, "transaction-receipt", "currency", country)
  const d = new Date(timestamp)
  return (
    <div
      data-slot="transaction-receipt"
      data-portal="https://mzizi.dev/components/transaction-receipt"
      role="article"
      className={cn("rounded-[var(--radius-xl,17px)] shadow-soft bg-card p-5", className)}
      {...props}
    >
      <div className="flex flex-col items-center border-b border-dashed border-border pb-4">
        <span
          className={cn(
            "inline-flex items-center gap-2 rounded-full px-3 py-1 text-xs font-medium",
            status === "confirmed"
              ? "bg-status-success-container text-status-success-on-container"
              : status === "pending"
                ? "bg-status-warning-container text-status-warning-on-container"
                : "bg-destructive-container text-destructive-text"
          )}
        >
          {status === "confirmed" ? (
            <Check className="size-4" aria-hidden="true" />
          ) : status === "pending" ? (
            <Hourglass className="size-4" aria-hidden="true" />
          ) : (
            <X className="size-4" aria-hidden="true" />
          )}
          {typeLabels[type]}
          <span className="sr-only">{status}</span>
        </span>
        <div className="mt-3 text-3xl font-bold tabular-nums">
          {type === "send" ? "-" : "+"}
          {amount}
        </div>
        <div className="text-sm text-muted-foreground">{currency}</div>
      </div>
      <div className="mt-4 space-y-2 text-xs">
        {from && (
          <div className="flex justify-between">
            <span className="text-muted-foreground">From</span>
            <span className="ml-2 max-w-[201px] truncate font-mono">{from}</span>
          </div>
        )}
        {to && (
          <div className="flex justify-between">
            <span className="text-muted-foreground">To</span>
            <span className="ml-2 max-w-[201px] truncate font-mono">{to}</span>
          </div>
        )}
        <div className="flex justify-between">
          <span className="text-muted-foreground">Date</span>
          <span>
            {d.toLocaleDateString()} {d.toLocaleTimeString()}
          </span>
        </div>
        <div className="flex justify-between">
          <span className="text-muted-foreground">Transaction ID</span>
          <span className="ml-2 max-w-[161px] truncate font-mono text-sm">{txId}</span>
        </div>
        {memo && (
          <div className="flex justify-between">
            <span className="text-muted-foreground">Memo</span>
            <span>{memo}</span>
          </div>
        )}
      </div>
      {onShare && (
        <button
          onClick={onShare}
          className="mt-4 h-control-lg pointer-coarse:h-touch-min w-full rounded-full border border-border text-xs font-medium transition-colors hover:bg-foreground/6"
        >
          Share Receipt
        </button>
      )}
    </div>
  )
}

export { TransactionReceipt }
export type { TransactionReceiptProps }
