"use client"

import * as React from "react"
import { cn } from "@/lib/utils"
import { Flame, Languages, Lock } from "@/lib/icons"
import { useMziziHarness } from "@/lib/harness"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   NYUCHI LESSON CARD — Brand Component (Pre-Wired)
   Mineral: Cobalt (education, language, learning).
   Language lesson display with progress and streak tracking.
   ✅ HARNESS  ✅ TOKENS  ✅ STRICT MINERAL RULES  ✅ TOUCH 45px+
   ═══════════════════════════════════════════════════════════════ */

interface MziziLessonCardProps {
  /** Renders the skeleton branch this component already implements. */
  loading?: boolean
  /** Draws the failed or the not found version: the lesson didn't come, or isn't there. */
  state?: "failed" | "missing"
  /** Asks for the lesson again. Without it the failed version has no button. */
  onRetry?: () => void
  title: string
  language: string
  targetLanguage?: string
  progress?: number
  totalLessons?: number
  completedLessons?: number
  streak?: number
  difficulty?: "beginner" | "intermediate" | "advanced"
  estimatedMinutes?: number
  locked?: boolean
  onStart?: () => void
  onClick?: () => void
  className?: string
}

const diffColors = {
  beginner: "var(--color-malachite)",
  intermediate: "var(--color-cobalt)",
  advanced: "var(--color-tanzanite)",
}

/** Drawn inside the boundary, so a lesson with something missing takes only the card's own room. */
function Lesson({
  title,
  language,
  targetLanguage,
  progress = 0,
  totalLessons,
  completedLessons,
  streak,
  difficulty,
  estimatedMinutes,
  locked,
  onStart,
}: Omit<MziziLessonCardProps, "loading" | "state" | "onRetry" | "onClick" | "className">) {
  return (
    <>
      <div className="flex items-start gap-3">
        <div className="flex size-10 shrink-0 items-center justify-center rounded-[var(--radius-sm,7px)] bg-primary/10 text-lg">
          {locked ? (
            <>
              <Lock className="size-5" aria-hidden="true" />
              <span className="sr-only">Locked</span>
            </>
          ) : (
            <Languages className="size-5" aria-hidden="true" />
          )}
        </div>
        <div className="min-w-0 flex-1">
          <h3
            className="text-sm font-semibold text-foreground"
          >
            {title}
          </h3>
          <p className="text-sm text-muted-foreground">
            {language}
            {targetLanguage ? ` → ${targetLanguage}` : ""}
          </p>
        </div>
        {streak != null && streak > 0 && (
          <div className="flex shrink-0 items-center gap-2 rounded-full bg-status-warning-container px-2 py-0.5 text-sm font-bold text-status-warning-on-container">
            <Flame className="size-4" aria-hidden="true" />
            <span className="sr-only">Streak</span>
            {streak}
          </div>
        )}
      </div>
      {progress > 0 && (
        <div className="space-y-2">
          <div className="flex justify-between text-sm text-muted-foreground">
            <span>{completedLessons ?? Math.round(progress)}% complete</span>
            {totalLessons && (
              <span>
                {completedLessons ?? 0}/{totalLessons} lessons
              </span>
            )}
          </div>
          <div className="h-1.5 overflow-hidden rounded-full bg-muted">
            <div
              className="h-full rounded-full bg-primary transition-all"
              style={{ width: `${Math.min(progress, 100)}%` }}
            />
          </div>
        </div>
      )}
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-2 text-sm text-muted-foreground">
          {difficulty && (
            <span
              className="rounded-full px-1.5 py-0.5 capitalize"
              style={{
                backgroundColor: `color-mix(in srgb, ${diffColors[difficulty]} 15%, transparent)`,
                color: diffColors[difficulty],
              }}
            >
              {difficulty}
            </span>
          )}
          {estimatedMinutes && <span>~{estimatedMinutes} min</span>}
        </div>
        {onStart && !locked && (
          <button
            onClick={(e) => {
              e.stopPropagation()
              onStart()
            }}
            className="h-control-lg pointer-coarse:h-touch-min rounded-full bg-primary px-4 text-sm font-medium text-primary-foreground hover:opacity-80"
          >
            {progress > 0 ? "Continue" : "Start"}
          </button>
        )}
      </div>
    </>
  )
}

export function MziziLessonCard({
  loading = false,
  state,
  onRetry,
  title,
  language,
  targetLanguage,
  progress,
  totalLessons,
  completedLessons,
  streak,
  difficulty,
  estimatedMinutes,
  locked,
  onStart,
  onClick,
  className,
}: MziziLessonCardProps) {
  const { motion } = useMziziHarness("lesson-card")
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
        data-slot="mzizi-lesson-card"
        data-portal="https://mzizi.dev/components/mzizi-lesson-card"
        data-loading
        role="article"
        className={cn("animate-pulse space-y-3 rounded-[var(--radius-lg,14px)] bg-card p-4 shadow-soft", className)}
      >
        <div className="flex gap-3">
          <div className="size-10 shrink-0 rounded-[var(--radius-sm,7px)] bg-muted" />
          <div className="flex-1 space-y-2">
            <div className="h-3.5 w-2/3 rounded bg-muted" />
            <div className="h-2.5 w-1/3 rounded bg-muted" />
          </div>
        </div>
        <div className="h-1.5 rounded-full bg-muted" />
      </div>
    )
  return (
    <div
      data-slot="mzizi-lesson-card"
      style={animStyle}
      role="article"
      onClick={onClick}
      className={cn(
        "min-h-[48px] space-y-3 rounded-[var(--radius-lg,14px)] shadow-soft bg-card p-4 transition-colors hover:ring-1 hover:ring-border focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
        locked && "opacity-60",
        onClick && "cursor-pointer",
        className
      )}
    >
      <SectionErrorBoundary
        section={title || "This lesson"}
        look="plain"
        level={3}
        state={state}
        onRetry={onRetry}
      >
        <Lesson
          title={title}
          language={language}
          targetLanguage={targetLanguage}
          progress={progress}
          totalLessons={totalLessons}
          completedLessons={completedLessons}
          streak={streak}
          difficulty={difficulty}
          estimatedMinutes={estimatedMinutes}
          locked={locked}
          onStart={onStart}
        />
      </SectionErrorBoundary>
    </div>
  )
}
