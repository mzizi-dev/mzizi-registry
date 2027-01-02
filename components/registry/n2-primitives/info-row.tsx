"use client"

import * as React from "react"
import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   INFO ROW — Layer 2 Primitive
   Label + value row for detail pages.
   ✅ TOKENS  ✅ ARIA  ✅ LOADING
   ═══════════════════════════════════════════════════════════════ */

interface InfoRowProps {
  icon?: React.ReactNode
  label: string
  value: string | React.ReactNode
  loading?: boolean
  /** Draws the failed or the not found version: the value didn't come. */
  state?: "failed" | "missing"
  /** Asks for the value again. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}

export function InfoRow({
  icon,
  label,
  value,
  loading = false,
  state,
  onRetry,
  className,
}: InfoRowProps) {
  if (loading) {
    return (
      <div
        data-slot="info-row"
        data-portal="https://mzizi.dev/components/info-row"
        data-loading
        className={cn("flex animate-pulse items-center justify-between py-2.5", className)}
      >
        <div className="flex items-center gap-2">
          <div className="size-4 rounded bg-muted" />
          <div className="h-3 w-20 rounded bg-muted" />
        </div>
        <div className="h-3 w-16 rounded bg-muted" />
      </div>
    )
  }

  return (
    <div
      data-slot="info-row"
      className={cn(
        "flex items-center justify-between border-b border-border py-2.5 last:border-0",
        className
      )}
    >
      <span className="flex items-center gap-2 text-sm text-muted-foreground">
        {icon && <span aria-hidden="true">{icon}</span>}
        {label}
      </span>
      {/* The label stays, so the row still says what is missing. */}
      <div className="text-sm font-medium text-foreground">
        <SectionErrorBoundary section={label} size="inline" state={state} onRetry={onRetry}>
          {value}
        </SectionErrorBoundary>
      </div>
    </div>
  )
}
