"use client"

import * as React from "react"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { useMziziHarness } from "@/lib/harness"

/* ═══════════════════════════════════════════════════════════════
   NYUCHI SECTION — Layer 5 Resilience (Workhorse Wrapper)
   
   A named section with a skeleton while it waits. What fails in it is held by
   `section-error-boundary`, which every Mzizi page uses.
   ✅ HARNESS  ✅ TOKENS  ✅ ARIA  ✅ LOADING  ✅ MOTION
   ═══════════════════════════════════════════════════════════════ */

interface MziziSectionProps {
  name: string
  children: React.ReactNode
  /** Custom skeleton shown during loading */
  skeleton?: React.ReactNode
  /** Whether the section's data is still loading */
  loading?: boolean
  /** Draws the failed or the not found version: the request for the section's data went wrong. */
  state?: "failed" | "missing"
  /** Asks for the data again. Without it the failed version has no button. */
  onRetry?: () => void
  /** Custom error fallback */
  errorFallback?: React.ReactNode
  className?: string
}

const DEFAULT_SKELETON = (
  <div className="animate-pulse space-y-3" role="status" aria-label="Loading section">
    <div className="h-4 w-2/3 rounded bg-muted" />
    <div className="h-32 rounded-[var(--radius-lg,14px)] bg-muted" />
    <div className="h-4 w-1/2 rounded bg-muted" />
    <span className="sr-only">Loading section</span>
  </div>
)

export function MziziSection({
  name,
  children,
  skeleton = DEFAULT_SKELETON,
  loading = false,
  state,
  onRetry,
  errorFallback,
  className,
}: MziziSectionProps) {
  const { log, motion } = useMziziHarness(name)
  const animStyle = React.useMemo(
    () =>
      motion.prefersReduced
        ? {}
        : {
            animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both`,
          },
    [motion]
  )

  const handleError = React.useCallback(
    (error: Error) => {
      log.error("section_error", error)
    },
    [log]
  )

  if (loading) {
    return (
      <section
        data-slot="mzizi-section"
        data-section={name}
        data-loading
        aria-label={name}
        className={className}
      >
        {skeleton}
      </section>
    )
  }

  const content = (
    <section
      data-slot="mzizi-section"
      data-section={name}
      aria-label={name}
      style={animStyle}
      className={className}
    >
      <SectionErrorBoundary
        section={name}
        state={state}
        onRetry={onRetry}
        fallback={errorFallback}
        onError={handleError}
      >
        {children}
      </SectionErrorBoundary>
    </section>
  )

  return content
}

export type { MziziSectionProps }
