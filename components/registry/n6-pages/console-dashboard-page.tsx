"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { PageErrorBoundary, SectionErrorBoundary } from "@/components/ui/section-error-boundary"
interface ConsoleProject {
  name: string
  status: "active" | "deploying" | "error" | "paused"
  lastDeploy?: string
  region?: string
}
interface ConsoleDashboardPageProps {
  projects?: ConsoleProject[]
  usage?: React.ReactNode
  traffic?: React.ReactNode
  quickActions?: { label: string; onClick: () => void }[]
  children?: React.ReactNode
  loading?: boolean
  /** Draws the failed or the not found version: the account's data didn't come. */
  state?: "failed" | "missing"
  /** Asks for the data again. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}
/** Drawn inside its own boundary, so usage and traffic stay. */
function Projects({ projects }: { projects: ConsoleProject[] }) {
  return projects.map((p) => (
    <div
      key={p.name}
      className="rounded-[var(--radius-lg,14px)] shadow-soft bg-card p-4"
    >
      <div className="flex items-center justify-between">
        <span className="font-medium">{p.name}</span>
        <div
          className="size-2 rounded-full"
          style={{
            backgroundColor:
              p.status === "active"
                ? "var(--status-success)"
                : p.status === "error"
                  ? "var(--destructive)"
                  : p.status === "deploying"
                    ? "var(--status-info)"
                    : "var(--color-muted-foreground)",
          }}
        />
      </div>
      <div className="mt-2 flex items-center gap-3 text-xs text-muted-foreground">
        {p.region && <span>{p.region}</span>}
        {p.lastDeploy && <span>{p.lastDeploy}</span>}
      </div>
    </div>
  ))
}

export function ConsoleDashboardPage({
  projects,
  usage,
  traffic,
  quickActions,
  children,
  loading = false,
  state,
  onRetry,
  className,
}: ConsoleDashboardPageProps) {
  const { motion } = useMziziHarness("console-dashboard-page")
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
        data-slot="console-dashboard-page"
        data-portal="https://mzizi.dev/components/console-dashboard-page"
        data-loading
        role="main"
        className={cn("animate-pulse space-y-4 p-6", className)}
      >
        <div className="h-8 w-1/3 rounded bg-muted" />
        <div className="grid grid-cols-1 gap-4 lg:grid-cols-3">
          {[1, 2, 3].map((i) => (
            <div key={i} className="h-40 rounded-[var(--radius-lg,14px)] bg-muted" />
          ))}
        </div>
      </main>
    )
  return (
    <main
      data-slot="console-dashboard-page"
      role="main"
      aria-label="Console Dashboard"
      style={animStyle}
      className={cn("flex flex-col gap-6 p-6", className)}
    >
      <header className="flex items-center justify-between">
        <h1 className="text-xl font-bold">Dashboard</h1>
        {quickActions && (
          <div className="flex gap-2">
            {quickActions.map((a, i) => (
              <button
                key={i}
                onClick={a.onClick}
                className="min-h-[48px] rounded-full bg-primary px-4 text-sm font-medium text-primary-foreground transition-colors hover:opacity-90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
              >
                {a.label}
              </button>
            ))}
          </div>
        )}
      </header>
      <SectionErrorBoundary section="The dashboard" state={state} onRetry={onRetry}>
        {projects && (
          <SectionErrorBoundary section="Projects" onRetry={onRetry} resetKey={projects}>
            <section
              aria-label="Projects"
              className="grid grid-cols-1 gap-3 md:grid-cols-2 lg:grid-cols-3"
            >
              <Projects projects={projects} />
            </section>
          </SectionErrorBoundary>
        )}
        <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
          {usage && (
            <section aria-label="Usage">
              <SectionErrorBoundary section="Usage">{usage}</SectionErrorBoundary>
            </section>
          )}
          {traffic && (
            <section aria-label="Traffic">
              <SectionErrorBoundary section="Traffic">{traffic}</SectionErrorBoundary>
            </section>
          )}
        </div>
        <PageErrorBoundary section="The rest of the dashboard" onRetry={onRetry}>{children}</PageErrorBoundary>
      </SectionErrorBoundary>
    </main>
  )
}
export type { ConsoleProject, ConsoleDashboardPageProps }
