"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { Ban, Check, RefreshCw, Save, TriangleAlert, WifiOff, type LucideIcon } from "@/lib/icons"

type SyncState = "synced" | "syncing" | "conflicts" | "error" | "queued" | "offline"

interface SyncInfo {
  state: SyncState
  progress?: number
  pendingChanges?: number
  conflicts?: number
  lastSynced?: string
  error?: string
}

interface MziziSyncStatusProps {
  sync: SyncInfo
  compact?: boolean
  onResolveConflicts?: () => void
  onRetry?: () => void
  className?: string
}

const STATE_CONFIG: Record<SyncState, { color: string; label: string; icon: LucideIcon }> = {
  synced: { color: "var(--status-success)", label: "Synced", icon: Check },
  syncing: {
    color: "var(--status-info)",
    label: "Syncing",
    icon: RefreshCw,
  },
  conflicts: {
    color: "var(--status-warning)",
    label: "Conflicts",
    icon: TriangleAlert,
  },
  error: {
    color: "var(--destructive)",
    label: "Sync Error",
    icon: Ban,
  },
  queued: {
    color: "var(--status-info)",
    label: "Changes Queued",
    icon: Save,
  },
  offline: {
    color: "var(--destructive)",
    label: "Offline",
    icon: WifiOff,
  },
}

export function MziziSyncStatus({
  sync,
  compact = false,
  onResolveConflicts,
  onRetry,
  className,
}: MziziSyncStatusProps) {
  const config = STATE_CONFIG[sync.state]

  if (compact) {
    return (
      <div
        data-slot="mzizi-sync-status"
        data-portal="https://mzizi.dev/components/mzizi-sync-status"
        role="status"
        aria-label={config.label}
        className={cn("flex items-center gap-2", className)}
      >
        <div className="size-2 rounded-full" style={{ backgroundColor: config.color }} />
        <span className="text-xs text-muted-foreground">
          {config.label}
          {sync.pendingChanges ? ` (${sync.pendingChanges})` : ""}
        </span>
      </div>
    )
  }

  return (
    <div
      data-slot="mzizi-sync-status"
      role="status"
      aria-live="polite"
      className={cn(
        "flex items-center gap-3 rounded-[var(--radius-lg,14px)] bg-card p-3.5 shadow-soft",
        className
      )}
    >
      <config.icon
        className={sync.state === "syncing" ? "animate-spin" : ""}
        size={18}
        color={config.color}
      />
      <div className="min-w-0 flex-1">
        <p className="text-xs font-medium" style={{ color: config.color }}>
          {config.label}
        </p>
        {sync.state === "syncing" && sync.progress != null && (
          <div className="mt-1 h-1 overflow-hidden rounded-full bg-muted">
            <div
              className="h-full rounded-full transition-all"
              style={{ width: `${sync.progress}%`, backgroundColor: config.color }}
            />
          </div>
        )}
        {sync.conflicts != null && sync.conflicts > 0 && (
          <p className="text-xs text-muted-foreground">
            {sync.conflicts} conflict{sync.conflicts > 1 ? "s" : ""} to resolve
          </p>
        )}
        {sync.lastSynced && (
          <p className="text-xs text-muted-foreground/60">Last synced: {sync.lastSynced}</p>
        )}
        {sync.error && <p className="text-xs text-destructive-text">{sync.error}</p>}
      </div>
      {sync.state === "conflicts" && onResolveConflicts && (
        <button
          onClick={onResolveConflicts}
          className="min-h-[48px] px-2 text-xs font-medium transition-colors hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
          style={{ color: config.color }}
        >
          Resolve
        </button>
      )}
      {sync.state === "error" && onRetry && (
        <button
          onClick={onRetry}
          className="min-h-[48px] px-2 text-xs font-medium text-destructive-text transition-colors hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
        >
          Retry
        </button>
      )}
    </div>
  )
}
export type { SyncState, SyncInfo, MziziSyncStatusProps }
