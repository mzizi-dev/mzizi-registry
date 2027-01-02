"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { PageErrorBoundary, SectionErrorBoundary } from "@/components/ui/section-error-boundary"
type HTTPMethod = "GET" | "POST" | "PUT" | "PATCH" | "DELETE"
interface APIEndpoint {
  method: HTTPMethod
  path: string
  description?: string
}
interface APIExplorerPageProps {
  endpoints?: APIEndpoint[]
  selectedEndpoint?: APIEndpoint
  requestBuilder?: React.ReactNode
  responseViewer?: React.ReactNode
  authInput?: React.ReactNode
  children?: React.ReactNode
  loading?: boolean
  /** Draws the failed or the not found version: the description of the API didn't come. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}
const METHOD_COLORS: Record<HTTPMethod, string> = {
  GET: "var(--status-success)",
  POST: "var(--status-info)",
  PUT: "var(--status-warning)",
  PATCH: "var(--status-warning)",
  DELETE: "var(--destructive)",
}
/** Drawn inside its own boundary, so the request and the response stay. */
function Endpoints({
  endpoints,
  selected,
}: {
  endpoints: APIEndpoint[]
  selected?: APIEndpoint
}) {
  return endpoints.map((ep, i) => (
    <button
      key={i}
      className={cn(
        "flex min-h-control-sm pointer-coarse:min-h-touch-min w-full items-center gap-2 rounded-[var(--radius-sm,7px)] px-2 py-1.5 text-left text-sm transition-colors hover:bg-foreground/6",
        selected?.path === ep.path && "bg-secondary"
      )}
    >
      <span
        className="shrink-0 rounded px-1 py-0.5 font-mono text-sm font-bold"
        style={{ color: METHOD_COLORS[ep.method] }}
      >
        {ep.method}
      </span>
      <span className="truncate font-mono text-xs">{ep.path}</span>
    </button>
  ))
}

export function APIExplorerPage({
  endpoints,
  selectedEndpoint,
  requestBuilder,
  responseViewer,
  authInput,
  children,
  loading = false,
  state,
  onRetry,
  className,
}: APIExplorerPageProps) {
  const { motion } = useMziziHarness("api-explorer-page")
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
        data-slot="api-explorer-page"
        data-portal="https://mzizi.dev/components/api-explorer-page"
        data-loading
        role="main"
        className={cn("flex h-screen animate-pulse", className)}
      >
        <div className="w-64 bg-muted" />
        <div className="flex-1 space-y-4 p-4">
          <div className="h-12 rounded bg-muted" />
          <div className="h-96 rounded bg-muted" />
        </div>
      </main>
    )
  return (
    <main
      data-slot="api-explorer-page"
      role="main"
      aria-label="API Explorer"
      style={animStyle}
      className={cn("flex h-screen overflow-hidden", className)}
    >
      {endpoints && (
        <aside className="w-64 shrink-0 overflow-y-auto border-r border-border p-3">
          <p className="mb-2 text-xs font-medium tracking-wider text-muted-foreground uppercase">
            Endpoints
          </p>
          <SectionErrorBoundary section="The list of endpoints">
            <Endpoints endpoints={endpoints} selected={selectedEndpoint} />
          </SectionErrorBoundary>
        </aside>
      )}
      <div className="flex flex-1 flex-col overflow-y-auto">
        <SectionErrorBoundary section="This API" state={state} onRetry={onRetry}>
          {authInput && (
            <section aria-label="Authentication" className="border-b border-border p-3">
              <SectionErrorBoundary section="Sign-in" size="inline">
                {authInput}
              </SectionErrorBoundary>
            </section>
          )}
          {requestBuilder && (
            <section aria-label="Request" className="border-b border-border p-4">
              <SectionErrorBoundary section="The request">
                {requestBuilder}
              </SectionErrorBoundary>
            </section>
          )}
          {responseViewer && (
            <section aria-label="Response" className="flex-1 bg-muted/30 p-4">
              <SectionErrorBoundary section="The response">
                {responseViewer}
              </SectionErrorBoundary>
            </section>
          )}
          <PageErrorBoundary section="This part of the explorer" onRetry={onRetry}>{children}</PageErrorBoundary>
        </SectionErrorBoundary>
      </div>
    </main>
  )
}
export type { HTTPMethod, APIEndpoint, APIExplorerPageProps }
