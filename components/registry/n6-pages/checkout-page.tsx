"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { Check } from "@/lib/icons"
import { PageErrorBoundary, SectionErrorBoundary } from "@/components/ui/section-error-boundary"
type CheckoutStep = "cart" | "shipping" | "payment" | "review" | "processing" | "confirmed"
interface CheckoutPageProps {
  step?: CheckoutStep
  orderSummary?: React.ReactNode
  children?: React.ReactNode
  loading?: boolean
  /** Draws the failed or the not found version: how the order stands isn't known, so it is never said to be confirmed. */
  state?: "failed" | "missing"
  /** Asks how the order stands. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}
const STEPS: CheckoutStep[] = ["cart", "shipping", "payment", "review"]
export function CheckoutPage({
  step = "cart",
  orderSummary,
  children,
  loading = false,
  state,
  onRetry,
  className,
}: CheckoutPageProps) {
  const { motion } = useMziziHarness("checkout-page")
  const animStyle = React.useMemo(
    () =>
      motion.prefersReduced
        ? {}
        : {
            animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both`,
          },
    [motion]
  )
  const idx = STEPS.indexOf(step)
  if (loading)
    return (
      <main
        data-slot="checkout-page"
        data-portal="https://mzizi.dev/components/checkout-page"
        data-loading
        role="main"
        className={cn("mx-auto max-w-lg animate-pulse space-y-4 p-4", className)}
      >
        <div className="h-4 rounded bg-muted" />
        <div className="h-48 rounded-[var(--radius-lg,14px)] bg-muted" />
        <div className="h-14 rounded-full bg-muted" />
      </main>
    )
  return (
    <main
      data-slot="checkout-page"
      data-step={step}
      role="main"
      aria-label="Checkout"
      style={animStyle}
      className={cn("mx-auto flex max-w-lg flex-col gap-6 p-4", className)}
    >
      {step !== "processing" && step !== "confirmed" && (
        <nav aria-label="Checkout steps" className="flex gap-2">
          {STEPS.map((s, i) => (
            <div
              key={s}
              className={cn(
                "h-1 flex-1 rounded-full transition-colors",
                i <= idx ? "bg-primary" : "bg-muted"
              )}
            />
          ))}
        </nav>
      )}
      {step === "confirmed" && !state && (
        <div className="flex flex-col items-center gap-4 py-12">
          <div className="flex size-16 items-center justify-center rounded-full bg-status-success/15">
            <Check size={32} />
          </div>
          <p className="text-xl font-bold">Order Confirmed</p>
        </div>
      )}
      <SectionErrorBoundary
        section="Your order"
        state={state}
        onRetry={onRetry}
        message={
          step === "review" || step === "processing" || step === "confirmed"
            ? "It isn't known yet whether the order went through. Look at your orders before you order again."
            : undefined
        }
      >
        <PageErrorBoundary section="This step" onRetry={onRetry} resetKey={step}>
          {children}
        </PageErrorBoundary>
      </SectionErrorBoundary>
      {orderSummary && (
        <aside aria-label="Order summary">
          <SectionErrorBoundary section="The order summary">{orderSummary}</SectionErrorBoundary>
        </aside>
      )}
    </main>
  )
}
export type { CheckoutStep, CheckoutPageProps }
