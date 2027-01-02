"use client"

// ── INFRASTRUCTURE HARNESS (auto-wired) ──
// Every brand component participates in observability, motion, a11y,
// and health monitoring via the harness. Zero manual config.
import { useMziziHarness } from "@/lib/harness"

import * as React from "react"
import { Award, Lock } from "@/lib/icons"
import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { EmptyState } from "@/components/ui/app-empty-state"

interface BadgeItem {
  id: string
  name: string
  description: string
  icon?: string
  color?: string
  earnedAt?: string | Date
  rarity?: "common" | "uncommon" | "rare" | "legendary"
  locked?: boolean
}

const rarityColors = {
  common: "var(--status-neutral)",
  uncommon: "var(--color-cobalt)",
  rare: "var(--color-tanzanite)",
  legendary: "var(--color-gold)",
}

interface MziziBadgeDisplayProps {
  loading?: boolean
  /** Draws the failed or the not found version: the request for the badges went wrong. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  badges: BadgeItem[]
  /** What it says when there is nothing in it. */
  emptyTitle?: string
  emptyMessage?: string
  layout?: "grid" | "strip"
  maxVisible?: number
  className?: string
}

function MziziBadgeDisplay({ state: asked, onRetry, ...card }: MziziBadgeDisplayProps) {
  // While it is asked for again it is loading, whatever the last answer was.
  const state = card.loading ? undefined : asked
  const held = (
    <SectionErrorBoundary
      section="Badges"
      level={3}
      state={state}
      onRetry={onRetry}
      resetKey={card.badges}
    >
      <Badges {...card} />
    </SectionErrorBoundary>
  )
  // The app's own class places it in its list, so the failed version keeps it.
  return state ? (
    <div data-slot="mzizi-badge-display" className={card.className}>
      {held}
    </div>
  ) : (
    held
  )
}

/** Drawn inside the boundary. */
function Badges({
  loading = false,
  badges,
  emptyTitle = "No badges yet",
  emptyMessage,
  layout = "grid",
  maxVisible,
  className,
}: Omit<MziziBadgeDisplayProps, "state" | "onRetry">) {
  const { motion } = useMziziHarness("badge-display")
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
        data-slot="mzizi-badge-display"
        data-portal="https://mzizi.dev/components/mzizi-badge-display"
        data-loading
        role="list"
        aria-label="Badges"
        className="flex animate-pulse gap-2"
      >
        {Array.from({ length: 3 }).map((_, i) => (
          <div key={i} className="size-12 rounded-[var(--radius-md,12px)] bg-muted" />
        ))}
      </div>
    )

  if (badges.length === 0)
    return (
      <div data-slot="mzizi-badge-display" className={className}>
        <EmptyState look="plain" level={3} title={emptyTitle} message={emptyMessage} />
      </div>
    )

  const visible = maxVisible ? badges.slice(0, maxVisible) : badges
  const remaining = maxVisible ? Math.max(badges.length - maxVisible, 0) : 0

  if (layout === "strip") {
    return (
      <div
        data-slot="mzizi-badge-display"
        role="list"
        aria-label="Badges"
        className={cn("flex items-center gap-2", className)}
      >
        {visible.map((b) => {
          const color = b.color || rarityColors[b.rarity || "common"]
          return (
            <div
              key={b.id}
              title={`${b.name}${b.locked ? " (Locked)" : ""}`}
              className={cn(
                "flex size-9 items-center justify-center rounded-full",
                b.locked && "opacity-30"
              )}
              style={{ backgroundColor: `color-mix(in srgb, ${color} 15%, transparent)` }}
            >
              {b.locked ? (
                <Lock className="size-4 text-muted-foreground" />
              ) : (
                <Award className="size-4" style={{ color }} />
              )}
            </div>
          )
        })}
        {remaining > 0 && (
          <span className="text-xs font-medium text-muted-foreground">+{remaining}</span>
        )}
      </div>
    )
  }

  return (
    <div
      data-slot="mzizi-badge-display"
      style={animStyle}
      role="list"
      aria-label="Badges"
      className={cn("grid grid-cols-4 gap-3", className)}
    >
      {visible.map((b) => {
        const color = b.color || rarityColors[b.rarity || "common"]
        return (
          <div
            key={b.id}
            className={cn(
              "flex flex-col items-center gap-2 rounded-[var(--radius-card,14px)] bg-card p-3.5 text-center shadow-soft",
              b.locked && "opacity-30"
            )}
          >
            <div
              className="flex size-10 items-center justify-center rounded-full"
              style={{ backgroundColor: `color-mix(in srgb, ${color} 15%, transparent)` }}
            >
              {b.locked ? (
                <Lock className="size-5 text-muted-foreground" />
              ) : (
                <Award className="size-5" style={{ color }} />
              )}
            </div>
            <span className="line-clamp-1 text-sm font-medium text-foreground">{b.name}</span>
            {b.rarity && !b.locked && (
              <span className="text-sm font-semibold tracking-wider uppercase" style={{ color }}>
                {b.rarity}
              </span>
            )}
          </div>
        )
      })}
    </div>
  )
}

export { MziziBadgeDisplay }
export type { MziziBadgeDisplayProps, BadgeItem }
