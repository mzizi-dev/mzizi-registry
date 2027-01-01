import * as React from "react"
import { cn } from "@/lib/utils"

interface EventBlockProps extends React.ComponentProps<"div"> {
  title: string
  startTime?: string
  endTime?: string
  color?: string
  category?: string
  onClick?: () => void
  compact?: boolean
}

function EventBlock({
  title,
  startTime,
  endTime,
  color = "var(--color-malachite,#64FFDA)",
  category,
  onClick,
  compact = false,
  className,
  ...props
}: EventBlockProps) {
  return (
    <div
      data-slot="event-block"
      data-portal="https://mzizi.dev/components/event-block"
      role={onClick ? "button" : undefined}
      tabIndex={onClick ? 0 : undefined}
      onClick={onClick}
      className={cn(
        "overflow-hidden rounded-[var(--radius-sm,7px)] px-2 transition-opacity",
        compact ? "py-0.5" : "py-1.5",
        onClick && "cursor-pointer hover:opacity-80",
        className
      )}
      style={{ backgroundColor: `color-mix(in oklab, ${color} 16%, var(--card))` }}
      {...props}
    >
      <div className={cn("flex items-center gap-2 font-medium", compact ? "text-sm" : "text-xs")}>
        <span aria-hidden="true" className="size-2 shrink-0 rounded-full" style={{ backgroundColor: color }} />
        <span className="truncate">{title}</span>
      </div>
      {/* `category` was destructured and never rendered, and the meta line was
          gated on `startTime` alone — so an all-day event carrying only a
          category showed nothing below the title. */}
      {!compact && (startTime || category) && (
        <div className="text-sm text-muted-foreground">
          {startTime ? `${startTime}${endTime ? ` – ${endTime}` : ""}` : ""}
          {startTime && category ? " · " : ""}
          {category ?? ""}
        </div>
      )}
    </div>
  )
}

export { EventBlock }
export type { EventBlockProps }
