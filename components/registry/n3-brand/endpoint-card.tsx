import * as React from "react"
import { cva } from "class-variance-authority"

import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { cn } from "@/lib/utils"

type HttpMethod = "GET" | "POST" | "PUT" | "DELETE" | "PATCH"

const methodBadgeVariants = cva(
  "inline-flex shrink-0 items-center rounded-[var(--radius-md,12px)] px-2 py-0.5 text-xs font-bold uppercase",
  {
    variants: {
      method: {
        GET: "bg-status-success/10 text-status-success-text",
        POST: "bg-status-info/10 text-status-info-text",
        PUT: "bg-status-warning/10 text-status-warning-text",
        DELETE: "bg-destructive-container text-destructive-text",
        PATCH: "bg-status-premium/10 text-status-premium-text",
      },
    },
    defaultVariants: {
      method: "GET",
    },
  }
)

interface EndpointCardProps extends React.ComponentProps<"div"> {
  /** Render the skeleton instead of the content. */
  loading?: boolean
  /** Draws the failed or the not found version: what it does didn't come, or isn't there. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  method: HttpMethod
  path: string
  description?: string
  deprecated?: boolean
}

function EndpointCard({
  loading = false,
  state,
  onRetry,
  className,
  method,
  path,
  description,
  deprecated = false,
  ...props
}: EndpointCardProps) {
  if (loading)
    return (
      <div
        data-slot="endpoint-card"
        data-portal="https://mzizi.dev/components/endpoint-card"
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
      data-slot="endpoint-card"
      className={cn(
        "flex items-start gap-3 rounded-[var(--radius-xl,17px)] bg-card px-4 py-3 text-sm shadow-soft transition-colors",
        deprecated && "opacity-60",
        className
      )}
      {...props}
    >
      <span data-slot="endpoint-method" className={cn(methodBadgeVariants({ method }))}>
        {method}
      </span>
      <div className="min-w-0 flex-1">
        <div className="flex items-center gap-2">
          <code className="truncate font-mono text-sm font-medium text-foreground">{path}</code>
          {deprecated && (
            <span className="shrink-0 rounded-[var(--radius-md,12px)] bg-destructive-container px-1.5 py-0.5 text-sm font-medium text-destructive-text uppercase">
              Deprecated
            </span>
          )}
        </div>
        {state ? (
          <div className="mt-1 text-xs text-muted-foreground">
            <SectionErrorBoundary section={path} size="inline" state={state} onRetry={onRetry} />
          </div>
        ) : (
          description && <p className="mt-1 text-xs text-muted-foreground">{description}</p>
        )}
      </div>
    </div>
  )
}

export { EndpointCard, methodBadgeVariants, type EndpointCardProps, type HttpMethod }
