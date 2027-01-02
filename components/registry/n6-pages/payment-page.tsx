"use client"
import * as React from "react"
import { requireCurrency } from "@/lib/money"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { Check } from "@/lib/icons"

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
        className="animate-pulse space-y-4 p-4"
      >
        <div className="h-8 w-1/2 rounded bg-muted" />
        <div className="h-48 rounded-[var(--radius-lg,14px)] bg-muted" />
        <div className="h-14 rounded-full bg-muted" />
      </main>
    )

  // Read at every step, so a missing currency shows at once and not when the person has paid.
  const paid = amount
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
      {step === "processing" && (
        <div className="flex flex-col items-center gap-4 py-16" role="status">
          <div className="size-16 animate-spin rounded-full border-4 border-muted border-t-primary" />
          <p className="text-sm text-muted-foreground">Processing payment...</p>
        </div>
      )}
      {/* Complete state */}
      {step === "complete" && (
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
      {children}
    </main>
  )
}
export type { PaymentStep, PaymentPageProps }
