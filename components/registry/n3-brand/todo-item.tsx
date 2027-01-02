"use client"

import * as React from "react"
import { cva } from "class-variance-authority"
import { Calendar } from "@/lib/icons"

import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { cn } from "@/lib/utils"

const priorityVariants = cva(
  "inline-flex rounded-full px-2 py-0.5 text-sm font-medium uppercase tracking-wider",
  {
    variants: {
      priority: {
        low: "bg-muted text-muted-foreground",
        medium:
          "bg-status-warning-container text-status-warning-on-container",
        high: "bg-destructive-container text-destructive-text",
      },
    },
    defaultVariants: { priority: "low" },
  }
)

function TodoItem({
  loading = false,
  state,
  onRetry,
  title,
  completed = false,
  priority = "low",
  dueDate,
  onToggle,
  className,
  ...props
}: {
  /** Render the skeleton instead of the content. */
  loading?: boolean
  /** Draws the failed or the not found version: the task didn't come, or isn't there. */
  state?: "failed" | "missing"
  /** Asks for the task again. Without it the failed version has no button. */
  onRetry?: () => void
  title: string
  completed?: boolean
  priority?: "low" | "medium" | "high"
  dueDate?: string
  onToggle?: () => void
} & Omit<React.ComponentProps<"div">, "title">) {
  if (loading)
    return (
      <div
        data-slot="todo-item"
        data-portal="https://mzizi.dev/components/todo-item"
        data-loading
        className={cn("animate-pulse space-y-3 rounded-[var(--radius-lg,14px)] bg-card p-4 shadow-soft", className)}
      >
        <div className="h-4 w-2/3 rounded bg-muted" />
        <div className="h-3 w-full rounded bg-muted" />
        <div className="h-3 w-1/2 rounded bg-muted" />
      </div>
    )

  // The name stays. There is no box to tick, because nobody knows whether the task is done.
  if (state)
    return (
      <div
        data-slot="todo-item"
        className={cn(
          "flex flex-wrap items-center gap-x-3 rounded-[var(--radius-lg,14px)] px-3 py-2.5",
          className
        )}
        {...props}
      >
        <span className="min-w-0 flex-auto text-sm text-foreground">{title}</span>
        <SectionErrorBoundary section="This task" size="inline" state={state} onRetry={onRetry} />
      </div>
    )

  return (
    <div
      data-slot="todo-item"
      data-completed={completed || undefined}
      className={cn(
        "flex items-center gap-3 rounded-[var(--radius-lg,14px)] px-3 py-2.5 transition-colors hover:bg-foreground/6",
        className
      )}
      {...props}
    >
      <button
        type="button"
        role="checkbox"
        aria-checked={completed}
        onClick={onToggle}
        className={cn(
          "flex size-7 shrink-0 items-center justify-center rounded-[var(--radius-md,12px)] border-2 transition-colors",
          completed
            ? "border-primary bg-primary text-primary-foreground"
            : "border-border hover:border-foreground/30"
        )}
      >
        {completed && (
          <svg className="size-3" viewBox="0 0 12 12" fill="none">
            <path
              d="M2 6l3 3 5-5"
              stroke="currentColor"
              strokeWidth="2"
              strokeLinecap="round"
              strokeLinejoin="round"
            />
          </svg>
        )}
      </button>
      <span
        className={cn(
          "flex-1 text-sm",
          completed ? "text-muted-foreground line-through" : "text-foreground"
        )}
      >
        {title}
      </span>
      <span className={cn(priorityVariants({ priority }))}>{priority}</span>
      {dueDate && (
        <span className="inline-flex items-center gap-2 text-xs text-muted-foreground">
          <Calendar className="size-3" />
          {dueDate}
        </span>
      )}
    </div>
  )
}

export { TodoItem, priorityVariants }
