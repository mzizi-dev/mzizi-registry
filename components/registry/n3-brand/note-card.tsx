import * as React from "react"

import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { cn } from "@/lib/utils"

const toneEdges: Record<string, string> = {
  cobalt: "ring-cobalt",
  tanzanite: "ring-tanzanite",
  malachite: "ring-malachite",
  gold: "ring-gold",
  terracotta: "ring-terracotta",
}

function NoteCard({
  loading = false,
  state,
  onRetry,
  title,
  content,
  timestamp,
  color,
  className,
  ...props
}: {
  /** Render the skeleton instead of the content. */
  loading?: boolean
  /** Draws the failed or the not found version: the note didn't come, or isn't there. */
  state?: "failed" | "missing"
  /** Asks for the note again. Without it the failed version has no button. */
  onRetry?: () => void
  title: string
  content: string
  timestamp: string
  color?: "cobalt" | "tanzanite" | "malachite" | "gold" | "terracotta"
} & React.ComponentProps<"div">) {
  if (loading)
    return (
      <div
        data-slot="note-card"
        data-portal="https://mzizi.dev/components/note-card"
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
      data-slot="note-card"
      data-color={color}
      className={cn(
        "flex flex-col gap-2 rounded-[var(--radius-xl,17px)] bg-card p-4 shadow-soft",
        color ? `ring-1 ${toneEdges[color]}` : "",
        className
      )}
      {...props}
    >
      <SectionErrorBoundary
        section="This note"
        look="plain"
        level={4}
        state={state}
        onRetry={onRetry}
      >
        <h4 className="line-clamp-1 text-sm font-medium text-foreground">{title}</h4>
        <p className="line-clamp-3 text-sm text-muted-foreground">{content}</p>
        <span className="mt-auto text-xs text-muted-foreground">{timestamp}</span>
      </SectionErrorBoundary>
    </div>
  )
}

export { NoteCard }
