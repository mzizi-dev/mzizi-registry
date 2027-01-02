"use client"

import * as React from "react"
import { cn } from "@/lib/utils"
import { Award, Eye, Mic, RotateCcw, Send, X } from "@/lib/icons"
import { EmptyState } from "@/components/ui/app-empty-state"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { useMziziHarness } from "@/lib/harness"

/* ═══════════════════════════════════════════════════════════════
   NYUCHI APPLICATION TRACKER — Brand Component (Pre-Wired)
   Mineral: Gold (employment, economics).
   Application status timeline with stage progression.
   ✅ HARNESS  ✅ TOKENS  ✅ STRICT MINERAL RULES  ✅ TOUCH 45px+
   ═══════════════════════════════════════════════════════════════ */

interface ApplicationStage {
  stage: "applied" | "reviewed" | "interview" | "offer" | "rejected" | "withdrawn"
  date?: string
  note?: string
  active?: boolean
}
interface MziziApplicationTrackerProps {
  /** Renders the skeleton branch this component already implements. */
  loading?: boolean
  /** Draws the failed or the not found version: the request for `stages` went wrong. */
  state?: "failed" | "missing"
  /** Asks for the stages again. Without it the failed version has no button. */
  onRetry?: () => void
  jobTitle: string
  company: string
  stages: ApplicationStage[]
  /** What it says when `stages` is empty. */
  emptyTitle?: string
  emptyMessage?: string
  onClick?: () => void
  className?: string
}

const stageIcons = {
  applied: Send,
  reviewed: Eye,
  interview: Mic,
  offer: Award,
  rejected: X,
  withdrawn: RotateCcw,
} as const

/** Drawn inside the boundary, so the job's name stays when a step can't be drawn. */
function Stages({ stages }: { stages: ApplicationStage[] }) {
  return stages.map((s, i) => (
    <div key={i} className="flex items-start gap-3 py-1.5">
      <div className="flex flex-col items-center">
        <div
          className={cn(
            "flex size-6 items-center justify-center rounded-full text-sm",
            s.stage === "rejected" || s.stage === "withdrawn"
              ? "bg-destructive/10 text-destructive-text"
              : s.active
                ? "bg-status-warning-container text-status-warning-on-container"
                : s.date
                  ? "bg-status-success-container text-status-success-on-container"
                  : "bg-muted text-muted-foreground/40"
          )}
        >
          {React.createElement(stageIcons[s.stage], { className: "size-4", "aria-hidden": true })}
        </div>
        {i < stages.length - 1 && <div className="min-h-[12px] w-px flex-1 bg-border" />}
      </div>
      <div className="min-w-0 flex-1 pb-1">
        <p
          className={cn(
            "text-xs capitalize",
            s.active
              ? "font-semibold text-foreground"
              : s.date
                ? "text-foreground"
                : "text-muted-foreground"
          )}
        >
          {s.stage.replace("-", " ")}
        </p>
        {s.date && <p className="text-sm text-muted-foreground">{s.date}</p>}
        {s.note && (
          <p className="mt-0.5 text-sm text-muted-foreground italic">{s.note}</p>
        )}
      </div>
    </div>
  ))
}

export function MziziApplicationTracker({
  loading = false,
  state,
  onRetry,
  jobTitle,
  company,
  stages,
  emptyTitle = "No news yet",
  emptyMessage = "Each step of the application shows up here.",
  onClick,
  className,
}: MziziApplicationTrackerProps) {
  const { motion } = useMziziHarness("application-tracker")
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
        data-slot="mzizi-application-tracker"
        data-portal="https://mzizi.dev/components/mzizi-application-tracker"
        data-loading
        role="list"
        aria-label="Application stages"
        className={cn("animate-pulse space-y-3 rounded-[var(--radius-lg,14px)] bg-card p-4 shadow-soft", className)}
      >
        <div className="h-4 w-1/2 rounded bg-muted" />
        {Array.from({ length: 4 }).map((_, i) => (
          <div key={i} className="flex items-center gap-3">
            <div className="size-6 rounded-full bg-muted" />
            <div className="h-3 flex-1 rounded bg-muted" />
          </div>
        ))}
      </div>
    )
  return (
    <div
      data-slot="mzizi-application-tracker"
      style={animStyle}
      role={state || stages?.length === 0 ? "group" : "list"}
      tabIndex={0}
      aria-label="Application stages"
      onClick={onClick}
      className={cn(
        "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
        "space-y-3 rounded-[var(--radius-lg,14px)] shadow-soft bg-card p-4",
        onClick && "cursor-pointer",
        className
      )}
    >
      <div>
        <h3
          className="text-sm font-semibold text-foreground"
        >
          {jobTitle}
        </h3>
        <p className="text-sm text-muted-foreground">{company}</p>
      </div>
      <SectionErrorBoundary
        section="The steps"
        look="plain"
        level={4}
        state={state}
        onRetry={onRetry}
      >
        {stages?.length === 0 ? (
          <EmptyState look="plain" level={4} title={emptyTitle} message={emptyMessage} />
        ) : (
          <div className="space-y-0">
            <Stages stages={stages} />
          </div>
        )}
      </SectionErrorBoundary>
    </div>
  )
}
