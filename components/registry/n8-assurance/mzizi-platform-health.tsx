"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { EmptyState } from "@/components/ui/app-empty-state"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { useMziziHarness } from "@/lib/harness"

type ServiceStatus = "operational" | "degraded" | "outage" | "maintenance" | "unknown"
interface ServiceHealth {
  name: string
  status: ServiceStatus
  latencyMs?: number
  message?: string
}

const STATUS_CONFIG: Record<ServiceStatus, { color: string; label: string }> = {
  operational: { color: "var(--status-success)", label: "Operational" },
  degraded: { color: "var(--status-warning)", label: "Degraded" },
  outage: { color: "var(--destructive)", label: "Outage" },
  maintenance: { color: "var(--status-info)", label: "Maintenance" },
  unknown: { color: "var(--color-muted-foreground)", label: "Unknown" },
}

interface MziziPlatformHealthProps {
  services: ServiceHealth[]
  /** What it says when `services` is empty. */
  emptyTitle?: string
  emptyMessage?: string
  title?: string
  compact?: boolean
  loading?: boolean
  /** Draws the failed or the not found version: the services could not be asked. */
  state?: "failed" | "missing"
  /** Asks the services again. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}

/**
 * The one line at the top, by the same rules as `overall` in the Rust build: the worst wins, and
 * nothing measured is never called working.
 */
function overall(services: ServiceHealth[] | undefined): { headline: string; color: string } {
  const has = (status: ServiceStatus) => services?.some((s) => s?.status === status)
  if (!services?.length) return { headline: "Status Unavailable", color: STATUS_CONFIG.unknown.color }
  if (has("outage")) return { headline: "Issues Detected", color: STATUS_CONFIG.outage.color }
  if (has("degraded")) return { headline: "Issues Detected", color: STATUS_CONFIG.degraded.color }
  if (has("unknown")) return { headline: "Status Unavailable", color: STATUS_CONFIG.unknown.color }
  if (has("maintenance"))
    return { headline: "Planned Maintenance", color: STATUS_CONFIG.maintenance.color }
  // A row with no status, or one that isn't on the list, is not known to work.
  if (!services.every((s) => s?.status === "operational"))
    return { headline: "Status Unavailable", color: STATUS_CONFIG.unknown.color }
  return { headline: "All Systems Operational", color: STATUS_CONFIG.operational.color }
}

/** Drawn inside the boundary, so the title stays when a service can't be drawn. */
function Services({ services }: { services: ServiceHealth[] }) {
  return services.map((svc) => {
    const c = STATUS_CONFIG[svc.status]
    return (
      <div key={svc.name} className="flex items-center justify-between px-3 py-2">
        <div className="flex items-center gap-2">
          <div
            className="size-1.5 shrink-0 rounded-full"
            style={{ backgroundColor: c.color }}
          />
          <span className="text-sm text-foreground">{svc.name}</span>
        </div>
        <div className="flex items-center gap-2">
          {svc.latencyMs != null && (
            <span className="font-mono text-xs text-muted-foreground">{svc.latencyMs}ms</span>
          )}
          <span className="text-xs font-medium" style={{ color: c.color }}>
            {c.label}
          </span>
        </div>
      </div>
    )
  })
}

export function MziziPlatformHealth({
  services,
  emptyTitle = "No services yet",
  emptyMessage = "Each service shows up here once it reports in.",
  title = "Platform Status",
  compact = false,
  loading = false,
  state,
  onRetry,
  className,
}: MziziPlatformHealthProps) {
  const { motion } = useMziziHarness("platform-health")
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
        data-slot="mzizi-platform-health"
        data-portal="https://mzizi.dev/components/mzizi-platform-health"
        data-loading
        role="status"
        className={cn("h-40 animate-pulse rounded-[var(--radius-lg,14px)] bg-muted", className)}
      />
    )

  const { headline, color: overallColor } = overall(state ? [] : services)

  return (
    <div
      data-slot="mzizi-platform-health"
      role="region"
      aria-label={title}
      style={animStyle}
      className={cn(
        "overflow-hidden rounded-[var(--radius-lg,14px)] bg-card shadow-soft",
        className
      )}
    >
      <div className="flex items-center justify-between border-b border-border px-4 py-3">
        <div className="flex items-center gap-2">
          <div className="size-2 rounded-full" style={{ backgroundColor: overallColor }} />
          <p
            className="text-sm font-semibold text-foreground"
            style={{ fontFamily: "var(--font-sans)" }}
          >
            {title}
          </p>
        </div>
        <p className="text-xs" style={{ color: overallColor }}>
          {headline}
        </p>
      </div>
      <div className={compact ? "divide-y divide-border" : "space-y-2 p-3"}>
        <SectionErrorBoundary
          section="The state of the services"
          look="plain"
          level={3}
          state={state}
          onRetry={onRetry}
          resetKey={services}
        >
          {services?.length === 0 ? (
            <EmptyState look="plain" level={3} title={emptyTitle} message={emptyMessage} />
          ) : (
            <Services services={services} />
          )}
        </SectionErrorBoundary>
      </div>
    </div>
  )
}
export type { ServiceStatus, ServiceHealth, MziziPlatformHealthProps }
