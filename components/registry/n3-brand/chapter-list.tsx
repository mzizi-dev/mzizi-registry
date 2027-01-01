"use client"

import * as React from "react"
import { EmptyState } from "@/components/ui/app-empty-state"
import { cn } from "@/lib/utils"
import { Check, Lock } from "@/lib/icons"

interface Chapter {
  id: string
  number: number
  title: string
  wordCount?: number
  publishedAt?: string
  locked?: boolean
  read?: boolean
}

interface ChapterListProps extends React.ComponentProps<"nav"> {
  chapters: Chapter[]
  currentChapterId?: string
  onChapterSelect?: (id: string) => void
  /** What it says when `chapters` is empty. */
  emptyTitle?: string
  emptyMessage?: string
}

function ChapterList({
  chapters,
  currentChapterId,
  onChapterSelect,
  emptyTitle = "No chapters yet",
  emptyMessage,
  className,
  ...props
}: ChapterListProps) {
  return (
    <nav
      data-slot="chapter-list"
      data-portal="https://mzizi.dev/components/chapter-list"
      aria-label="Table of contents"
      className={cn("space-y-2", className)}
      {...props}
    >
      {chapters.length === 0 && (
        <EmptyState look="plain" icon="inbox" title={emptyTitle} message={emptyMessage} />
      )}
      {chapters.map((ch) => (
        <button
          key={ch.id}
          onClick={() => !ch.locked && onChapterSelect?.(ch.id)}
          aria-current={ch.id === currentChapterId ? "page" : undefined}
          disabled={ch.locked}
          className={cn(
            "flex w-full items-center gap-3 rounded-[var(--radius-md,12px)] px-3 py-2.5 text-left text-sm transition-colors",
            ch.id === currentChapterId
              ? "bg-primary/10 font-medium text-foreground"
              : "hover:bg-foreground/6",
            ch.locked && "cursor-not-allowed opacity-50",
            ch.read && ch.id !== currentChapterId && "text-muted-foreground"
          )}
        >
          <span className="w-6 shrink-0 text-center font-mono text-xs text-muted-foreground">
            {ch.number}
          </span>
          <span className="flex-1 truncate">{ch.title}</span>
          <div className="flex items-center gap-2 text-sm text-muted-foreground">
            {ch.wordCount && <span>{(ch.wordCount / 1000).toFixed(1)}k</span>}
            {ch.locked && (
              <span className="text-status-warning-text">
                <Lock className="size-4" aria-hidden="true" />
                <span className="sr-only">Locked</span>
              </span>
            )}
            {ch.read && !ch.locked && (
              <span className="text-status-success-text">
                <Check className="size-4" aria-hidden="true" />
                <span className="sr-only">Read</span>
              </span>
            )}
          </div>
        </button>
      ))}
    </nav>
  )
}

export { ChapterList }
export type { ChapterListProps }
