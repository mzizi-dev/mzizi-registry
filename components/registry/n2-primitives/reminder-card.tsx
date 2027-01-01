"use client"

import * as React from "react"
import { cn } from "@/lib/utils"
import { Repeat, X } from "@/lib/icons"

interface ReminderCardProps extends React.ComponentProps<"div"> {
  title: string
  dueAt: Date | string
  description?: string
  recurring?: boolean
  recurrenceLabel?: string
  priority?: "low" | "medium" | "high"
  onDismiss?: () => void
  onSnooze?: () => void
  onComplete?: () => void
}

const priorityColors = {
  low: "bg-status-info",
  medium: "bg-status-warning",
  high: "bg-status-danger",
}

const priorityLabels = { low: "Low priority", medium: "Medium priority", high: "High priority" }

function ReminderCard({
  title,
  dueAt,
  description,
  recurring,
  recurrenceLabel,
  priority,
  onDismiss,
  onSnooze,
  onComplete,
  className,
  ...props
}: ReminderCardProps) {
  const d = new Date(dueAt)
  const isOverdue = d.getTime() < Date.now()

  return (
    <div
      data-slot="reminder-card"
      data-portal="https://mzizi.dev/components/reminder-card"
      role="alert"
      className={cn(
        "rounded-[var(--radius-lg,14px)] shadow-soft bg-card p-4",
        className
      )}
      {...props}
    >
      <div className="flex items-start justify-between gap-2">
        <div>
          <div className="flex items-center gap-2 text-sm font-medium">
            {priority && (
              <span
                data-slot="reminder-card-priority"
                role="img"
                aria-label={priorityLabels[priority]}
                className={cn("size-2 shrink-0 rounded-full", priorityColors[priority])}
              />
            )}
            {title}
          </div>
          <div
            className={cn(
              "text-xs",
              isOverdue ? "font-medium text-destructive-text" : "text-muted-foreground"
            )}
          >
            {isOverdue ? "Overdue · " : ""}
            {d.toLocaleDateString()}{" "}
            {d.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}
          </div>
          {description && <div className="mt-1 text-xs text-muted-foreground">{description}</div>}
          {recurring && (
            <div className="mt-1 flex items-center gap-2 text-sm text-status-info-text">
              <Repeat className="size-4 shrink-0" aria-hidden="true" />
              {recurrenceLabel || "Recurring"}
            </div>
          )}
        </div>
        {onDismiss && (
          <button
            onClick={onDismiss}
            className="shrink-0 text-muted-foreground transition-colors hover:text-foreground"
            aria-label="Dismiss"
          >
            <X className="size-4" aria-hidden="true" />
          </button>
        )}
      </div>
      {(onComplete || onSnooze) && (
        <div className="mt-3 flex gap-2">
          {onComplete && (
            <button
              onClick={onComplete}
              className="h-8 flex-1 rounded-full bg-primary text-xs font-medium text-primary-foreground"
            >
              Done
            </button>
          )}
          {onSnooze && (
            <button
              onClick={onSnooze}
              className="h-8 flex-1 rounded-full bg-secondary text-xs font-medium text-foreground ring-1 ring-border-control ring-inset"
            >
              Snooze
            </button>
          )}
        </div>
      )}
    </div>
  )
}

export { ReminderCard }
export type { ReminderCardProps }
