"use client"

import * as React from "react"
import { Progress as ProgressPrimitive } from "radix-ui"

import { cn } from "@/lib/utils"

/**
 * The reading a bar shows. The fill is `value / max`, held between empty and full. No value is no
 * reading yet, so it is empty. A `max` of 0 or less has nothing left to do, so any value is
 * complete. The Rust build (`progress.rs`) follows the same rules.
 */
function reading(value: number | null | undefined, max: number | undefined) {
  if (value == null || Number.isNaN(value)) return { value: null, max: max && max > 0 ? max : 100 }
  const total = max ?? 100
  if (!(total > 0)) return { value: 1, max: 1 }
  return { value: Math.min(Math.max(value, 0), total), max: total }
}

function Progress({
  className,
  value,
  max,
  ...props
}: React.ComponentProps<typeof ProgressPrimitive.Root>) {
  const now = reading(value, max)
  const fill = now.value === null ? 0 : (now.value / now.max) * 100

  return (
    <ProgressPrimitive.Root
      data-slot="progress"
      data-portal="https://mzizi.dev/components/progress"
      className={cn(
        "relative flex h-3 w-full items-center overflow-x-hidden rounded-full bg-muted",
        className
      )}
      value={now.value}
      max={now.max}
      {...props}
    >
      <ProgressPrimitive.Indicator
        data-slot="progress-indicator"
        className="size-full flex-1 bg-primary transition-all"
        style={{ transform: `translateX(-${100 - fill}%)` }}
      />
    </ProgressPrimitive.Root>
  )
}

export { Progress }
