"use client"

import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { EmptyState } from "@/components/ui/app-empty-state"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   NYUCHI ESCALATION CARD — Agentic Component (UCP ECP)

   The "requires escalation" mini-card: when a flow needs a human
   choice, the agent pauses and renders this; on choose it resumes.

   ✅ HARNESS  ✅ TOKENS  ✅ A11Y  ✅ TOUCH 45px+
   ═══════════════════════════════════════════════════════════════ */

export interface EscalationOption {
  id: string
  label: string
  description?: string
}

export interface MziziEscalationCardProps {
  title: string
  prompt?: string
  options: EscalationOption[]
  onChoose: (id: string) => Promise<void> | void
  className?: string
  /** The list is still on its way: it doesn't say yet that there is nothing in it. */
  loading?: boolean
  /** Draws the failed or the not found version: the list didn't come. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  /** What it says when there is nothing in it. */
  emptyTitle?: string
  emptyMessage?: string
}

export function MziziEscalationCard({
  title,
  prompt,
  options,
  onChoose,
  className,
  loading = false,
  state,
  onRetry,
  emptyTitle = "No choices right now",
  emptyMessage,
}: MziziEscalationCardProps) {
  const { log, motion } = useMziziHarness("escalation-card")
  const [pendingId, setPendingId] = React.useState<string | null>(null)

  async function choose(id: string) {
    if (pendingId) return
    setPendingId(id)
    log.info("escalation_choose", { id })
    try {
      await onChoose(id)
    } finally {
      setPendingId(null)
    }
  }

  const animStyle = motion.prefersReduced
    ? undefined
    : { animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both` }

  const failed = loading ? undefined : state

  return (
    <div
      data-slot="mzizi-escalation-card"
      data-portal="https://mzizi.dev/components/mzizi-escalation-card"
      role="group"
      aria-label={title}
      style={animStyle}
      className={cn(
        "w-full max-w-sm rounded-[var(--radius-xl,17px)]",
        "bg-card p-6 text-card-foreground shadow-soft",
        className
      )}
    >
      <header className="mb-4 space-y-2">
        <h2 className="text-base font-semibold tracking-tight">{title}</h2>
        {prompt && <p className="text-sm text-muted-foreground">{prompt}</p>}
      </header>

      {failed && (
        <SectionErrorBoundary
          section="The choices"
          look="plain"
          level={3}
          state={failed}
          onRetry={onRetry}
        />
      )}
      {!loading && !failed && options.length === 0 && (
        <EmptyState look="plain" level={3} title={emptyTitle} message={emptyMessage} />
      )}
      <div className="grid gap-2">
        {!failed &&
          options.map((o) => (
            <button
              key={o.id}
              type="button"
              onClick={() => choose(o.id)}
              disabled={pendingId !== null}
              className={cn(
                "flex min-h-[48px] flex-col items-start justify-center rounded-[var(--radius,10px)] border border-border",
                "bg-background px-4 py-2 text-left text-sm transition-colors hover:bg-foreground/6 disabled:opacity-60",
                "focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
              )}
            >
              <span className="font-medium">{pendingId === o.id ? "…" : o.label}</span>
              {o.description && (
                <span className="text-xs text-muted-foreground">{o.description}</span>
              )}
            </button>
          ))}
      </div>
    </div>
  )
}
