"use client"

import * as React from "react"
import { Loader2 } from "@/lib/icons"

import { cn } from "@/lib/utils"
import { PageErrorBoundary, SectionErrorBoundary } from "@/components/ui/section-error-boundary"

interface InfiniteScrollProps extends React.ComponentProps<"div"> {
  onLoadMore: () => void | Promise<void>
  hasMore: boolean
  loading?: boolean
  /** Says that the next items couldn't load, in place of asking for more by itself. */
  state?: "failed" | "missing"
  /** Asks for them again. `onLoadMore` unless it is given. */
  onRetry?: () => void
  threshold?: number
}

function InfiniteScroll({
  className,
  onLoadMore,
  hasMore,
  loading = false,
  state: asked,
  onRetry,
  threshold = 100,
  children,
  ...props
}: InfiniteScrollProps) {
  // While they are asked for again it is loading, whatever the last answer was.
  const state = loading ? undefined : asked
  const sentinelRef = React.useRef<HTMLDivElement>(null)
  const loadMoreRef = React.useRef(onLoadMore)
  loadMoreRef.current = onLoadMore
  // Try again has asked for the next items, so the watcher that starts after it doesn't ask as well.
  const askedRef = React.useRef(false)

  React.useEffect(() => {
    const sentinel = sentinelRef.current
    if (!sentinel || !hasMore || state) return

    const observer = new IntersectionObserver(
      (entries) => {
        const asked = askedRef.current
        askedRef.current = false
        if (asked) return
        if (entries[0]?.isIntersecting) {
          loadMoreRef.current()
        }
      },
      { rootMargin: `${threshold}px` }
    )

    observer.observe(sentinel)
    return () => observer.disconnect()
  }, [hasMore, threshold, state])

  return (
    <div
      data-slot="infinite-scroll"
      data-portal="https://mzizi.dev/components/infinite-scroll"
      className={cn(className)}
      {...props}
    >
      <PageErrorBoundary section="These items">{children}</PageErrorBoundary>
      {state && (
        <SectionErrorBoundary
          section="The next items"
          look="plain"
          level={3}
          state={state}
          onRetry={() => {
            askedRef.current = true
            if (onRetry) onRetry()
            else void onLoadMore()
          }}
        />
      )}
      {hasMore && !state && (
        <div
          ref={sentinelRef}
          data-slot="infinite-scroll-sentinel"
          className="flex items-center justify-center py-4"
        >
          {loading && <Loader2 className="size-5 animate-spin text-muted-foreground" />}
        </div>
      )}
      {!hasMore && !state && React.Children.count(children) > 0 && (
        <p className="py-4 text-center text-sm text-muted-foreground">No more items</p>
      )}
    </div>
  )
}

export { InfiniteScroll, type InfiniteScrollProps }
