"use client"

// ── INFRASTRUCTURE HARNESS (auto-wired) ──
// Every brand component participates in observability, motion, a11y,
// and health monitoring via the harness. Zero manual config.
import { useMziziHarness } from "@/lib/harness"

import * as React from "react"
import { QrCode, Calendar, MapPin, Ticket, Check, X, ArrowRightLeft } from "@/lib/icons"
import { formatTicketPrice, localeIn, requireCurrency } from "@/lib/money"
import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

type TicketStatus = "valid" | "used" | "cancelled" | "transferred"

const statusConfig: Record<
  TicketStatus,
  { label: string; color: string; icon: React.ComponentType<React.SVGProps<SVGSVGElement>> }
> = {
  valid: { label: "Valid", color: "var(--status-success)", icon: Check },
  used: { label: "Used", color: "var(--status-neutral)", icon: Check },
  cancelled: { label: "Cancelled", color: "var(--destructive)", icon: X },
  transferred: { label: "Transferred", color: "var(--status-info)", icon: ArrowRightLeft },
}

interface MziziTicketCardProps {
  /** Renders the skeleton branch this component already implements. */
  loading?: boolean
  /** Draws the failed or the not found version: the request for the ticket went wrong. It is not said to be valid then. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  eventTitle: string
  eventDate: string
  eventVenue?: string
  tierName?: string
  tierPrice?: string | number
  /** ISO 4217 for numeric ticket prices. Required with a numeric price other than 0: there is no default. */
  currency?: string
  /** The country the amount is priced in, as two letters ("ZW"), where it has no currency of its own. Not the reader's. */
  country?: string
  /** BCP 47 locale. Omit to keep the runtime's own. */
  locale?: string
  ticketCode?: string
  status?: TicketStatus
  qrValue?: string
  mineral?: "malachite" | "cobalt" | "gold" | "tanzanite" | "terracotta"
  onTap?: () => void
  className?: string
}

function MziziTicketCard({ state: asked, onRetry, ...card }: MziziTicketCardProps) {
  // While it is asked for again it is loading, whatever the last answer was.
  const state = card.loading ? undefined : asked
  return (
    <SectionErrorBoundary
      section="Your ticket"
      level={3}
      state={state}
      onRetry={onRetry}
      resetKey={card}
      // The app's own class places it in its list, so the failed version keeps it.
      frame={<div data-slot="mzizi-ticket-card" role="article" className={card.className} />}
    >
      <TicketFace {...card} />
    </SectionErrorBoundary>
  )
}

/** Drawn inside the boundary. */
function TicketFace({
  loading = false,
  eventTitle,
  eventDate,
  eventVenue,
  tierName = "General Admission",
  tierPrice,
  currency,
  country,
  locale,
  ticketCode,
  status = "valid",
  mineral = "malachite",
  onTap,
  className,
}: Omit<MziziTicketCardProps, "state" | "onRetry">) {
  const { motion } = useMziziHarness("ticket-card")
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
        data-slot="mzizi-ticket-card"
        data-portal="https://mzizi.dev/components/mzizi-ticket-card"
        data-loading
        role="article"
        className={cn("animate-pulse space-y-3 rounded-[var(--radius-lg,14px)] bg-card p-4 shadow-soft", className)}
      >
        <div className="h-24 rounded-[var(--radius-md,12px)] bg-muted" />
        <div className="h-3.5 w-2/3 rounded bg-muted" />
        <div className="h-2.5 w-1/2 rounded bg-muted" />
      </div>
    )

  const sc = statusConfig[status]
  const StatusIcon = sc.icon
  const mineralColors: Record<string, string> = {
    malachite: "var(--color-malachite)",
    cobalt: "var(--color-cobalt)",
    gold: "var(--color-gold)",
    tanzanite: "var(--color-tanzanite)",
    terracotta: "var(--color-terracotta)",
  }
  const accent = mineralColors[mineral]

  return (
    <div
      data-slot="mzizi-ticket-card"
      style={animStyle}
      role="article"
      data-status={status}
      onClick={onTap}
      className={cn(
        "overflow-hidden rounded-[var(--radius-card,14px)] bg-card shadow-soft",
        onTap &&
          "cursor-pointer transition-colors hover:ring-1 hover:ring-border focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
        className
      )}
    >
      {/* Top section: event info */}
      <div className="border-b border-dashed border-border px-4 py-3">
        <div className="flex items-start justify-between">
          <div className="min-w-0 flex-1">
            <h4 className="font-serif text-base font-bold text-foreground">{eventTitle}</h4>
            <div className="mt-1.5 flex flex-col gap-2 text-xs text-muted-foreground">
              <span className="flex items-center gap-2">
                <Calendar className="size-3" />
                {eventDate}
              </span>
              {eventVenue && (
                <span className="flex items-center gap-2">
                  <MapPin className="size-3" />
                  {eventVenue}
                </span>
              )}
            </div>
          </div>
          {/* Status badge */}
          <span
            className="flex items-center gap-2 rounded-full px-2 py-0.5 text-sm font-semibold"
            style={{
              backgroundColor: `color-mix(in srgb, ${sc.color} 15%, transparent)`,
              color: sc.color,
            }}
          >
            <StatusIcon className="size-3" strokeWidth={2.5} />
            {sc.label}
          </span>
        </div>
      </div>

      {/* Bottom section: tier + QR area */}
      <div className="flex items-center gap-4 px-4 py-3">
        {/* QR placeholder */}
        <div
          className="flex size-16 shrink-0 items-center justify-center rounded-sm"
          style={{ backgroundColor: `color-mix(in srgb, ${accent} 10%, transparent)` }}
        >
          <QrCode
            className="size-8"
            style={{ color: accent, opacity: status === "valid" ? 1 : 0.3 }}
          />
        </div>
        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-2">
            <Ticket className="size-3.5" style={{ color: accent }} />
            <span className="text-sm font-medium text-foreground">{tierName}</span>
          </div>
          {tierPrice != null && (
            <div className="mt-0.5 text-xs text-muted-foreground">
              {typeof tierPrice === "number"
                ? tierPrice === 0
                  ? "Free"
                  : formatTicketPrice(tierPrice, requireCurrency(currency, "mzizi-ticket-card", "currency", country), localeIn(locale, country))
                : tierPrice}
            </div>
          )}
          {ticketCode && (
            <div className="mt-1 font-mono text-sm tracking-wider text-muted-foreground/60">
              {ticketCode}
            </div>
          )}
        </div>
      </div>

      {/* Mineral accent strip at bottom */}
      <div
        className="h-1"
        style={{ backgroundColor: accent, opacity: status === "valid" ? 1 : 0.2 }}
      />
    </div>
  )
}

export { MziziTicketCard }
export type { MziziTicketCardProps, TicketStatus }
