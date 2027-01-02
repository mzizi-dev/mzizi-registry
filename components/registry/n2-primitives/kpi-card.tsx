"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

interface KPICardProps extends React.HTMLAttributes<HTMLDivElement> {
  label: string
  value: string | number
  change?: number
  trend?: "up" | "down" | "flat"
  prefix?: string
  suffix?: string
  loading?: boolean
  /** Draws the failed or the not found version: the figure didn't come. */
  state?: "failed" | "missing"
  /** Asks for the figure again. Without it the failed version has no button. */
  onRetry?: () => void
}

/** Drawn inside the boundary, so the card keeps its label when the figure is missing. */
function Figure({
  value,
  change,
  trend,
  prefix,
  suffix,
}: Pick<KPICardProps, "value" | "change" | "trend" | "prefix" | "suffix">) {
  const derivedTrend =
    trend || (change != null ? (change > 0 ? "up" : change < 0 ? "down" : "flat") : undefined)
  return (
    <>
      <p className="mt-1 text-2xl font-bold tabular-nums">
        {prefix}
        {typeof value === "number" ? value.toLocaleString() : value}
        {suffix}
      </p>
      {change != null && (
        <p
          className={cn(
            "mt-0.5 text-xs font-medium",
            derivedTrend === "up"
              ? "text-status-success-text"
              : derivedTrend === "down"
                ? "text-destructive-text"
                : "text-muted-foreground"
          )}
        >
          {change >= 0 ? "+" : ""}
          {change}%
        </p>
      )}
    </>
  )
}

export function KPICard({
  label,
  value,
  change,
  trend,
  prefix,
  suffix,
  loading = false,
  state,
  onRetry,
  className,
  ...props
}: KPICardProps) {
  if (loading)
    return (
      <div
        data-slot="kpi-card"
        data-portal="https://mzizi.dev/components/kpi-card"
        data-loading
        className={cn("h-24 animate-pulse rounded-[var(--radius-lg,14px)] bg-muted", className)}
      />
    )
  return (
    <div
      data-slot="kpi-card"
      className={cn("rounded-[var(--radius-lg,14px)] shadow-soft bg-card p-4", className)}
      {...props}
    >
      <p className="text-xs text-muted-foreground">{label}</p>
      <SectionErrorBoundary
        section={label}
        size="inline"
        frame={<div className="flex justify-end" />}
        state={state}
        onRetry={onRetry}
        resetKey={value}
      >
        <Figure value={value} change={change} trend={trend} prefix={prefix} suffix={suffix} />
      </SectionErrorBoundary>
    </div>
  )
}
export type { KPICardProps }
