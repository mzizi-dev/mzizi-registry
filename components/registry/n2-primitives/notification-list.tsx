"use client"

import * as React from "react"

import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { EmptyState } from "@/components/ui/app-empty-state"

interface NotificationItem {
  id: string
  title: string
  description?: string
  timestamp: string
  read: boolean
  icon?: React.ReactNode
}

interface NotificationListProps extends React.ComponentProps<"div"> {
  /** Render the skeleton instead of the content. */
  loading?: boolean
  /** Draws the failed or the not found version: the request for the notifications went wrong. */
  state?: "failed" | "missing"
  /** Asks for the notifications again. Without it the failed version has no button. */
  onRetry?: () => void
  /** What it says when there is nothing in it. */
  emptyTitle?: string
  emptyMessage?: string
  notifications: NotificationItem[]
  onRead?: (id: string) => void
}

function NotificationList({
  loading = false,
  className,
  notifications,
  onRead,
  state,
  onRetry,
  emptyTitle = "No notifications",
  emptyMessage,
  ...props
}: NotificationListProps) {
  const grouped = React.useMemo(() => {
    const groups: Record<string, NotificationItem[]> = {}
    for (const n of notifications ?? []) {
      // One that is broken still gets a place, and says so there.
      const date = n?.timestamp?.split("T")[0] ?? "Undated"
      if (!groups[date]) groups[date] = []
      groups[date].push(n)
    }
    return groups
  }, [notifications])

  if (loading)
    return (
      <div data-loading className={cn("animate-pulse space-y-3", className)}>
        {Array.from({ length: 5 }).map((_, i) => (
          <div key={i} className="flex items-center gap-3 p-3">
            <div className="size-9 shrink-0 rounded-full bg-muted" />
            <div className="flex-1 space-y-2">
              <div className="h-3.5 w-2/3 rounded bg-muted" />
              <div className="h-2.5 w-1/3 rounded bg-muted" />
            </div>
          </div>
        ))}
      </div>
    )

  return (
    <div
      data-slot="notification-list"
      data-portal="https://mzizi.dev/components/notification-list"
      className={cn("text-sm", className)}
      {...props}
    >
      {state && (
        <SectionErrorBoundary
          section="Notifications"
          look="plain"
          level={3}
          state={state}
          onRetry={onRetry}
        />
      )}
      {!state &&
        Object.entries(grouped).map(([date, items]) => (
          <div key={date} className="mb-4 last:mb-0">
            <h3 className="mb-2 px-1 text-xs font-medium tracking-wider text-muted-foreground uppercase">
              {date}
            </h3>
            <div className="flex flex-col gap-2">
              {items.map((notification, i) => (
                <SectionErrorBoundary
                  key={notification?.id ?? i}
                  section="This notification"
                  size="row"
                  resetKey={notification}
                  onRetry={onRetry}
                >
                  <NotificationRow notification={notification} onRead={onRead} />
                </SectionErrorBoundary>
              ))}
            </div>
          </div>
        ))}
      {!state && notifications?.length === 0 && (
        <EmptyState look="plain" level={3} title={emptyTitle} message={emptyMessage} />
      )}
    </div>
  )
}

function NotificationRow({
  notification,
  onRead,
}: {
  notification: NotificationItem
  onRead?: (id: string) => void
}) {
  return (
    <div
      data-slot="notification-item"
      className={cn(
        "flex items-start gap-3 rounded-[var(--radius-lg,14px)] px-3 py-2.5 transition-colors hover:bg-foreground/6",
        !notification.read && "bg-muted/30"
      )}
      onMouseEnter={() => {
        if (!notification.read) onRead?.(notification.id)
      }}
      role="article"
      aria-label={notification.title}
    >
      {/* Unread indicator */}
      <div className="mt-1.5 flex shrink-0 items-center">
        {!notification.read ? (
          <span className="size-2 rounded-full bg-primary" />
        ) : (
          <span className="size-2" />
        )}
      </div>
      {notification.icon && (
        <div className="mt-0.5 shrink-0 text-muted-foreground">{notification.icon}</div>
      )}
      <div className="min-w-0 flex-1">
        <p className={cn("truncate", !notification.read && "font-medium")}>{notification.title}</p>
        {notification.description && (
          <p className="mt-0.5 line-clamp-2 text-xs text-muted-foreground">
            {notification.description}
          </p>
        )}
        <time className="mt-1 block text-xs text-muted-foreground">{notification.timestamp}</time>
      </div>
    </div>
  )
}

export { NotificationList, type NotificationItem, type NotificationListProps }
