"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { PageErrorBoundary, SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { Plus } from "@/lib/icons"

interface SocialFeedPageProps {
  stories?: React.ReactNode
  createAction?: () => void
  filters?: React.ReactNode
  children?: React.ReactNode
  loading?: boolean
  /** Draws the failed or the not found version: the posts didn't come. */
  state?: "failed" | "missing"
  /** Asks for the posts again. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}

export function SocialFeedPage({
  stories,
  createAction,
  filters,
  children,
  loading = false,
  state,
  onRetry,
  className,
}: SocialFeedPageProps) {
  const { motion } = useMziziHarness("social-feed-page")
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
      <main
        data-slot="social-feed-page"
        data-portal="https://mzizi.dev/components/social-feed-page"
        data-loading
        role="main"
        className={cn("animate-pulse space-y-4 p-4", className)}
      >
        <div className="flex gap-3 overflow-hidden">
          {[1, 2, 3, 4, 5].map((i) => (
            <div key={i} className="size-16 shrink-0 rounded-full bg-muted" />
          ))}
        </div>
        {[1, 2, 3].map((i) => (
          <div key={i} className="h-64 rounded-[var(--radius-lg,14px)] bg-muted" />
        ))}
      </main>
    )
  return (
    <main
      data-slot="social-feed-page"
      role="main"
      aria-label="Feed"
      style={animStyle}
      className={cn("flex flex-col", className)}
    >
      {stories && (
        <section aria-label="Stories" className="border-b border-border px-4 py-3">
          <SectionErrorBoundary section="Stories" size="inline">
            {stories}
          </SectionErrorBoundary>
        </section>
      )}
      {filters && (
        <section aria-label="Feed filters" className="border-b border-border px-4 py-2">
          <SectionErrorBoundary section="Filters" size="inline">
            {filters}
          </SectionErrorBoundary>
        </section>
      )}
      <section aria-label="Posts" className="flex flex-col gap-4 p-4">
        <SectionErrorBoundary section="The feed" state={state} onRetry={onRetry}>
          <PageErrorBoundary section="The feed" onRetry={onRetry}>{children}</PageErrorBoundary>
        </SectionErrorBoundary>
      </section>
      {createAction && (
        <button
          onClick={createAction}
          aria-label="Create post"
          className="fixed right-4 bottom-20 max-md:bottom-[calc(6.125rem+env(safe-area-inset-bottom,0px))] z-40 flex size-14 items-center justify-center rounded-full bg-primary text-primary-foreground shadow-lg focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
        >
          <Plus size={24} />
        </button>
      )}
    </main>
  )
}
export type { SocialFeedPageProps }
