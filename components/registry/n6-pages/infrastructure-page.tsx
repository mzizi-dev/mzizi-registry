"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { PageErrorBoundary, SectionErrorBoundary } from "@/components/ui/section-error-boundary"
interface InfraService {
  name: string
  status: "operational" | "degraded" | "outage" | "maintenance"
  uptime?: string
  latency?: number
}
interface InfrastructurePageProps {
  services?: InfraService[]
  deployments?: React.ReactNode
  resources?: React.ReactNode
  incidents?: React.ReactNode
  children?: React.ReactNode
  loading?: boolean
  /** Draws the failed or the not found version: the state of the services didn't come. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}
/** Drawn inside its own boundary, so the rest of the page stays. */
function Services({ services }: { services: InfraService[] }) {
  return services.map((s) => (
    <div
      key={s.name}
      className="rounded-[var(--radius-lg,14px)] shadow-soft bg-card p-3.5"
    >
      <div className="flex items-center justify-between">
        <span className="text-sm font-medium">{s.name}</span>
        <div
          className="size-2 rounded-full"
          style={{
            backgroundColor:
              s.status === "operational"
                ? "var(--status-success)"
                : s.status === "degraded"
                  ? "var(--status-warning)"
                  : s.status === "outage"
                    ? "var(--destructive)"
                    : "var(--status-info)",
          }}
        />
      </div>
      <div className="mt-1 flex items-center gap-3 text-xs text-muted-foreground">
        {s.uptime && <span>{s.uptime}</span>}
        {s.latency != null && <span>{s.latency}ms</span>}
      </div>
    </div>
  ))
}

export function InfrastructurePage({
  services,
  deployments,
  resources,
  incidents,
  children,
  loading = false,
  state,
  onRetry,
  className,
}: InfrastructurePageProps) {
  const { motion } = useMziziHarness("infrastructure-page")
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
        data-slot="infrastructure-page"
        data-portal="https://mzizi.dev/components/infrastructure-page"
        data-loading
        role="main"
        className={cn("animate-pulse space-y-4 p-6", className)}
      >
        <div className="h-8 w-1/3 rounded bg-muted" />
        <div className="grid grid-cols-2 gap-3 lg:grid-cols-4">
          {[1, 2, 3, 4].map((i) => (
            <div key={i} className="h-20 rounded-[var(--radius-lg,14px)] bg-muted" />
          ))}
        </div>
      </main>
    )
  return (
    <main
      data-slot="infrastructure-page"
      role="main"
      aria-label="Infrastructure"
      style={animStyle}
      className={cn("flex flex-col gap-6 p-6", className)}
    >
      <h1 className="text-xl font-bold">Infrastructure</h1>
      <SectionErrorBoundary section="The state of the services" state={state} onRetry={onRetry}>
        {services && (
          <SectionErrorBoundary section="Service health" onRetry={onRetry} resetKey={services}>
            <section aria-label="Service health" className="grid grid-cols-2 gap-3 lg:grid-cols-4">
              <Services services={services} />
            </section>
          </SectionErrorBoundary>
        )}
        <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
          {resources && (
            <section aria-label="Resources">
              <SectionErrorBoundary section="Resources">{resources}</SectionErrorBoundary>
            </section>
          )}
          {deployments && (
            <section aria-label="Deployments">
              <SectionErrorBoundary section="Deployments">{deployments}</SectionErrorBoundary>
            </section>
          )}
        </div>
        {incidents && (
          <section aria-label="Incidents">
            <SectionErrorBoundary section="Incidents">{incidents}</SectionErrorBoundary>
          </section>
        )}
        <PageErrorBoundary section="The rest of the services" onRetry={onRetry}>{children}</PageErrorBoundary>
      </SectionErrorBoundary>
    </main>
  )
}
export type { InfraService, InfrastructurePageProps }
