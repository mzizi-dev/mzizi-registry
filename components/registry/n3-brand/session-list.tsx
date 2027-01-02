"use client"

import * as React from "react"
import { Monitor, Smartphone, Globe } from "@/lib/icons"

import { cn } from "@/lib/utils"
import { EmptyState } from "@/components/ui/app-empty-state"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

interface Session {
  id: string
  device: string
  location: string
  lastActive: string
  current?: boolean
}

function getDeviceIcon(device: string) {
  const lower = device.toLowerCase()
  if (
    lower.includes("mobile") ||
    lower.includes("phone") ||
    lower.includes("android") ||
    lower.includes("ios")
  ) {
    return Smartphone
  }
  return Monitor
}

function SessionList({
  sessions,
  onRevoke,
  loading = false,
  state,
  onRetry,
  emptyTitle = "No devices signed in",
  emptyMessage,
  className,
  ...props
}: {
  sessions: Session[]
  onRevoke: (sessionId: string) => void
  /** The list is still on its way: it doesn't say yet that there is nothing in it. */
  loading?: boolean
  /** Draws the failed or the not found version: the list didn't come. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  /** What it says when there is nothing in it. */
  emptyTitle?: string
  emptyMessage?: string
} & React.ComponentProps<"div">) {
  const failed = loading ? undefined : state
  if (failed || (!loading && sessions.length === 0))
    return (
      <div data-slot="session-list" className={className} {...props}>
        {failed ? (
          <SectionErrorBoundary
            section="The devices"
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
      data-slot="session-list"
      data-portal="https://mzizi.dev/components/session-list"
      role="list"
      aria-label="Active sessions"
      className={cn("flex flex-col divide-y divide-border", className)}
      {...props}
    >
      {sessions.map((session) => {
        const DeviceIcon = getDeviceIcon(session.device)
        return (
          <div key={session.id} className="flex items-center gap-4 py-3">
            <div className="flex size-10 shrink-0 items-center justify-center rounded-[var(--radius-lg,14px)] bg-muted">
              <DeviceIcon className="size-5 text-muted-foreground" />
            </div>
            <div className="flex min-w-0 flex-1 flex-col gap-2">
              <div className="flex items-center gap-2">
                <span className="truncate text-sm font-medium text-foreground">
                  {session.device}
                </span>
                {session.current && (
                  <span className="rounded-full bg-status-success-container px-2 py-0.5 text-sm font-medium text-status-success-on-container">
                    Current
                  </span>
                )}
              </div>
              <div className="flex items-center gap-2 text-xs text-muted-foreground">
                <span className="inline-flex items-center gap-2">
                  <Globe className="size-3" />
                  {session.location}
                </span>
                <span>{session.lastActive}</span>
              </div>
            </div>
            <button
              type="button"
              onClick={() => onRevoke(session.id)}
              disabled={session.current}
              className="shrink-0 rounded-[var(--radius-lg,14px)] px-3 py-1.5 text-xs font-medium text-destructive-text transition-colors hover:bg-destructive/10 disabled:cursor-not-allowed disabled:opacity-40"
            >
              Revoke
            </button>
          </div>
        )
      })}
    </div>
  )
}

export { SessionList, type Session }
