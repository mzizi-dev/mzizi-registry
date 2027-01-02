"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { EmptyState } from "@/components/ui/app-empty-state"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

// NYUCHI CHANGELOG RENDERER — N10: Documentation Outlier
//
// Renders the database changelog as a visual timeline.
// Reads from: public.changelog (nodes_affected, components_added, etc.)
// Note: The changelog table uses nodes_affected (integer[]) —
// this interface mirrors that column name exactly.

export interface ChangelogEntry {
  version: string
  title: string
  description: string
  date: string
  nodesAffected?: number[]
  componentsAdded?: string[]
  componentsModified?: string[]
  componentsDeprecated?: string[]
}

export interface ChangelogRendererProps {
  entries: ChangelogEntry[]
  /** The list is still on its way: it doesn't say yet that there is nothing in it. */
  loading?: boolean
  /** Draws the failed or the not found version: the list didn't come. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  /** What it says when there is nothing in it. */
  emptyTitle?: string
  emptyMessage?: string
  className?: string
}

// Ecosystem node labels — maps node number to its title
const NODE_LABELS: Record<number, string> = {
  1: "Tokens",
  2: "Primitives",
  3: "Brand",
  4: "Safety",
  5: "Resilience",
  6: "Pages",
  7: "Shell",
  8: "Assurance",
  9: "Fundi",
  10: "Documentation",
}

// Node axis — determines badge colour
const NODE_AXIS: Record<number, "vertical" | "horizontal" | "depth" | "outlier"> = {
  1: "vertical",
  2: "horizontal",
  3: "horizontal",
  4: "vertical",
  5: "vertical",
  6: "horizontal",
  7: "horizontal",
  8: "depth",
  9: "outlier",
  10: "outlier",
}

const AXIS_COLOURS: Record<string, string> = {
  horizontal: "bg-cobalt-container text-cobalt-on-container",
  vertical: "bg-tanzanite-container text-tanzanite-on-container",
  depth: "bg-malachite-container text-malachite-on-container",
  outlier: "bg-gold-container text-gold-on-container",
}

export function ChangelogRenderer({
  entries,
  loading = false,
  state,
  onRetry,
  emptyTitle = "No releases yet",
  emptyMessage,
  className,
}: ChangelogRendererProps) {
  const failed = loading ? undefined : state
  if (failed || (!loading && entries.length === 0))
    return (
      <div data-slot="mzizi-changelog-renderer" className={className}>
        {failed ? (
          <SectionErrorBoundary
            section="The releases"
            look="plain"
            level={3}
            state={failed}
            onRetry={onRetry}
          />
        ) : (
          <EmptyState level={3} title={emptyTitle} message={emptyMessage} />
        )}
      </div>
    )
  return (
    <div
      data-slot="mzizi-changelog-renderer"
      data-portal="https://mzizi.dev/components/mzizi-changelog-renderer"
      className={cn("flex flex-col gap-8", className)}
      role="feed"
      aria-label="Changelog"
    >
      {entries.map((entry) => (
        <article key={entry.version} className="relative pl-6">
          {/* The entry's dot */}
          <div className="absolute top-2 left-0 size-2 rounded-full bg-primary" />

          {/* Version + date */}
          <div className="flex flex-wrap items-baseline gap-3">
            <span className="font-mono text-sm font-bold text-primary">{entry.version}</span>
            <time className="text-xs text-muted-foreground">{entry.date}</time>
          </div>

          <h3 className="mt-1 text-lg font-semibold">{entry.title}</h3>
          <p className="mt-1 text-sm text-muted-foreground">{entry.description}</p>

          {/* Nodes affected badges */}
          {entry.nodesAffected && entry.nodesAffected.length > 0 && (
            <div className="mt-2 flex flex-wrap gap-2" aria-label="Nodes affected">
              {entry.nodesAffected.map((n) => (
                <span
                  key={n}
                  className={cn(
                    "rounded-full px-2 py-0.5 text-xs font-medium",
                    AXIS_COLOURS[NODE_AXIS[n] ?? "horizontal"]
                  )}
                  title={`N${n} — ${NODE_LABELS[n] ?? "Unknown"} (${NODE_AXIS[n] ?? "unknown"} axis)`}
                >
                  N{n}
                </span>
              ))}
            </div>
          )}

          {/* Component changes */}
          {entry.componentsAdded && entry.componentsAdded.length > 0 && (
            <div className="mt-2 flex flex-wrap gap-2" aria-label="Components added">
              {entry.componentsAdded.map((c) => (
                <span
                  key={c}
                  className="rounded bg-status-success-container px-1.5 py-0.5 text-xs text-status-success-on-container"
                >
                  +{c}
                </span>
              ))}
            </div>
          )}

          {entry.componentsModified && entry.componentsModified.length > 0 && (
            <div className="mt-1 flex flex-wrap gap-2" aria-label="Components modified">
              {entry.componentsModified.map((c) => (
                <span
                  key={c}
                  className="rounded bg-cobalt-container px-1.5 py-0.5 text-xs text-cobalt-on-container"
                >
                  ~{c}
                </span>
              ))}
            </div>
          )}

          {entry.componentsDeprecated && entry.componentsDeprecated.length > 0 && (
            <div className="mt-1 flex flex-wrap gap-2" aria-label="Components deprecated">
              {entry.componentsDeprecated.map((c) => (
                <span
                  key={c}
                  className="rounded bg-status-warning-container px-1.5 py-0.5 text-xs text-status-warning-on-container line-through"
                >
                  {c}
                </span>
              ))}
            </div>
          )}
        </article>
      ))}
    </div>
  )
}

export type { ChangelogRendererProps as MziziChangelogRendererProps }
