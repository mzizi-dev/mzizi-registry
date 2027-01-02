"use client"

import * as React from "react"
import { requireCurrency } from "@/lib/money"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { EmptyState } from "@/components/ui/app-empty-state"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   PAYMENT MANDATE CARD — Agentic Component (AP2, inline)

   Inline payment authorization rendered in the AI client. Selects a
   payment handler (rail) and authorizes an AP2 Payment Mandate — no
   browser checkout, no card details leaving the wallet.

   ✅ HARNESS  ✅ TOKENS  ✅ A11Y  ✅ TOUCH 45px+
   ═══════════════════════════════════════════════════════════════ */

export interface PaymentHandlerOption {
  id: string
  label: string
  kind: string
}

export interface MziziPaymentMandateCardProps {
  summary: string
  amount: number
  currency?: string
  /** The country the amount is priced in, as two letters ("ZW"), where it has no currency of its own. Not the reader's. */
  country?: string
  intentMandateId?: string
  cartMandateId?: string
  handlers: PaymentHandlerOption[]
  onAuthorize: (handlerId: string) => Promise<void>
  error?: string | null
  /** The list is still on its way: it doesn't say yet that there is nothing in it. */
  loading?: boolean
  /** Draws the failed or the not found version: the list didn't come. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  /** What it says when there is nothing in it. */
  emptyTitle?: string
  emptyMessage?: string
  className?: string
}

export function MziziPaymentMandateCard({
  summary,
  amount,
  currency: given,
  country,
  intentMandateId,
  cartMandateId,
  handlers,
  onAuthorize,
  error,
  loading = false,
  state,
  onRetry,
  emptyTitle = "No way to pay yet",
  emptyMessage,
  className,
}: MziziPaymentMandateCardProps) {
  const { log, motion } = useMziziHarness("payment-mandate-card")
  const [picked, setPicked] = React.useState<string>()
  // The handlers can come later than the card, or change. The first one is chosen until the reader
  // chooses, and one that they chose and that is gone is never swapped for another.
  const handler =
    (picked === undefined ? handlers[0] : handlers.find((h) => h.id === picked))?.id ?? ""
  const [pending, setPending] = React.useState(false)
  const failed = loading ? undefined : state
  const currency = requireCurrency(given, "mzizi-payment-mandate-card", "currency", country)
  const fmt = new Intl.NumberFormat(undefined, { style: "currency", currency }).format(amount)

  async function authorize() {
    if (!handler || failed || pending) return
    setPending(true)
    log.info("mandate_authorize", { handler })
    try {
      await onAuthorize(handler)
    } finally {
      setPending(false)
    }
  }

  const animStyle = motion.prefersReduced
    ? undefined
    : { animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both` }

  return (
    <div
      data-slot="mzizi-payment-mandate-card"
      data-portal="https://mzizi.dev/components/mzizi-payment-mandate-card"
      role="dialog"
      aria-label="Authorize payment"
      aria-modal="true"
      style={animStyle}
      className={cn(
        "w-full max-w-sm rounded-[var(--radius-xl,17px)]",
        "bg-card p-6 text-card-foreground shadow-soft",
        className
      )}
    >
      <header className="mb-4 space-y-2">
        <h2 className="text-lg font-semibold tracking-tight">Confirm payment</h2>
        <p className="text-sm text-muted-foreground">{summary}</p>
      </header>

      <div className="mb-4 flex items-baseline justify-between rounded-[var(--radius,10px)] border border-border bg-background px-4 py-3">
        <span className="text-sm text-muted-foreground">Total</span>
        <span className="text-xl font-semibold">{fmt}</span>
      </div>

      {failed ? (
        <SectionErrorBoundary
          section="The ways to pay"
          look="plain"
          level={3}
          state={failed}
          onRetry={onRetry}
        />
      ) : !loading && handlers.length === 0 ? (
        <EmptyState look="plain" level={3} title={emptyTitle} message={emptyMessage} />
      ) : (
        <fieldset className="mb-4 grid gap-2">
          <legend className="mb-1 text-sm font-medium">Pay with</legend>
          {handlers.map((h) => {
            const active = h.id === handler
            return (
              <label
                key={h.id}
                className={cn(
                  "flex min-h-[48px] cursor-pointer items-center justify-between rounded-[var(--radius,10px)] border px-4 text-sm",
                  active
                    ? "border-primary bg-foreground/6"
                    : "border-border bg-background hover:bg-foreground/6"
                )}
              >
                <span className="font-medium">{h.label}</span>
                <input
                  type="radio"
                  name="payment-handler"
                  value={h.id}
                  checked={active}
                  onChange={() => setPicked(h.id)}
                  className="size-7 pointer-coarse:size-touch-min accent-primary focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
                />
              </label>
            )
          })}
        </fieldset>
      )}

      {(intentMandateId || cartMandateId) && (
        <p className="mb-3 text-xs text-muted-foreground">
          AP2 mandate chain{intentMandateId ? ` · intent ${intentMandateId.slice(0, 8)}` : ""}
          {cartMandateId ? ` · cart ${cartMandateId.slice(0, 8)}` : ""}
        </p>
      )}

      {error && (
        <p role="alert" className="mb-3 text-sm text-destructive-text">
          {error}
        </p>
      )}

      {!failed && handlers.length > 0 && (
        <button
          type="button"
          onClick={authorize}
          disabled={pending || !handler}
          className={cn(
            "inline-flex min-h-[48px] w-full items-center justify-center rounded-[var(--radius,10px)]",
            "bg-primary px-4 text-sm font-semibold text-primary-foreground",
            "transition-opacity hover:opacity-90 disabled:opacity-60",
            "focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
          )}
        >
          {pending ? "Authorizing…" : `Authorize ${fmt}`}
        </button>
      )}

      <p className="mt-3 text-center text-xs text-muted-foreground">
        Signed as an AP2 Payment Mandate. No card details leave your wallet.
      </p>
    </div>
  )
}
