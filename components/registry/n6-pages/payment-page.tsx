"use client"
import * as React from "react"
import { requireCurrency } from "@/lib/money"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { Check } from "@/lib/icons"
import { PageErrorBoundary, SectionErrorBoundary } from "@/components/ui/section-error-boundary"

type PaymentStep = "amount" | "recipient" | "method" | "confirm" | "processing" | "complete"

interface PaymentPageProps {
  step?: PaymentStep
  recipient?: { name: string; avatar?: string; address?: string }
  amount?: number
  /** The currency's code. With `amount`, pass this or `country`: there is no default. */
  currency?: string
  /** The country the amount is priced in, as two letters ("ZW"), where it has no currency of its own. Not the reader's. */
  country?: string
  children?: React.ReactNode
  loading?: boolean
  /** Draws the failed or the not found version: how the payment stands isn't known, so it is never said to be sent. */
  state?: "failed" | "missing"
  /** Asks how the payment stands. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}

const STEPS: PaymentStep[] = ["amount", "recipient", "method", "confirm"]

export function PaymentPage({
  step = "amount",
  recipient,
  amount,
  currency,
  country,
  children,
  loading = false,
  state,
  onRetry,
  className,
}: PaymentPageProps) {
  const { motion } = useMziziHarness("payment-page")
  const animStyle = React.useMemo(
    () =>
      motion.prefersReduced
        ? {}
        : {
            animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both`,
          },
    [motion]
  )
  const currentIdx = STEPS.indexOf(step)

  if (loading)
    return (
      <main
        data-slot="payment-page"
        data-portal="https://mzizi.dev/components/payment-page"
        data-loading
        role="main"
        className={cn("animate-pulse space-y-4 p-4", className)}
      >
        <div className="h-8 w-1/2 rounded bg-muted" />
        <div className="h-48 rounded-[var(--radius-lg,14px)] bg-muted" />
        <div className="h-14 rounded-full bg-muted" />
      </main>
    )

  // Read at every step, so a missing currency shows at once and not when the person has paid. A
  // payment that failed says no sum, and may not know its currency.
  const paid = amount && !state
    ? new Intl.NumberFormat(undefined, {
        style: "currency",
        currency: requireCurrency(currency, "payment-page", "currency", country),
      }).format(amount)
    : null

  return (
    <main
      data-slot="payment-page"
      data-step={step}
      role="main"
      aria-label="Payment"
      style={animStyle}
      className={cn("mx-auto flex max-w-md flex-col gap-6 p-4", className)}
    >
      {/* Progress */}
      {step !== "processing" && step !== "complete" && (
        <nav aria-label="Payment steps" className="flex gap-2">
          {STEPS.map((s, i) => (
            <div
              key={s}
              className={cn(
                "h-1 flex-1 rounded-full transition-colors",
                i <= currentIdx ? "bg-primary" : "bg-muted"
              )}
            />
          ))}
        </nav>
      )}
      {/* Processing state */}
      {step === "processing" && !state && (
        <div className="flex flex-col items-center gap-4 py-16" role="status">
          <div className="size-16 animate-spin rounded-full border-4 border-muted border-t-primary" />
          <p className="text-sm text-muted-foreground">Processing payment...</p>
        </div>
      )}
      {/* Complete state */}
      {step === "complete" && !state && (
        <div className="flex flex-col items-center gap-4 py-16">
          <div className="flex size-16 items-center justify-center rounded-full bg-status-success/15">
            <Check size={32} color="var(--status-success)" />
          </div>
          <p className="text-lg font-semibold">Payment Sent</p>
          {paid && (
            <p className="text-2xl font-bold">
              {paid}
            </p>
          )}
          {recipient && <p className="text-sm text-muted-foreground">to {recipient.name}</p>}
        </div>
      )}
      <SectionErrorBoundary
        section="Your payment"
        state={state}
        onRetry={onRetry}
        message={
          step === "confirm" || step === "processing" || step === "complete"
            ? "It isn't known yet whether the money was sent. Look at your transactions before you pay again."
            : undefined
        }
      >
        <PageErrorBoundary section="This step" onRetry={onRetry} resetKey={step}>
          {children}
        </PageErrorBoundary>
      </SectionErrorBoundary>
    </main>
  )
}
export type { PaymentStep, PaymentPageProps }
