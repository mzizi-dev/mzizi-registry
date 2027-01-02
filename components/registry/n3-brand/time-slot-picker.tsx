"use client"

import * as React from "react"

import { cn } from "@/lib/utils"
import { EmptyState } from "@/components/ui/app-empty-state"

interface TimeSlot {
  time: string
  available: boolean
}

function TimeSlotPicker({
  slots,
  selected,
  onSelect,
  emptyTitle = "No times left",
  emptyMessage,
  className,
  ...props
}: {
  slots: TimeSlot[]
  selected?: string
  onSelect: (time: string) => void
  /** What it says when there is nothing in it. */
  emptyTitle?: string
  emptyMessage?: string
} & Omit<React.ComponentProps<"div">, "onSelect">) {
  if (slots.length === 0)
    return (
      <div data-slot="time-slot-picker" className={className} {...props}>
        <EmptyState look="plain" level={3} title={emptyTitle} message={emptyMessage} />
      </div>
    )

  return (
    <div
      data-slot="time-slot-picker"
      data-portal="https://mzizi.dev/components/time-slot-picker"
      className={cn(
        "grid grid-cols-3 gap-2 outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 sm:grid-cols-4",
        className
      )}
      role="listbox"
      aria-label="Available time slots"
      {...props}
    >
      {slots.map((slot) => {
        const isSelected = slot.time === selected
        return (
          <button
            key={slot.time}
            type="button"
            role="option"
            aria-selected={isSelected}
            disabled={!slot.available}
            onClick={() => slot.available && onSelect(slot.time)}
            className={cn(
              "inline-flex h-control-lg pointer-coarse:h-touch-min items-center justify-center rounded-[var(--radius-lg,14px)] text-sm font-medium tabular-nums transition-colors outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50",
              isSelected
                ? "bg-primary text-primary-foreground"
                : slot.available
                  ? "border border-border bg-input/30 text-foreground hover:bg-input/50"
                  : "cursor-not-allowed bg-muted text-muted-foreground opacity-50"
            )}
          >
            {slot.time}
          </button>
        )
      })}
    </div>
  )
}

export { TimeSlotPicker, type TimeSlot }
