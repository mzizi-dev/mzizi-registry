"use client"

import * as React from "react"
import { cn } from "@/lib/utils"
import { ArrowRight, Car, Navigation, Shuffle } from "@/lib/icons"
import { useMziziHarness } from "@/lib/harness"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   NYUCHI COMMUTE CARD — Brand Component (Pre-Wired)
   Mineral: Gold (transport, movement).
   Saved commute route with quick-action departure button.
   ✅ HARNESS  ✅ TOKENS  ✅ STRICT MINERAL RULES  ✅ TOUCH 45px+
   ═══════════════════════════════════════════════════════════════ */

interface MziziCommuteCardProps {
  /** Renders the skeleton branch this component already implements. */
  loading?: boolean
  /** Draws the failed or the not found version: the request for the trip went wrong. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  label: string
  origin: string
  destination: string
  mode?: "bus" | "kombi" | "taxi" | "walk" | "mixed"
  estimatedDuration?: string
  nextDeparture?: string
  frequency?: string
  onStart?: () => void
  onClick?: () => void
  className?: string
}

const modeIcons = { bus: Car, kombi: Car, taxi: Car, walk: Navigation, mixed: Shuffle } as const

export function MziziCommuteCard({ state: asked, onRetry, ...card }: MziziCommuteCardProps) {
  // While it is asked for again it is loading, whatever the last answer was.
  const state = card.loading ? undefined : asked
  return (
    <SectionErrorBoundary
      section={card.label || "This trip"}
      size="inline"
      state={state}
      onRetry={onRetry}
      resetKey={card}
      // The app's own class places it in its list, so the failed version keeps it.
      frame={
        <div
          data-slot="mzizi-commute-card"
          role="article"
          className={cn(
            "flex flex-wrap items-center gap-x-3 rounded-[var(--radius-lg,14px)] bg-card px-4 py-3 shadow-soft",
            card.className
          )}
        >
          {state !== "missing" && (
            <span className="min-w-0 flex-auto text-sm font-medium text-foreground">
              {`${card.label ?? ""}`}
            </span>
          )}
        </div>
      }
    >
      <Commute {...card} />
    </SectionErrorBoundary>
  )
}

/** Drawn inside the boundary. */
function Commute({
  loading = false,
  label,
  origin,
  destination,
  mode = "bus",
  estimatedDuration,
  nextDeparture,
  frequency,
  onStart,
  onClick,
  className,
}: Omit<MziziCommuteCardProps, "state" | "onRetry">) {
  const { motion } = useMziziHarness("commute-card")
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
        data-slot="mzizi-commute-card"
        data-portal="https://mzizi.dev/components/mzizi-commute-card"
        data-loading
        role="article"
        className={cn("animate-pulse space-y-3 rounded-[var(--radius-lg,14px)] bg-card p-4", className)}
      >
        <div className="flex items-center gap-3">
          <div className="size-10 rounded-full bg-muted" />
          <div className="flex-1 space-y-2">
            <div className="h-3.5 w-1/3 rounded bg-muted" />
            <div className="h-2.5 w-2/3 rounded bg-muted" />
          </div>
        </div>
      </div>
    )
  const ModeIcon = modeIcons[mode]
  return (
    <div
      data-slot="mzizi-commute-card"
      style={animStyle}
      role="article"
      onClick={onClick}
      className={cn(
        "min-h-[48px] rounded-[var(--radius-lg,14px)] shadow-soft bg-card p-4 transition-colors hover:ring-1 hover:ring-border focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
        onClick && "cursor-pointer",
        className
      )}
    >
      <div className="flex items-center gap-3">
        <div className="flex size-10 items-center justify-center rounded-full bg-primary/10 text-lg">
          <ModeIcon className="size-5" aria-hidden="true" />
          <span className="sr-only">{mode}</span>
        </div>
        <div className="min-w-0 flex-1">
          <p
            className="text-sm font-semibold text-foreground"
          >
            {label}
          </p>
          <p className="truncate text-sm text-muted-foreground">
            {origin} → {destination}
          </p>
        </div>
        {estimatedDuration && (
          <div className="text-right">
            <p className="text-sm font-bold text-foreground">{estimatedDuration}</p>
            <p className="text-sm text-muted-foreground">est.</p>
          </div>
        )}
      </div>
      <div className="mt-3 flex items-center justify-between">
        <div className="flex items-center gap-3 text-sm text-muted-foreground">
          {nextDeparture && <span>Next: {nextDeparture}</span>}
          {frequency && (
            <>
              <span>·</span>
              <span>{frequency}</span>
            </>
          )}
        </div>
        {onStart && (
          <button
            onClick={(e) => {
              e.stopPropagation()
              onStart()
            }}
            className="h-control-lg pointer-coarse:h-touch-min inline-flex items-center gap-2 rounded-full bg-primary px-4 text-sm font-medium text-primary-foreground transition-opacity hover:opacity-80"
          >
            Go
            <ArrowRight className="size-4" aria-hidden="true" />
          </button>
        )}
      </div>
    </div>
  )
}
