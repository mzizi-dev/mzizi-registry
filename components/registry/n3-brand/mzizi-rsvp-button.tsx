"use client"

// ── INFRASTRUCTURE HARNESS (auto-wired) ──
// Every brand component participates in observability, motion, a11y,
// and health monitoring via the harness. Zero manual config.
import { useMziziHarness } from "@/lib/harness"

import * as React from "react"
import { Check, Clock, X, Ticket, Loader2, Users } from "@/lib/icons"
import { formatTicketPrice, localeIn, requireCurrency } from "@/lib/money"
import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

type RSVPStatus = "none" | "pending" | "confirmed" | "waitlisted" | "declined"

const statusDisplay: Record<
  RSVPStatus,
  {
    label: string
    icon: React.ComponentType<{ className?: string; strokeWidth?: number }>
    bg: string
    fg: string
  }
> = {
  none: {
    label: "RSVP",
    icon: Ticket,
    bg: "bg-primary",
    fg: "text-primary-foreground",
  },
  pending: {
    label: "Pending",
    icon: Clock,
    bg: "bg-[color-mix(in_srgb,var(--status-warning)_15%,transparent)]",
    fg: "text-status-warning-text",
  },
  confirmed: {
    label: "Confirmed",
    icon: Check,
    bg: "bg-[color-mix(in_srgb,var(--status-success)_15%,transparent)]",
    fg: "text-status-success-text",
  },
  waitlisted: {
    label: "Waitlisted",
    icon: Users,
    bg: "bg-[color-mix(in_srgb,var(--color-tanzanite)_15%,transparent)]",
    fg: "text-tanzanite-text",
  },
  declined: {
    label: "Declined",
    icon: X,
    bg: "bg-[color-mix(in_srgb,var(--destructive)_15%,transparent)]",
    fg: "text-destructive-text",
  },
}

interface MziziRSVPButtonProps {
  status?: RSVPStatus
  price?: string | number
  /** ISO 4217 for numeric ticket prices. Required with a numeric price other than 0: there is no default. */
  currency?: string
  /** The country the amount is priced in, as two letters ("ZW"), where it has no currency of its own. Not the reader's. */
  country?: string
  /** BCP 47 locale. Omit to keep the existing runtime locale. */
  locale?: string
  spotsRemaining?: number
  loading?: boolean
  /** Draws the failed or the not found version: the request for the answer went wrong. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  disabled?: boolean
  onRSVP?: () => void
  onCancel?: () => void
  full?: boolean
  className?: string
}

function MziziRSVPButton({ state: asked, onRetry, ...card }: MziziRSVPButtonProps) {
  // While it is asked for again it is loading, whatever the last answer was.
  const state = card.loading ? undefined : asked
  return (
    <SectionErrorBoundary
      section="Tickets"
      size="inline"
      state={state}
      onRetry={onRetry}
      resetKey={card}
      // The app's own class places it in its list, so the failed version keeps it.
      frame={
        <div data-slot="mzizi-rsvp-button" className={cn("flex text-sm text-muted-foreground", card.className)} />
      }
    >
      <Rsvp {...card} />
    </SectionErrorBoundary>
  )
}

/** Drawn inside the boundary. */
function Rsvp({
  status = "none",
  price,
  currency,
  country,
  locale,
  spotsRemaining,
  loading = false,
  disabled = false,
  onRSVP,
  onCancel,
  full = true,
  className,
}: Omit<MziziRSVPButtonProps, "state" | "onRetry">) {
  const { motion, announce } = useMziziHarness("rsvp-button")
  const previous = React.useRef(status)
  React.useEffect(() => {
    if (status !== previous.current && status !== "none") {
      announce(`RSVP ${statusDisplay[status].label.toLowerCase()}`)
    }
    previous.current = status
  }, [announce, status])
  const animStyle = React.useMemo(
    () =>
      motion.prefersReduced
        ? {}
        : {
            animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both`,
          },
    [motion]
  )

  const config = statusDisplay[status]
  const Icon = loading ? Loader2 : config.icon
  const isActioned = status !== "none"
  const isFree = price === "Free" || price === 0

  const priceLabel =
    typeof price === "number" && price !== 0
      ? formatTicketPrice(price, requireCurrency(currency, "mzizi-rsvp-button", "currency", country), localeIn(locale, country))
      : price

  const label = loading
    ? "Processing…"
    : status === "none"
      ? isFree
        ? "RSVP — Free"
        : `Get Tickets${priceLabel ? ` — ${priceLabel}` : ""}`
      : config.label

  return (
    <div
      data-slot="mzizi-rsvp-button"
      data-portal="https://mzizi.dev/components/mzizi-rsvp-button"
      className={cn("flex flex-col gap-2", full && "w-full", className)}
      style={animStyle}
    >
      <button
        type="button"
        onClick={isActioned ? onCancel : onRSVP}
        disabled={disabled || loading}
        aria-label={label}
        className={cn(
          "flex h-[53px] min-h-[48px] items-center justify-center gap-2 rounded-full text-[17px] font-semibold transition-all",
          "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
          "disabled:opacity-50",
          config.bg,
          config.fg,
          full ? "w-full" : "px-6"
        )}
      >
        <Icon className={cn("size-5", loading && "animate-spin")} strokeWidth={2.2} />
        {label}
      </button>
      {spotsRemaining != null && status === "none" && (
        <span className="text-center text-sm text-muted-foreground">
          {spotsRemaining} spots remaining
        </span>
      )}
    </div>
  )
}

export { MziziRSVPButton }
export type { MziziRSVPButtonProps, RSVPStatus }
