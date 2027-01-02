"use client"

import * as React from "react"
import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   HORIZONTAL SCROLL — Layer 2 Primitive
   Snap-scrolling horizontal container for cards.
   ✅ TOKENS  ✅ ARIA  ✅ LOADING  ✅ TOUCH
   ═══════════════════════════════════════════════════════════════ */

interface HorizontalScrollProps {
  children: React.ReactNode
  /** Snap alignment per item */
  snap?: "start" | "center" | "none"
  /** Gap between items */
  gap?: "sm" | "md" | "lg"
  /** Padding at edges */
  padded?: boolean
  /** Loading state — shows shimmer placeholders */
  loading?: boolean
  /** Draws the failed or the not found version: the request for the items went wrong. */
  state?: "failed" | "missing"
  /** Asks for the items again. Without it the failed version has no button. */
  onRetry?: () => void
  /** Number of skeleton items when loading */
  skeletonCount?: number
  /** Skeleton item width class */
  skeletonWidth?: string
  /** Accessible label */
  ariaLabel?: string
  className?: string
}

const DEFAULT_LABEL = "Scrollable list"

const gapMap = { sm: "gap-2", md: "gap-3", lg: "gap-4" }

export function HorizontalScroll({
  children,
  snap = "start",
  gap = "md",
  padded = true,
  loading = false,
  state,
  onRetry,
  skeletonCount = 5,
  skeletonWidth = "w-28",
  ariaLabel = DEFAULT_LABEL,
  className,
}: HorizontalScrollProps) {
  if (loading) {
    return (
      <div
        data-slot="horizontal-scroll"
        data-portal="https://mzizi.dev/components/horizontal-scroll"
        data-loading
        role="list"
        aria-label={ariaLabel}
        className={cn("flex overflow-hidden", gapMap[gap], padded && "px-4", className)}
      >
        {Array.from({ length: skeletonCount }).map((_, i) => (
          <div
            key={i}
            role="listitem"
            className={cn(
              "h-20 shrink-0 animate-pulse rounded-[var(--radius-md,12px)] bg-muted",
              skeletonWidth
            )}
          />
        ))}
      </div>
    )
  }

  if (state)
    return (
      <div data-slot="horizontal-scroll" className={cn(padded && "px-4", className)}>
        <SectionErrorBoundary
          section={ariaLabel === DEFAULT_LABEL ? "This list" : ariaLabel}
          level={3}
          state={state}
          onRetry={onRetry}
        />
      </div>
    )

  return (
    <div
      data-slot="horizontal-scroll"
      role="list"
      aria-label={ariaLabel}
      className={cn(
        "flex scrollbar-none overflow-x-auto",
        snap !== "none" && "snap-x snap-mandatory",
        gapMap[gap],
        padded && "px-4",
        className
      )}
    >
      {React.Children.map(children, (child) => (
        <div
          role="listitem"
          className={cn(
            "shrink-0",
            snap === "start" && "snap-start",
            snap === "center" && "snap-center"
          )}
        >
          <SectionErrorBoundary section="This one" level={3}>
            {child}
          </SectionErrorBoundary>
        </div>
      ))}
    </div>
  )
}
