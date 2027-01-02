"use client"

import * as React from "react"
import { cn } from "@/lib/utils"

interface BatchAction {
  label: string
  onClick: () => void
  variant?: "default" | "destructive"
  icon?: React.ReactNode
}

interface BatchActionBarProps extends React.ComponentProps<"div"> {
  selectedCount: number
  totalCount?: number
  actions: BatchAction[]
  onClearSelection?: () => void
}

function BatchActionBar({
  selectedCount,
  totalCount,
  actions,
  onClearSelection,
  className,
  ...props
}: BatchActionBarProps) {
  if (selectedCount === 0) return null

  return (
    <div
      data-slot="batch-action-bar"
      data-portal="https://mzizi.dev/components/batch-action-bar"
      role="toolbar"
      aria-label={`${selectedCount} items selected`}
      className={cn(
        "flex items-center gap-3 rounded-full border border-border bg-popover px-4 py-2 shadow-lg",
        className
      )}
      {...props}
    >
      <span className="text-sm font-medium">
        {selectedCount}
        {totalCount ? `/${totalCount}` : ""} selected
      </span>
      {/* With nothing to do, the count and Clear still stand. */}
      {actions.length === 0 ? null : (
        <>
          <div className="h-4 w-px bg-border" />
          <div className="flex gap-2">
            {actions.map((action, i) => (
              <button
                key={i}
                onClick={action.onClick}
                className={cn(
                  "h-8 rounded-full px-3 text-xs font-medium transition-colors",
                  action.variant === "destructive"
                    ? "bg-destructive-container text-destructive-text hover:bg-destructive/20"
                    : "bg-primary/10 text-foreground hover:bg-primary/20"
                )}
              >
                {action.icon && <span className="mr-1">{action.icon}</span>}
                {action.label}
              </button>
            ))}
          </div>
        </>
      )}
      {onClearSelection && (
        <button
          onClick={onClearSelection}
          className="ml-auto text-xs text-muted-foreground hover:text-foreground"
        >
          Clear
        </button>
      )}
    </div>
  )
}

export { BatchActionBar }
export type { BatchActionBarProps }
