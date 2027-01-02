"use client"

// ── INFRASTRUCTURE HARNESS (auto-wired) ──
// Every brand component participates in observability, motion, a11y,
// and health monitoring via the harness. Zero manual config.
import { useMziziHarness } from "@/lib/harness"

import * as React from "react"
import { User } from "@/lib/icons"
import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

interface MziziProgrammeItemProps {
  /** Renders the skeleton branch this component already implements. */
  loading?: boolean
  /** Draws the failed or the not found version: the request for the session went wrong. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  time: string
  title: string
  speaker?: string
  speakerRole?: string
  description?: string
  duration?: string
  mineral?: "malachite" | "cobalt" | "gold" | "tanzanite" | "terracotta"
  isActive?: boolean
  isLast?: boolean
  className?: string
}

const mineralColors: Record<string, string> = {
  malachite: "var(--color-malachite)",
  cobalt: "var(--color-cobalt)",
  gold: "var(--color-gold)",
  tanzanite: "var(--color-tanzanite)",
  terracotta: "var(--color-terracotta)",
}

function MziziProgrammeItem({ state: asked, onRetry, ...card }: MziziProgrammeItemProps) {
  // While it is asked for again it is loading, whatever the last answer was.
  const state = card.loading ? undefined : asked
  return (
    <SectionErrorBoundary
      section={card.title || "This session"}
      level={3}
      size="inline"
      state={state}
      onRetry={onRetry}
      resetKey={card}
      // The app's own class places it in its list, so the failed version keeps it.
      frame={
        <div
          data-slot="mzizi-programme-item"
          role="listitem"
          className={cn("flex flex-wrap items-center gap-x-3 pb-6", card.className)}
        >
          {state !== "missing" && (
            <span className="min-w-0 flex-auto text-sm font-medium text-foreground">{`${card.title ?? ""}`}</span>
          )}
        </div>
      }
    >
      <Session {...card} />
    </SectionErrorBoundary>
  )
}

/** Drawn inside the boundary. */
function Session({
  loading = false,
  time,
  title,
  speaker,
  speakerRole,
  description,
  duration,
  mineral = "malachite",
  isActive = false,
  isLast = false,
  className,
}: Omit<MziziProgrammeItemProps, "state" | "onRetry">) {
  const { motion } = useMziziHarness("programme-item")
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
        data-slot="mzizi-programme-item"
        data-portal="https://mzizi.dev/components/mzizi-programme-item"
        data-loading
        role="listitem"
        className={cn("flex animate-pulse gap-3 py-2", className)}
      >
        <div className="mt-1.5 size-2.5 rounded-full bg-muted" />
        <div className="flex-1 space-y-2">
          <div className="h-3 w-1/4 rounded bg-muted" />
          <div className="h-3.5 w-2/3 rounded bg-muted" />
        </div>
      </div>
    )

  const color = mineralColors[mineral]
  return (
    <div
      data-slot="mzizi-programme-item"
      style={animStyle}
      role="listitem"
      className={cn("flex gap-3", className)}
    >
      {/* Timeline column */}
      <div className="flex flex-col items-center">
        <div
          className={cn("size-3 shrink-0 rounded-full ring-2 ring-card", isActive && "scale-125")}
          style={{ backgroundColor: color }}
        />
        {!isLast && <div className="w-px flex-1 bg-border" />}
      </div>
      {/* Content */}
      <div className={cn("min-w-0 flex-1 pb-6", isLast && "pb-0")}>
        <div className="flex items-baseline justify-between gap-2">
          <span className="text-xs font-medium text-muted-foreground">{time}</span>
          {duration && <span className="text-sm text-muted-foreground/60">{duration}</span>}
        </div>
        <h4
          className={cn(
            "mt-1 text-sm font-medium",
            isActive ? "text-foreground" : "text-foreground/80"
          )}
        >
          {title}
        </h4>
        {speaker && (
          <div className="mt-1 flex items-center gap-2 text-xs text-muted-foreground">
            <User className="size-3" />
            <span>{speaker}</span>
            {speakerRole && <span className="opacity-60">· {speakerRole}</span>}
          </div>
        )}
        {description && (
          <p className="mt-1.5 text-xs leading-relaxed text-muted-foreground/70">{description}</p>
        )}
      </div>
    </div>
  )
}

export { MziziProgrammeItem }
export type { MziziProgrammeItemProps }
