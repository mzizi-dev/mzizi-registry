"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { Check } from "@/lib/icons"
import { PageErrorBoundary, SectionErrorBoundary } from "@/components/ui/section-error-boundary"
type BookingStep = "select" | "schedule" | "provider" | "confirm" | "booked"
interface BookingPageProps {
  step?: BookingStep
  serviceName?: string
  children?: React.ReactNode
  loading?: boolean
  /** Draws the failed or the not found version: how the booking stands isn't known, so it is never said to be confirmed. */
  state?: "failed" | "missing"
  /** Asks how the booking stands. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}
export function BookingPage({
  step = "select",
  serviceName,
  children,
  loading = false,
  state,
  onRetry,
  className,
}: BookingPageProps) {
  const { motion } = useMziziHarness("booking-page")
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
      <main
        data-slot="booking-page"
        data-portal="https://mzizi.dev/components/booking-page"
        data-loading
        role="main"
        className={cn("mx-auto max-w-md animate-pulse space-y-4 p-4", className)}
      >
        <div className="h-8 w-1/2 rounded bg-muted" />
        <div className="h-48 rounded-[var(--radius-lg,14px)] bg-muted" />
      </main>
    )
  return (
    <main
      data-slot="booking-page"
      data-step={step}
      role="main"
      aria-label={serviceName ? `Book ${serviceName}` : "Booking"}
      style={animStyle}
      className={cn("mx-auto flex max-w-md flex-col gap-6 p-4", className)}
    >
      {step === "booked" && !state ? (
        <div className="flex flex-col items-center gap-4 py-12">
          <div className="flex size-16 items-center justify-center rounded-full bg-status-success/15">
            <Check size={32} />
          </div>
          <p className="text-xl font-bold">Booking Confirmed</p>
          {serviceName && <p className="text-sm text-muted-foreground">{serviceName}</p>}
        </div>
      ) : (
        <>
          {serviceName && <h1 className="text-xl font-bold">{serviceName}</h1>}
          <SectionErrorBoundary
            section="Your booking"
            state={state}
            onRetry={onRetry}
            message={
              step === "confirm" || step === "booked"
                ? "It isn't known yet whether the booking went through. Look at your bookings before you book again."
                : undefined
            }
          >
            <PageErrorBoundary section="This step" onRetry={onRetry} resetKey={step}>
              {children}
            </PageErrorBoundary>
          </SectionErrorBoundary>
        </>
      )}
    </main>
  )
}
export type { BookingStep, BookingPageProps }
