"use client"

import * as React from "react"
import { requireCurrency } from "@/lib/money"
import { cn } from "@/lib/utils"
import { Car, Navigation, Shuffle } from "@/lib/icons"
import { useMziziHarness } from "@/lib/harness"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   NYUCHI ROUTE PLANNER — Brand Component (Pre-Wired)
   Mineral: Gold (commerce, transport, movement).
   Composes route-card + stop-card + itinerary-timeline + fare-calculator.
   ✅ HARNESS  ✅ TOKENS  ✅ STRICT MINERAL RULES  ✅ TOUCH 45px+
   ═══════════════════════════════════════════════════════════════ */

interface RouteStop {
  name: string
  time?: string
  type?: "origin" | "stop" | "transfer" | "destination"
}
interface MziziRoutePlannerProps {
  /** Renders the skeleton branch this component already implements. */
  loading?: boolean
  /** Draws the failed or the not found version: the request for the route went wrong. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  origin: string
  destination: string
  stops?: RouteStop[]
  mode?: "bus" | "kombi" | "taxi" | "walk" | "mixed"
  duration?: string
  distance?: string
  fare?: string
  /** The currency's code. With `fare`, pass this or `country`: there is no default. */
  currency?: string
  /** The country the amount is priced in, as two letters ("ZW"), where it has no currency of its own. Not the reader's. */
  country?: string
  departureTime?: string
  arrivalTime?: string
  onBook?: () => void
  onSave?: () => void
  onClick?: () => void
  className?: string
}

const modeIcons = { bus: Car, kombi: Car, taxi: Car, walk: Navigation, mixed: Shuffle } as const

export function MziziRoutePlanner({ state: asked, onRetry, ...card }: MziziRoutePlannerProps) {
  // While it is asked for again it is loading, whatever the last answer was.
  const state = card.loading ? undefined : asked
  return (
    <SectionErrorBoundary
      section="This route"
      level={3}
      state={state}
      onRetry={onRetry}
      resetKey={card}
      // The app's own class places it in its list, so the failed version keeps it.
      frame={
        <div data-slot="mzizi-route-planner" role="article" className={card.className} />
      }
    >
      <Route {...card} />
    </SectionErrorBoundary>
  )
}

