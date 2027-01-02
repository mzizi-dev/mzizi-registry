"use client"

import * as React from "react"
import { requireCurrency } from "@/lib/money"
import { cn } from "@/lib/utils"
import { CreditCard, Lock } from "@/lib/icons"
import { useMziziHarness } from "@/lib/harness"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   PAYMENT SUMMARY — Brand Component (Pre-Wired)
   
   The branded checkout and payment confirmation, in the currency the
   app passes, with an escrow indicator.
   Dynamic mineral accent via --brand-accent.
   ✅ HARNESS  ✅ TOKENS  ✅ STRICT MINERAL RULES  ✅ TOUCH 45px+
   ═══════════════════════════════════════════════════════════════ */

interface LineItem {
  label: string
  amount: string
  type?: "item" | "discount" | "fee" | "tax"
}
interface MziziPaymentSummaryProps {
  /** Renders the skeleton branch this component already implements. */
  loading?: boolean
  /** Draws the failed or the not found version: the request for the total went wrong. There is nothing to pay from then. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  /** What is being purchased */
  title: string
  /** Additional context (seller, event name, route) */
  subtitle?: string
  /** Line items */
  items: LineItem[]
  /** Total amount */
  total: string
  /** An ISO 4217 code. Or pass `country`: there is no default. */
  currency?: string
  /** The country the amount is priced in, as two letters ("ZW"), where it has no currency of its own. Not the reader's. */
  country?: string
  /** Payment method label */
  paymentMethod?: string
  /** Whether payment is escrow-backed */
  escrow?: boolean
  /** Confirm button label */
  confirmLabel?: string
  /** Confirm handler */
  onConfirm?: () => void
  /** Cancel handler */
  onCancel?: () => void
  /** Processing state */
  processing?: boolean
  className?: string
}

export function MziziPaymentSummary({ state: asked, onRetry, ...card }: MziziPaymentSummaryProps) {
  // While it is asked for again it is loading, whatever the last answer was.
  const state = card.loading ? undefined : asked
  return (
    <SectionErrorBoundary
      section="The total"
      level={3}
      state={state}
      onRetry={onRetry}
      resetKey={card}
      // The app's own class places it in its list, so the failed version keeps it.
      frame={
        <div data-slot="mzizi-payment-summary" role="region" aria-label="Payment summary" className={card.className} />
      }
    >
      <Summary {...card} />
    </SectionErrorBoundary>
  )
}

/** Drawn inside the boundary. */
function Summary({
  loading = false,
  title,
  subtitle,
  items,
  total,
  currency,
  country,
  paymentMethod,
  escrow,
  confirmLabel = "Pay Now",
  onConfirm,
  onCancel,
  processing = false,
  className,
}: Omit<MziziPaymentSummaryProps, "state" | "onRetry">) {
  const { motion } = useMziziHarness("payment-summary")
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
        data-slot="mzizi-payment-summary"
        data-portal="https://mzizi.dev/components/mzizi-payment-summary"
        data-loading
        role="region"
        aria-label="Payment summary"
        className={cn("animate-pulse overflow-hidden rounded-[var(--radius-lg,14px)] bg-card shadow-soft", className)}
      >
        <div className="space-y-2 border-b border-border px-4 py-3">
          <div className="h-3.5 w-1/3 rounded bg-muted" />
          <div className="h-2.5 w-1/4 rounded bg-muted" />
        </div>
        <div className="space-y-2 px-4 py-3">
          {Array.from({ length: 3 }).map((_, i) => (
            <div key={i} className="flex justify-between">
              <div className="h-3 w-1/3 rounded bg-muted" />
              <div className="h-3 w-16 rounded bg-muted" />
            </div>
          ))}
        </div>
        <div className="flex justify-between border-t border-border px-4 py-3">
          <div className="h-3.5 w-12 rounded bg-muted" />
          <div className="h-5 w-24 rounded bg-muted" />
        </div>
        <div className="border-t border-border p-4">
          <div className="h-14 rounded-full bg-muted" />
        </div>
      </div>
    )

  return (
    <div
      data-slot="mzizi-payment-summary"
      style={animStyle}
      role="region"
      aria-label="Payment summary"
      className={cn(
        "overflow-hidden rounded-[var(--radius-lg,14px)] shadow-soft bg-card",
        className
      )}
    >
      {/* Header */}
      <div className="border-b border-border px-4 py-3">
        <h3
          className="text-sm font-semibold text-foreground"
        >
          {title}
        </h3>
        {subtitle && <p className="mt-0.5 text-sm text-muted-foreground">{subtitle}</p>}
      </div>

      {/* Line items. With none, the total stands by itself. */}
      {items.length > 0 && (
        <div className="space-y-2 px-4 py-3">
          {items.map((item, i) => (
            <div key={i} className="flex items-center justify-between text-sm">
              <span
                className={cn(
                  item.type === "discount"
                    ? "text-status-success-text"
                    : item.type === "fee" || item.type === "tax"
                      ? "text-muted-foreground"
                      : "text-foreground"
                )}
              >
                {item.label}
              </span>
              <span
                className={cn(
                  "font-medium",
                  item.type === "discount"
                    ? "text-status-success-text"
                    : "text-foreground"
                )}
              >
                {item.type === "discount" ? "-" : ""}
                {item.amount}
              </span>
            </div>
          ))}
        </div>
      )}

      {/* Total */}
      <div className="flex items-center justify-between border-t border-border px-4 py-3">
        <span className="text-sm font-semibold text-foreground">Total</span>
        <span className="text-lg font-bold text-foreground">
          {new Intl.NumberFormat(undefined, {
            style: "currency",
            currency: requireCurrency(currency, "mzizi-payment-summary", "currency", country),
          }).format(Number(total) || 0)}
        </span>
      </div>

      {/* Payment method + escrow */}
      {(paymentMethod || escrow) && (
        <div className="flex items-center justify-between border-t border-border px-4 py-2.5 text-sm text-muted-foreground">
          {paymentMethod && (
            <span className="inline-flex items-center gap-2">
              <CreditCard className="size-4 shrink-0" aria-hidden="true" />
              {paymentMethod}
            </span>
          )}
          {escrow && (
            <span className="inline-flex items-center gap-2 rounded-full bg-status-success-container px-2 py-0.5 font-medium text-status-success-on-container">
              <Lock className="size-4" aria-hidden="true" />
              Escrow protected
            </span>
          )}
        </div>
      )}

      {/* Actions */}
      {(onConfirm || onCancel) && (
        <div className="space-y-2 border-t border-border p-4">
          {onConfirm && (
            <button
              onClick={onConfirm}
              disabled={processing}
              className={cn(
                "flex h-14 w-full items-center justify-center rounded-full text-[15px] font-semibold transition-opacity",
                processing
                  ? "cursor-not-allowed bg-muted text-muted-foreground"
                  : "bg-primary text-primary-foreground hover:opacity-80"
              )}
            >
              {processing ? "Processing..." : confirmLabel}
            </button>
          )}
          {onCancel && (
            <button
              onClick={onCancel}
              className="flex h-12 w-full items-center justify-center rounded-full bg-secondary text-sm font-medium text-foreground hover:bg-secondary/80 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
            >
              Cancel
            </button>
          )}
        </div>
      )}
    </div>
  )
}
