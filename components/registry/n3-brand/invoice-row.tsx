"use client"

import * as React from "react"
import { Download } from "@/lib/icons"

import { requireCurrency } from "@/lib/money"
import { cn } from "@/lib/utils"

const statusStyles = {
  paid: "bg-status-success-container text-status-success-on-container",
  pending:
    "bg-status-warning-container text-status-warning-on-container",
  overdue: "bg-destructive-container text-destructive-text",
} as const

function InvoiceRow({
  loading = false,
  id,
  date,
  amount,
  currency: given,
  country,
  status,
  onDownload,
  className,
  ...props
}: {
  /** Render the skeleton instead of the content. */
  loading?: boolean
  id: string
  date: string
  amount: number
  /** An ISO 4217 code. Or pass `country`: there is no default. */
  currency?: string
  /** The country the amount is priced in, as two letters ("ZW"), where it has no currency of its own. Not the reader's. */
  country?: string
  status: "paid" | "pending" | "overdue"
  onDownload?: () => void
} & React.ComponentProps<"div">) {
  if (loading)
    return (
      <div
        data-slot="invoice-row"
        data-portal="https://mzizi.dev/components/invoice-row"
        data-loading
        className="animate-pulse space-y-3 rounded-[var(--radius-lg,14px)] bg-card p-4 shadow-soft"
      >
        <div className="h-4 w-2/3 rounded bg-muted" />
        <div className="h-3 w-full rounded bg-muted" />
        <div className="h-3 w-1/2 rounded bg-muted" />
      </div>
    )

  const currency = requireCurrency(given, "invoice-row", "currency", country)
  const formatter = new Intl.NumberFormat(undefined, { style: "currency", currency })

  return (
    <div
      data-slot="invoice-row"
      data-status={status}
      className={cn(
        "flex items-center gap-4 border-b border-border py-3 text-sm last:border-b-0",
        className
      )}
      {...props}
    >
      <span className="w-24 shrink-0 font-mono text-xs text-muted-foreground">{id}</span>
      <span className="w-28 shrink-0 text-muted-foreground">{date}</span>
      <span className="flex-1 font-medium text-foreground tabular-nums">
        {formatter.format(amount)}
      </span>
      <span
        className={cn(
          "inline-flex rounded-full px-2 py-0.5 text-xs font-medium capitalize",
          statusStyles[status]
        )}
      >
        {status}
      </span>
      {onDownload && (
        <button
          type="button"
          onClick={onDownload}
          className="shrink-0 rounded-[var(--radius-md,12px)] p-1.5 text-muted-foreground transition-colors hover:text-foreground"
          aria-label={`Download invoice ${id}`}
        >
          <Download className="size-4" />
        </button>
      )}
    </div>
  )
}

export { InvoiceRow }
