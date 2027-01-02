"use client"

import * as React from "react"
import { cn } from "@/lib/utils"
import { EmptyState } from "@/components/ui/app-empty-state"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

type SlotStatus = "available" | "partial" | "unavailable" | "selected"

interface TimeSlot {
  time: string
  status: SlotStatus
}

interface BookingDay {
  date: string
  label: string
  slots: TimeSlot[]
}

interface BookingCalendarProps extends React.ComponentProps<"div"> {
  days: BookingDay[]
  selectedSlot?: { date: string; time: string }
  onSlotSelect?: (date: string, time: string) => void
  /** The list is still on its way: it doesn't say yet that there is nothing in it. */
  loading?: boolean
  /** Draws the failed or the not found version: the list didn't come. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  /** What it says when there is nothing in it. */
  emptyTitle?: string
  emptyMessage?: string
}

const slotStyles: Record<SlotStatus, string> = {
  available:
    "bg-status-success/10 text-foreground hover:bg-status-success/20 cursor-pointer",
  partial:
    "bg-status-warning/10 text-foreground hover:bg-status-warning/20 cursor-pointer",
  unavailable: "bg-muted/30 text-muted-foreground/40 cursor-not-allowed",
  selected: "bg-primary text-primary-foreground ring-2 ring-primary/30",
}

function BookingCalendar({
  days,
  selectedSlot,
  onSlotSelect,
  loading = false,
  state,
  onRetry,
  emptyTitle = "No days to book yet",
  emptyMessage,
  className,
  ...props
}: BookingCalendarProps) {
  const failed = loading ? undefined : state
  if (failed || (!loading && days.length === 0))
    return (
      <div data-slot="booking-calendar" className={className} {...props}>
        {failed ? (
          <SectionErrorBoundary
            section="The days"
            look="plain"
            level={3}
            state={failed}
            onRetry={onRetry}
          />
        ) : (
          <EmptyState look="plain" level={3} title={emptyTitle} message={emptyMessage} />
        )}
      </div>
    )

  return (
    <div
      data-slot="booking-calendar"
      data-portal="https://mzizi.dev/components/booking-calendar"
      className={cn("overflow-x-auto", className)}
      role="grid"
      aria-label="Booking availability"
      {...props}
    >
      <div className="inline-flex gap-3 pb-2">
        {days.map((day) => (
          <div key={day.date} className="w-28 shrink-0">
            <div className="mb-2 text-center text-xs font-medium">{day.label}</div>
            <div className="space-y-2">
              {day.slots.map((slot) => {
                const isSelected =
                  selectedSlot?.date === day.date && selectedSlot?.time === slot.time
                const effectiveStatus = isSelected ? "selected" : slot.status
                return (
                  <button
                    key={slot.time}
                    disabled={slot.status === "unavailable"}
                    onClick={() =>
                      slot.status !== "unavailable" && onSlotSelect?.(day.date, slot.time)
                    }
                    aria-label={`${slot.time} on ${day.label}: ${slot.status}`}
                    aria-pressed={isSelected}
                    className={cn(
                      "w-full rounded-[var(--radius-sm,7px)] py-1.5 text-center text-xs font-medium transition-colors",
                      slotStyles[effectiveStatus]
                    )}
                  >
                    {slot.time}
                  </button>
                )
              })}
            </div>
          </div>
        ))}
      </div>
      <div className="mt-2 flex items-center gap-4 text-sm text-muted-foreground">
        <span className="flex items-center gap-2">
          <span className="size-2 rounded-full bg-status-success/40" /> Available
        </span>
        <span className="flex items-center gap-2">
          <span className="size-2 rounded-full bg-status-warning/40" /> Limited
        </span>
        <span className="flex items-center gap-2">
          <span className="size-2 rounded-full bg-muted" /> Unavailable
        </span>
      </div>
    </div>
  )
}

export { BookingCalendar }
export type { BookingCalendarProps }
