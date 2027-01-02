"use client"

// ── INFRASTRUCTURE HARNESS (auto-wired) ──
// Every brand component participates in observability, motion, a11y,
// and health monitoring via the harness. Zero manual config.
import { useMziziHarness } from "@/lib/harness"

import * as React from "react"
import {
  ArrowUpRight,
  ArrowDownLeft,
  ShoppingBag,
  Gift,
  Repeat,
  Clock,
  Check,
  X,
} from "@/lib/icons"
import { requireCurrency } from "@/lib/money"
import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

type TransactionType = "send" | "receive" | "purchase" | "reward" | "swap"
type TransactionStatus = "pending" | "completed" | "failed" | "cancelled"

const typeConfig: Record<
  TransactionType,
  { icon: React.ComponentType<React.SVGProps<SVGSVGElement>>; color: string; sign: string }
> = {
  send: { icon: ArrowUpRight, color: "var(--destructive)", sign: "-" },
  receive: { icon: ArrowDownLeft, color: "var(--status-success)", sign: "+" },
  purchase: { icon: ShoppingBag, color: "var(--color-cobalt)", sign: "-" },
  reward: { icon: Gift, color: "var(--color-gold)", sign: "+" },
  swap: { icon: Repeat, color: "var(--color-tanzanite)", sign: "" },
}

const statusConfig: Record<
  TransactionStatus,
  { icon: React.ComponentType<React.SVGProps<SVGSVGElement>>; color: string }
> = {
  pending: { icon: Clock, color: "var(--status-warning)" },
  completed: { icon: Check, color: "var(--status-success)" },
  failed: { icon: X, color: "var(--destructive)" },
  cancelled: { icon: X, color: "var(--status-neutral)" },
}

interface MziziTransactionRowProps {
  /** Renders the skeleton branch this component already implements. */
  loading?: boolean
  /** Draws the failed or the not found version: the request for the payment went wrong. No amount or status is claimed then. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  type: TransactionType
  amount: number
  /** The currency's code or unit, written after each amount. Or pass `country`: there is no default. */
  currency?: string
  /** The country the amount is priced in, as two letters ("ZW"), where it has no currency of its own. Not the reader's. */
  country?: string
  counterparty?: string
  description?: string
  status?: TransactionStatus
  timestamp: string | Date
  onClick?: () => void
  className?: string
}

function MziziTransactionRow({ state: asked, onRetry, ...card }: MziziTransactionRowProps) {
  // While it is asked for again it is loading, whatever the last answer was.
  const state = card.loading ? undefined : asked
  return (
    <SectionErrorBoundary
      section={card.description || card.counterparty || "This payment"}
      level={3}
      size="inline"
      state={state}
      onRetry={onRetry}
      resetKey={card}
      // The app's own class places it in its list, so the failed version keeps it.
      frame={
        <div
          data-slot="mzizi-transaction-row"
          role="listitem"
          className={cn("flex flex-wrap items-center gap-3 px-4 py-3", card.className)}
        >
          {state !== "missing" && (
            <span className="min-w-0 flex-auto truncate text-sm font-medium text-foreground">
              {`${card.description || card.counterparty || ""}`}
            </span>
          )}
        </div>
      }
    >
      <Transaction {...card} />
    </SectionErrorBoundary>
  )
}

/** Drawn inside the boundary. */
function Transaction({
  loading = false,
  type,
  amount,
  currency,
  country,
  counterparty,
  description,
  status = "completed",
  timestamp,
  onClick,
  className,
}: Omit<MziziTransactionRowProps, "state" | "onRetry">) {
  const { motion } = useMziziHarness("transaction-row")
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
      <div
        data-slot="mzizi-transaction-row"
        data-portal="https://mzizi.dev/components/mzizi-transaction-row"
        data-loading
        role="listitem"
        className={cn("flex animate-pulse items-center gap-3 py-3", className)}
      >
        <div className="size-10 shrink-0 rounded-full bg-muted" />
        <div className="flex-1 space-y-2">
          <div className="h-3.5 w-1/3 rounded bg-muted" />
          <div className="h-2.5 w-1/4 rounded bg-muted" />
        </div>
        <div className="h-4 w-16 rounded bg-muted" />
      </div>
    )
  if (loading)
    return (
      <div
        data-slot="mzizi-transaction-row"
        data-loading
        role="listitem"
        className={cn("flex animate-pulse items-center gap-3 px-4 py-3", className)}
      >
        <div className="size-10 shrink-0 rounded-full bg-muted" />
        <div className="flex-1 space-y-2">
          <div className="h-3.5 w-1/3 rounded bg-muted" />
          <div className="h-2.5 w-1/4 rounded bg-muted" />
        </div>
        <div className="h-4 w-16 rounded bg-muted" />
      </div>
    )

  const tc = typeConfig[type]
  const sc = statusConfig[status]
  const Icon = tc.icon
  const time = typeof timestamp === "string" ? timestamp : timestamp.toLocaleDateString()

  return (
    <div
      data-slot="mzizi-transaction-row"
      style={animStyle}
      role="listitem"
      onClick={onClick}
      className={cn(
        "flex items-center gap-3 px-4 py-3",
        onClick &&
          "cursor-pointer transition-colors hover:bg-foreground/6 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
        className
      )}
    >
      <div
        className="flex size-10 shrink-0 items-center justify-center rounded-full"
        style={{ backgroundColor: `color-mix(in srgb, ${tc.color} 12%, transparent)` }}
      >
        <Icon className="size-5" style={{ color: tc.color }} />
      </div>
      <div className="min-w-0 flex-1">
        <div className="text-sm font-medium text-foreground">
          {description || counterparty || type}
        </div>
        <div className="mt-0.5 flex items-center gap-2 text-xs text-muted-foreground">
          <span>{time}</span>
          {status !== "completed" && (
            <span className="flex items-center gap-2 capitalize" style={{ color: sc.color }}>
              <sc.icon className="size-3" />
              {status}
            </span>
          )}
        </div>
      </div>
      <span className={cn("text-sm font-semibold tabular-nums")} style={{ color: tc.color }}>
        {tc.sign}
        {amount.toLocaleString()} {requireCurrency(currency, "mzizi-transaction-row", "currency", country)}
      </span>
    </div>
  )
}

export { MziziTransactionRow }
export type { MziziTransactionRowProps, TransactionType, TransactionStatus }