/** Drawn inside the boundary. */
function Route({
  loading = false,
  origin,
  destination,
  stops = [],
  mode = "bus",
  duration,
  distance,
  fare,
  currency,
  country,
  departureTime,
  arrivalTime,
  onBook,
  onSave,
  onClick,
  className,
}: Omit<MziziRoutePlannerProps, "state" | "onRetry">) {
  const { motion } = useMziziHarness("route-planner")
  const ModeIcon = modeIcons[mode]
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
        data-slot="mzizi-route-planner"
        data-portal="https://mzizi.dev/components/mzizi-route-planner"
        data-loading
        role="article"
        aria-label="Route plan"
        className={cn("animate-pulse space-y-3 rounded-[var(--radius-lg,14px)] bg-card p-4 shadow-soft", className)}
      >
        <div className="flex items-center gap-3">
          <div className="size-10 shrink-0 rounded-full bg-muted" />
          <div className="flex-1 space-y-2">
            <div className="h-3.5 w-1/2 rounded bg-muted" />
            <div className="h-2.5 w-2/3 rounded bg-muted" />
          </div>
        </div>
        {Array.from({ length: 3 }).map((_, i) => (
          <div key={i} className="ml-5 flex items-center gap-3 py-2 pl-4">
            <div className="size-2 rounded-full bg-muted" />
            <div className="flex-1">
              <div className="h-3 w-1/3 rounded bg-muted" />
            </div>
          </div>
        ))}
      </div>
    )
  if (loading)
    return (
      <div
        data-slot="mzizi-route-planner"
        data-loading
        role="article"
        aria-label="Route plan"
        className={cn("animate-pulse space-y-3 rounded-[var(--radius-lg,14px)] bg-card p-4 shadow-soft", className)}
      >
        <div className="flex items-center gap-3">
          <div className="size-8 rounded-full bg-muted" />
          <div className="h-3.5 w-1/2 rounded bg-muted" />
        </div>
        <div className="ml-4 space-y-3 pl-4">
          {Array.from({ length: 3 }).map((_, i) => (
            <div key={i} className="flex items-center gap-3">
              <div className="size-6 rounded-full bg-muted" />
              <div className="h-3 flex-1 rounded bg-muted" />
            </div>
          ))}
        </div>
        <div className="flex items-center gap-3">
          <div className="size-8 rounded-full bg-muted" />
          <div className="h-3.5 w-1/3 rounded bg-muted" />
        </div>
      </div>
    )
  return (
    <div
      data-slot="mzizi-route-planner"
      style={animStyle}
      role="article"
      aria-label="Route plan"
      onClick={onClick}
      className={cn(
        "overflow-hidden rounded-[var(--radius-lg,14px)] shadow-soft bg-card",
        onClick && "cursor-pointer",
        className
      )}
    >
      <div className="flex items-center gap-3 border-b border-border bg-primary/5 px-4 py-3">
        <ModeIcon className="size-5 shrink-0" aria-hidden="true" />
        <span className="sr-only">{mode}</span>
        <div className="min-w-0 flex-1">
          <p
            className="text-sm font-semibold text-foreground"
          >
            {origin} → {destination}
          </p>
          {(duration || distance) && (
            <p className="text-sm text-muted-foreground">
              {[duration, distance].filter(Boolean).join(" · ")}
            </p>
          )}
        </div>
        {fare && (
          <div className="text-right">
            <p className="text-sm font-bold text-primary">
              {new Intl.NumberFormat(undefined, {
                style: "currency",
                currency: requireCurrency(currency, "mzizi-route-planner", "currency", country),
              }).format(Number(fare) || 0)}
            </p>
            <p className="text-sm text-muted-foreground">est. fare</p>
          </div>
        )}
      </div>
      {stops.length > 0 && (
        <div className="space-y-0 px-4 py-3">
          {stops.map((stop, i) => (
            <div key={i} className="flex items-start gap-3 py-1.5">
              <div className="flex flex-col items-center">
                <div
                  className={cn(
                    "mt-1 size-2.5 rounded-full",
                    stop.type === "origin" || stop.type === "destination"
                      ? "bg-primary"
                      : stop.type === "transfer"
                        ? "bg-status-info"
                        : "bg-muted-foreground/30"
                  )}
                />
                {i < stops.length - 1 && <div className="min-h-[17px] w-px flex-1 bg-border" />}
              </div>
              <div className="min-w-0 flex-1">
                <p
                  className={cn(
                    "text-xs",
                    stop.type === "origin" || stop.type === "destination"
                      ? "font-semibold text-foreground"
                      : "text-muted-foreground"
                  )}
                >
                  {stop.name}
                </p>
                {stop.time && <p className="text-sm text-muted-foreground">{stop.time}</p>}
              </div>
            </div>
          ))}
        </div>
      )}
      {(departureTime || arrivalTime) && (
        <div className="flex justify-between border-t border-border px-4 py-2 text-sm text-muted-foreground">
          <span>Depart: {departureTime || "—"}</span>
          <span>Arrive: {arrivalTime || "—"}</span>
        </div>
      )}
      {(onBook || onSave) && (
        <div className="flex gap-2 border-t border-border p-3">
          {onBook && (
            <button
              onClick={(e) => {
                e.stopPropagation()
                onBook()
              }}
              className="h-12 flex-1 rounded-full bg-primary text-sm font-medium text-primary-foreground transition-opacity hover:opacity-80 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
            >
              Book Ride
            </button>
          )}
          {onSave && (
            <button
              onClick={(e) => {
                e.stopPropagation()
                onSave()
              }}
              className="h-12 rounded-full border border-border bg-secondary px-5 text-sm font-medium text-foreground transition-opacity hover:opacity-80 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
            >
              Save
            </button>
          )}
        </div>
      )}
    </div>
  )
}
