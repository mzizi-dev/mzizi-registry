"use client"

import * as React from "react"
import { cn } from "@/lib/utils"
import { BadgeCheck, Star, User, Video } from "@/lib/icons"
import { useMziziHarness } from "@/lib/harness"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   NYUCHI PROVIDER CARD — Brand Component (Pre-Wired)
   Mineral: Malachite (health, wellness).
   Healthcare provider display with verification and booking.
   ✅ HARNESS  ✅ TOKENS  ✅ STRICT MINERAL RULES  ✅ TOUCH 45px+
   ═══════════════════════════════════════════════════════════════ */

interface MziziProviderCardProps {
  /** Renders the skeleton branch this component already implements. */
  loading?: boolean
  /** Draws the failed or the not found version: the request for the provider went wrong. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  name: string
  specialty: string
  avatarUrl?: string
  verified?: boolean
  verificationTier?: 0 | 1 | 2 | 3 | 4
  rating?: number
  reviewCount?: number
  telemedicine?: boolean
  available?: boolean
  nextSlot?: string
  location?: string
  onBook?: () => void
  onClick?: () => void
  className?: string
}

export function MziziProviderCard({ state: asked, onRetry, ...card }: MziziProviderCardProps) {
  // While it is asked for again it is loading, whatever the last answer was.
  const state = card.loading ? undefined : asked
  return (
    <SectionErrorBoundary
      section={card.name || "This provider"}
      size="inline"
      state={state}
      onRetry={onRetry}
      resetKey={card}
      // The app's own class places it in its list, so the failed version keeps it.
      frame={
        <div
          data-slot="mzizi-provider-card"
          role="article"
          className={cn(
            "flex flex-wrap items-center gap-x-3 rounded-[var(--radius-lg,14px)] bg-card px-4 py-3 shadow-soft",
            card.className
          )}
        >
          {state !== "missing" && (
            <span className="min-w-0 flex-auto text-sm font-medium text-foreground">
              {`${card.name ?? ""}`}
            </span>
          )}
        </div>
      }
    >
      <Provider {...card} />
    </SectionErrorBoundary>
  )
}

/** Drawn inside the boundary. */
function Provider({
  loading = false,
  name,
  specialty,
  avatarUrl,
  verified,
  verificationTier = 0,
  rating,
  reviewCount,
  telemedicine,
  available = true,
  nextSlot,
  location,
  onBook,
  onClick,
  className,
}: Omit<MziziProviderCardProps, "state" | "onRetry">) {
  const { motion } = useMziziHarness("provider-card")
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
        data-slot="mzizi-provider-card"
        data-portal="https://mzizi.dev/components/mzizi-provider-card"
        data-loading
        role="article"
        className={cn("animate-pulse space-y-3 rounded-[var(--radius-lg,14px)] bg-card p-4 shadow-soft", className)}
      >
        <div className="flex gap-3">
          <div className="size-12 shrink-0 rounded-full bg-muted" />
          <div className="flex-1 space-y-2">
            <div className="h-3.5 w-1/2 rounded bg-muted" />
            <div className="h-2.5 w-1/3 rounded bg-muted" />
            <div className="h-2.5 w-1/4 rounded bg-muted" />
          </div>
        </div>
      </div>
    )
  const tierMineral = [
    "muted-foreground",
    "var(--color-terracotta)",
    "var(--color-cobalt)",
    "var(--color-gold)",
    "var(--color-tanzanite)",
  ]
  return (
    <div
      data-slot="mzizi-provider-card"
      style={animStyle}
      role="article"
      onClick={onClick}
      className={cn(
        "rounded-[var(--radius-lg,14px)] shadow-soft bg-card p-4 transition-colors hover:ring-1 hover:ring-border focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
        onClick && "cursor-pointer",
        className
      )}
    >
      <div className="flex items-start gap-3">
        <div className="flex size-12 shrink-0 items-center justify-center overflow-hidden rounded-full bg-muted text-lg">
          {avatarUrl ? <img src={avatarUrl} alt={name} className="size-full object-cover" /> : <User className="size-5" aria-hidden="true" />}
        </div>
        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-2">
            <h3 className="truncate text-sm font-semibold text-foreground">{name}</h3>
            {verified && (
              <span className="shrink-0" style={{ color: tierMineral[verificationTier] }}>
                <BadgeCheck className="size-4" aria-hidden="true" />
                <span className="sr-only">Verified</span>
              </span>
            )}
          </div>
          <p className="text-sm text-muted-foreground">{specialty}</p>
          <div className="mt-1 flex items-center gap-2 text-sm text-muted-foreground">
            {rating && (
              <span
                className="inline-flex items-center gap-2 font-medium"
                style={{ color: "var(--color-gold)" }}
              >
                <Star className="size-4 fill-current" aria-hidden="true" />
                <span className="sr-only">Rating</span>
                {rating}
                {reviewCount ? ` (${reviewCount})` : ""}
              </span>
            )}
            {telemedicine && (
              <span className="inline-flex items-center gap-2 rounded-full bg-status-info-container px-1.5 py-0.5 text-status-info-on-container">
                <Video className="size-4" aria-hidden="true" />
                Tele
              </span>
            )}
            {location && <span>{location}</span>}
          </div>
        </div>
      </div>
      {(nextSlot || onBook) && (
        <div className="mt-3 flex items-center justify-between">
          {nextSlot && (
            <p className="text-sm text-muted-foreground">
              Next: <span className="font-medium text-foreground">{nextSlot}</span>
            </p>
          )}
          {onBook && (
            <button
              onClick={(e) => {
                e.stopPropagation()
                onBook()
              }}
              className={cn(
                "h-control-lg pointer-coarse:h-touch-min rounded-full px-4 text-sm font-medium transition-opacity hover:opacity-80",
                available
                  ? "bg-primary text-primary-foreground"
                  : "bg-secondary text-muted-foreground"
              )}
            >
              {available ? "Book" : "Unavailable"}
            </button>
          )}
        </div>
      )}
    </div>
  )
}
