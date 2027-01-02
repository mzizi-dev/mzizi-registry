"use client"

// ── INFRASTRUCTURE HARNESS (auto-wired) ──
// Every brand component participates in observability, motion, a11y,
// and health monitoring via the harness. Zero manual config.
import { useMziziHarness } from "@/lib/harness"

import * as React from "react"
import { TrendingUp, TrendingDown, Minus, Star } from "@/lib/icons"
import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

const podiumColors = [
  "var(--color-gold)",
  "var(--color-tanzanite)",
  "var(--color-cobalt)",
] /* Gold, Tanzanite, Cobalt */

interface MziziLeaderboardRowProps {
  loading?: boolean
  /** Draws the failed or the not found version: the request for it went wrong. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  position: number
  name: string
  avatar?: string
  score: number | string
  trend?: "up" | "down" | "same"
  trendPositions?: number
  isCurrentUser?: boolean
  verifiedBadge?: React.ReactNode
  onClick?: () => void
  className?: string
}

function MziziLeaderboardRow({ state: asked, onRetry, ...card }: MziziLeaderboardRowProps) {
  // While it is asked for again it is loading, whatever the last answer was.
  const state = card.loading ? undefined : asked
  return (
    <SectionErrorBoundary
      section={card.name || "This row"}
      level={3}
      size="inline"
      state={state}
      onRetry={onRetry}
      resetKey={card}
      // The app's own class places it in its list, so the failed version keeps it.
      frame={
        <div
          data-slot="mzizi-leaderboard-row"
          role="listitem"
          className={cn("flex items-center gap-3 px-4 py-3", card.className)}
        >
          {state !== "missing" && (
            <span className="min-w-0 flex-auto truncate text-sm font-medium text-foreground">
              {`${card.name ?? ""}`}
            </span>
          )}
        </div>
      }
    >
      <Row {...card} />
    </SectionErrorBoundary>
  )
}

/** Drawn inside the boundary. */
function Row({
  loading = false,
  position,
  name,
  avatar,
  score,
  trend,
  trendPositions,
  isCurrentUser,
  verifiedBadge,
  onClick,
  className,
}: Omit<MziziLeaderboardRowProps, "state" | "onRetry">) {
  const { motion } = useMziziHarness("leaderboard-row")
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
        data-slot="mzizi-leaderboard-row"
        data-portal="https://mzizi.dev/components/mzizi-leaderboard-row"
        data-loading
        role="listitem"
        className={cn("flex animate-pulse items-center gap-3 py-2", className)}
      >
        <div className="h-4 w-6 rounded bg-muted" />
        <div className="size-8 rounded-full bg-muted" />
        <div className="h-3.5 flex-1 rounded bg-muted" />
        <div className="h-4 w-12 rounded bg-muted" />
      </div>
    )

  const isPodium = position <= 3
  const podiumColor = isPodium ? podiumColors[position - 1] : undefined
  const initials = name
    .split(" ")
    .map((n) => n[0])
    .join("")
    .slice(0, 2)

  return (
    <div
      data-slot="mzizi-leaderboard-row"
      style={animStyle}
      role="listitem"
      onClick={onClick}
      className={cn(
        "flex items-center gap-3 px-4 py-3 transition-colors",
        isCurrentUser && "bg-primary/5",
        onClick &&
          "cursor-pointer hover:bg-foreground/6 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
        className
      )}
    >
      {/* Position */}
      <div
        className={cn(
          "flex size-8 shrink-0 items-center justify-center rounded-full text-xs font-bold",
          isPodium ? "text-background" : "text-muted-foreground ring-1 ring-border"
        )}
        style={isPodium ? { backgroundColor: podiumColor } : undefined}
      >
        {position}
      </div>
      {/* Avatar */}
      <div className="flex size-10 shrink-0 items-center justify-center overflow-hidden rounded-full bg-muted">
        {avatar ? (
          <img src={avatar} alt="" className="size-full object-cover" />
        ) : (
          <span className="text-xs font-semibold text-muted-foreground">{initials}</span>
        )}
      </div>
      {/* Name */}
      <div className="min-w-0 flex-1">
        <div className="flex items-center gap-2">
          <span
            className={cn(
              "truncate text-sm",
              isCurrentUser ? "font-bold text-foreground" : "font-medium text-foreground"
            )}
          >
            {name}
          </span>
          {verifiedBadge}
        </div>
      </div>
      {/* Score */}
      <div className="flex shrink-0 items-center gap-2">
        {trend && (
          <span
            className={cn(
              "flex items-center gap-2 text-sm",
              trend === "up"
                ? "text-status-success-text"
                : trend === "down"
                  ? "text-destructive-text"
                  : "text-muted-foreground"
            )}
          >
            {trend === "up" ? (
              <TrendingUp className="size-3" />
            ) : trend === "down" ? (
              <TrendingDown className="size-3" />
            ) : (
              <Minus className="size-3" />
            )}
            {trendPositions && trendPositions}
          </span>
        )}
        <span className="flex items-center gap-2 text-sm font-semibold text-foreground">
          <Star className="size-3 text-gold-text" />
          {typeof score === "number" ? score.toLocaleString() : score}
        </span>
      </div>
    </div>
  )
}

export { MziziLeaderboardRow }
export type { MziziLeaderboardRowProps }
