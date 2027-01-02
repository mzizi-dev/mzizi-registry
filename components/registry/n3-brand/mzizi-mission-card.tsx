"use client"

// ── INFRASTRUCTURE HARNESS (auto-wired) ──
// Every brand component participates in observability, motion, a11y,
// and health monitoring via the harness. Zero manual config.
import { useMziziHarness } from "@/lib/harness"

import * as React from "react"
import { Award, Star, Check, ChevronRight, Target, Zap } from "@/lib/icons"
import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

type MissionStatus = "available" | "in_progress" | "completed" | "locked"
type MissionDifficulty = "easy" | "medium" | "hard" | "legendary"

const difficultyConfig: Record<MissionDifficulty, { color: string; label: string }> = {
  easy: { color: "var(--status-success)", label: "Easy" },
  medium: { color: "var(--status-warning)", label: "Medium" },
  hard: { color: "var(--destructive)", label: "Hard" },
  legendary: { color: "var(--color-tanzanite)", label: "Legendary" },
}

interface MziziMissionCardProps {
  loading?: boolean
  /** Draws the failed or the not found version: the request for the mission went wrong. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  title: string
  description: string
  pointsReward: number
  badgeName?: string
  difficulty?: MissionDifficulty
  status?: MissionStatus
  progress?: number /* 0-100 */
  totalSteps?: number
  completedSteps?: number
  onClick?: () => void
  className?: string
}

function MziziMissionCard({ state: asked, onRetry, ...card }: MziziMissionCardProps) {
  // While it is asked for again it is loading, whatever the last answer was.
  const state = card.loading ? undefined : asked
  const held = (
    <SectionErrorBoundary
      section={card.title || "This mission"}
      level={3}
      state={state}
      onRetry={onRetry}
      resetKey={card.status}
    >
      <Mission {...card} />
    </SectionErrorBoundary>
  )
  // The app's own class places it in its list, so the failed version keeps it.
  return state ? (
    <div data-slot="mzizi-mission-card" role="article" className={card.className}>
      {held}
    </div>
  ) : (
    held
  )
}

/** Drawn inside the boundary. */
function Mission({
  loading = false,
  title,
  description,
  pointsReward,
  badgeName,
  difficulty = "easy",
  status = "available",
  progress,
  totalSteps,
  completedSteps,
  onClick,
  className,
}: Omit<MziziMissionCardProps, "state" | "onRetry">) {
  const { motion } = useMziziHarness("mission-card")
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
        data-slot="mzizi-mission-card"
        data-portal="https://mzizi.dev/components/mzizi-mission-card"
        data-loading
        role="article"
        className="animate-pulse space-y-3 rounded-[var(--radius-lg,14px)] bg-card p-4 shadow-soft"
      >
        <div className="flex items-center gap-2">
          <div className="size-8 rounded bg-muted" />
          <div className="h-3.5 w-1/2 rounded bg-muted" />
        </div>
        <div className="h-2.5 w-full rounded bg-muted" />
        <div className="h-1.5 rounded-full bg-muted" />
      </div>
    )

  const dc = difficultyConfig[difficulty]
  const isCompleted = status === "completed"
  const isLocked = status === "locked"
  const progressPercent =
    progress ?? (totalSteps && completedSteps ? Math.round((completedSteps / totalSteps) * 100) : 0)

  return (
    <div
      data-slot="mzizi-mission-card"
      style={animStyle}
      role="article"
      tabIndex={0}
      data-status={status}
      onClick={onClick}
      className={cn(
        "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
        "rounded-[var(--radius-card,14px)] bg-card p-4 shadow-soft transition-shadow",
        onClick && "cursor-pointer hover:ring-1 hover:ring-border",
        isLocked && "opacity-40",
        isCompleted && "ring-1 ring-status-success/30",
        className
      )}
    >
      <div className="flex items-start gap-3">
        {/* Mission icon */}
        <div
          className={cn(
            "flex size-control-sm shrink-0 items-center justify-center rounded-sm",
            isCompleted ? "bg-status-success/15" : "bg-foreground/[0.04]"
          )}
        >
          {isCompleted ? (
            <Check className="size-6 text-status-success-text" strokeWidth={2.5} />
          ) : isLocked ? (
            <Target className="size-6 text-muted-foreground" />
          ) : (
            <Zap className="size-6" style={{ color: dc.color }} />
          )}
        </div>
        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-2">
            <h4
              className={cn(
                "text-sm font-semibold",
                isCompleted ? "text-muted-foreground line-through" : "text-foreground"
              )}
            >
              {title}
            </h4>
            <span
              className="rounded-full px-1.5 py-0.5 text-sm font-bold tracking-wider uppercase"
              style={{
                backgroundColor: `color-mix(in srgb, ${dc.color} 15%, transparent)`,
                color: dc.color,
              }}
            >
              {dc.label}
            </span>
          </div>
          <p className="mt-0.5 line-clamp-2 text-xs text-muted-foreground">{description}</p>
          {/* Rewards */}
          <div className="mt-2 flex items-center gap-3 text-xs">
            <span
              className="flex items-center gap-2 font-medium"
              style={{ color: "var(--color-gold)" }}
            >
              <Star className="size-3" />
              {pointsReward} pts
            </span>
            {badgeName && (
              <span className="flex items-center gap-2 text-muted-foreground">
                <Award className="size-3 text-tanzanite-text" />
                {badgeName}
              </span>
            )}
          </div>
        </div>
        {onClick && !isLocked && (
          <ChevronRight className="mt-1 size-4 shrink-0 text-muted-foreground" />
        )}
      </div>
      {/* Progress bar */}
      {status === "in_progress" && progressPercent > 0 && (
        <div className="mt-3">
          <div className="mb-1 flex items-center justify-between text-sm text-muted-foreground">
            <span>Progress</span>
            <span>
              {completedSteps != null && totalSteps
                ? `${completedSteps}/${totalSteps}`
                : `${progressPercent}%`}
            </span>
          </div>
          <div className="h-1.5 w-full overflow-hidden rounded-full bg-foreground/[0.06]">
            <div
              className="h-full rounded-full transition-all"
              style={{ width: `${progressPercent}%`, backgroundColor: dc.color }}
            />
          </div>
        </div>
      )}
    </div>
  )
}

export { MziziMissionCard }
export type { MziziMissionCardProps, MissionStatus, MissionDifficulty }
