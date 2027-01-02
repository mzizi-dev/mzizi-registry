import * as React from "react"
import { Globe, Clock } from "@/lib/icons"

import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { cn } from "@/lib/utils"

/** Drawn inside the boundary, so the address stays when the rest can't be drawn. */
function Events({
  events,
  emptyTitle,
  lastTriggered,
}: {
  events: string[]
  emptyTitle: string
  lastTriggered?: string
}) {
  return (
    <>
      {events.length === 0 && <p className="text-xs text-muted-foreground">{emptyTitle}</p>}
      <div className="flex flex-wrap gap-2">
        {events.map((event) => (
          <span
            key={event}
            className="rounded-full bg-muted px-2 py-0.5 text-xs font-medium text-muted-foreground"
          >
            {event}
          </span>
        ))}
      </div>
      {lastTriggered && (
        <div className="flex items-center gap-2 text-xs text-muted-foreground">
          <Clock className="size-3" />
          <span>Last triggered {lastTriggered}</span>
        </div>
      )}
    </>
  )
}

function WebhookCard({
  loading = false,
  state,
  onRetry,
  url,
  events,
  emptyTitle = "No events chosen yet",
  status,
  lastTriggered,
  className,
  ...props
}: {
  /** Render the skeleton instead of the content. */
  loading?: boolean
  /** Draws the failed or the not found version: the webhook's record didn't come, or isn't there. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  url: string
  events: string[]
  /** What it says when `events` is empty. */
  emptyTitle?: string
  status: "active" | "inactive"
  lastTriggered?: string
} & React.ComponentProps<"div">) {
  if (loading)
    return (
      <div
        data-slot="webhook-card"
        data-portal="https://mzizi.dev/components/webhook-card"
        data-loading
        className={cn("animate-pulse space-y-3 rounded-[var(--radius-lg,14px)] bg-card p-4 shadow-soft", className)}
      >
        <div className="h-4 w-2/3 rounded bg-muted" />
        <div className="h-3 w-full rounded bg-muted" />
        <div className="h-3 w-1/2 rounded bg-muted" />
      </div>
    )

  return (
    <div
      data-slot="webhook-card"
      data-status={status}
      className={cn(
        "flex flex-col gap-3 rounded-[var(--radius-lg,14px)] bg-card p-4 text-card-foreground shadow-soft",
        className
      )}
      {...props}
    >
      <div className="flex items-center justify-between gap-2">
        <div className="flex items-center gap-2 truncate">
          <Globe className="size-4 shrink-0 text-muted-foreground" />
          <code className="truncate font-mono text-sm">{url}</code>
        </div>
        {/* No state is shown when it isn't known: "inactive" would be a claim. */}
        {!state && (
          <span
            className={cn(
              "inline-flex items-center gap-2 rounded-full px-2 py-0.5 text-xs font-medium",
              status === "active"
                ? "bg-status-success-container text-status-success-on-container"
                : "bg-muted text-muted-foreground"
            )}
          >
            <span
              className={cn(
                "size-1.5 rounded-full",
                status === "active"
                  ? "bg-status-success"
                  : "bg-muted-foreground"
              )}
            />
            {status}
          </span>
        )}
      </div>
      <SectionErrorBoundary section="This webhook" size="inline" state={state} onRetry={onRetry}>
        <Events events={events} emptyTitle={emptyTitle} lastTriggered={lastTriggered} />
      </SectionErrorBoundary>
    </div>
  )
}

export { WebhookCard }
