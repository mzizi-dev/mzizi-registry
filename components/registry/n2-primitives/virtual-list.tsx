"use client"

import * as React from "react"

import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { EmptyState } from "@/components/ui/app-empty-state"

interface VirtualListProps<T> extends Omit<React.ComponentProps<"div">, "children"> {
  /** Render the skeleton instead of the content. */
  loading?: boolean
  /** What this is called where it stands: "<label> couldn't load" (default "This list"). */
  label?: string
  /** Draws the failed or the not found version: the request for the items went wrong. */
  state?: "failed" | "missing"
  /** Asks for the items again. Without it the failed version has no button. */
  onRetry?: () => void
  /** What it says when there is nothing in it. */
  emptyTitle?: string
  emptyMessage?: string
  items: T[]
  renderItem: (item: T, index: number) => React.ReactNode
  itemHeight: number
  overscan?: number
}

function VirtualList<T>({
  className,
  loading = false,
  label = "This list",
  state,
  onRetry,
  emptyTitle = "Nothing here yet",
  emptyMessage,
  items,
  renderItem,
  itemHeight,
  overscan = 5,
  ...props
}: VirtualListProps<T>) {
  const containerRef = React.useRef<HTMLDivElement>(null)
  // The box is there only once there are rows, so the watcher starts with it.
  const drawn = !loading && !state && items.length > 0
  const [scrollTop, setScrollTop] = React.useState(0)
  const [containerHeight, setContainerHeight] = React.useState(0)

  React.useEffect(() => {
    const container = containerRef.current
    if (!container) return
    // A new box starts at the top, wherever the one before it was.
    setScrollTop(container.scrollTop)

    const observer = new ResizeObserver((entries) => {
      for (const entry of entries) {
        setContainerHeight(entry.contentRect.height)
      }
    })
    observer.observe(container)
    return () => observer.disconnect()
  }, [drawn])

  const handleScroll = React.useCallback((e: React.UIEvent<HTMLDivElement>) => {
    setScrollTop(e.currentTarget.scrollTop)
  }, [])

  const totalHeight = items.length * itemHeight
  const startIndex = Math.max(0, Math.floor(scrollTop / itemHeight) - overscan)
  const endIndex = Math.min(
    items.length,
    Math.ceil((scrollTop + containerHeight) / itemHeight) + overscan
  )

  const visibleItems = React.useMemo(() => {
    const result: React.ReactNode[] = []
    for (let i = startIndex; i < endIndex; i++) {
      result.push(
        <div
          key={i}
          data-slot="virtual-list-item"
          style={{
            position: "absolute",
            top: 0,
            left: 0,
            width: "100%",
            height: itemHeight,
            transform: `translateY(${i * itemHeight}px)`,
          }}
        >
          <SectionErrorBoundary
            section="This one"
            size="inline"
            resetKey={items[i]}
            onRetry={onRetry}
          >
            {() => renderItem(items[i]!, i)}
          </SectionErrorBoundary>
        </div>
      )
    }
    return result
  }, [items, startIndex, endIndex, itemHeight, renderItem, onRetry])

  if (loading)
    return (
      <div
        data-slot="virtual-list"
        data-portal="https://mzizi.dev/components/virtual-list"
        data-loading
        className={cn("animate-pulse space-y-2", className)}
      >
        {Array.from({ length: 8 }).map((_, i) => (
          <div key={i} className="h-12 rounded-[var(--radius-md,12px)] bg-muted" />
        ))}
      </div>
    )
  if (state || items.length === 0)
    return (
      <div data-slot="virtual-list" className={className} {...props}>
        {state ? (
          <SectionErrorBoundary section={label} level={3} state={state} onRetry={onRetry} />
        ) : (
          <EmptyState look="plain" level={3} title={emptyTitle} message={emptyMessage} />
        )}
      </div>
    )

  return (
    <div
      ref={containerRef}
      data-slot="virtual-list"
      onScroll={handleScroll}
      className={cn("relative overflow-auto", className)}
      {...props}
    >
      <div data-slot="virtual-list-inner" style={{ height: totalHeight, position: "relative" }}>
        {visibleItems}
      </div>
    </div>
  )
}

export { VirtualList }
export type { VirtualListProps }
