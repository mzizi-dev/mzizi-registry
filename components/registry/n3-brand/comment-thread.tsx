"use client"

import * as React from "react"
import { MessageSquare } from "@/lib/icons"

import { EmptyState } from "@/components/ui/app-empty-state"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { cn } from "@/lib/utils"

interface Comment {
  id: string
  author: string
  avatar?: string
  content: string
  timestamp: string
  replies?: Comment[]
}

function CommentNode({
  loading = false,
  comment,
  depth = 0,
  onReply,
}: {
  /** Render the skeleton instead of the content. */
  loading?: boolean
  comment: Comment
  depth?: number
  onReply?: (parentId: string) => void
}) {
  if (loading)
    return (
      <div data-loading className="animate-pulse space-y-3 p-4">
        {Array.from({ length: 4 }).map((_, i) => (
          <div key={i} className={`flex ${i % 2 === 0 ? "" : "justify-end"}`}>
            <div className={`rounded-2xl bg-muted ${i % 2 === 0 ? "w-2/3" : "w-1/2"} h-10`} />
          </div>
        ))}
      </div>
    )

  return (
    <div
      data-slot="comment-node"
      data-portal="https://mzizi.dev/components/comment-node"
      className="flex flex-col"
    >
      <div className={cn("flex gap-3 py-3", depth > 0 && "ml-8 pl-4")}>
        <div className="size-8 shrink-0 overflow-hidden rounded-full bg-muted">
          {comment.avatar ? (
            <img src={comment.avatar} alt={comment.author} className="size-full object-cover" />
          ) : (
            <div className="flex size-full items-center justify-center text-xs font-medium text-muted-foreground">
              {comment.author[0]?.toUpperCase()}
            </div>
          )}
        </div>
        <div className="flex min-w-0 flex-1 flex-col gap-2">
          <div className="flex items-center gap-2">
            <span className="text-sm font-medium text-foreground">{comment.author}</span>
            <span className="text-xs text-muted-foreground">{comment.timestamp}</span>
          </div>
          <p className="text-sm text-foreground/90">{comment.content}</p>
          {onReply && (
            <button
              type="button"
              onClick={() => onReply(comment.id)}
              className="mt-0.5 inline-flex items-center gap-2 self-start text-xs text-muted-foreground transition-colors hover:text-foreground"
            >
              <MessageSquare className="size-3" />
              Reply
            </button>
          )}
        </div>
      </div>
      {comment.replies?.map((reply) => (
        <CommentNode key={reply.id} comment={reply} depth={depth + 1} onReply={onReply} />
      ))}
    </div>
  )
}

/** Each comment is held by itself with its replies, so one that can't be drawn leaves the others. */
function Comments({
  comments,
  onReply,
}: {
  comments: Comment[]
  onReply?: (parentId: string) => void
}) {
  return comments.map((comment, i) => (
    <SectionErrorBoundary
      key={comment?.id ?? i}
      section="This comment"
      size="row"
      resetKey={comment}
    >
      <CommentNode comment={comment} onReply={onReply} />
    </SectionErrorBoundary>
  ))
}

function CommentThread({
  loading = false,
  comments,
  label = "Comments",
  state,
  onRetry,
  emptyTitle = "No comments yet",
  emptyMessage = "What people say about this shows up here.",
  onReply,
  className,
  ...props
}: {
  /** Render the skeleton instead of the thread. */
  loading?: boolean
  comments: Comment[]
  /** What this is called where it stands: "<label> couldn't load" (default "Comments"). */
  label?: string
  /** Draws the failed or the not found version: the request for `comments` went wrong. */
  state?: "failed" | "missing"
  /** Asks for the comments again. Without it the failed version has no button. */
  onRetry?: () => void
  /** What it says when `comments` is empty. */
  emptyTitle?: string
  emptyMessage?: string
  onReply?: (parentId: string) => void
} & React.ComponentProps<"div">) {
  if (loading)
    return (
      <div data-loading className={cn("animate-pulse space-y-3 p-4", className)}>
        {Array.from({ length: 4 }).map((_, i) => (
          <div key={i} className={`flex ${i % 2 === 0 ? "" : "justify-end"}`}>
            <div className={`rounded-2xl bg-muted ${i % 2 === 0 ? "w-2/3" : "w-1/2"} h-10`} />
          </div>
        ))}
      </div>
    )

  return (
    <div
      data-slot="comment-thread"
      role={state || comments?.length === 0 ? "group" : "feed"}
      aria-label={label}
      className={cn("flex flex-col divide-y divide-border", className)}
      {...props}
    >
      <SectionErrorBoundary section={label} look="plain" state={state} onRetry={onRetry}>
        {comments?.length === 0 ? (
          <EmptyState look="plain" icon="inbox" title={emptyTitle} message={emptyMessage} />
        ) : (
          <Comments comments={comments} onReply={onReply} />
        )}
      </SectionErrorBoundary>
    </div>
  )
}

export { CommentThread, type Comment }
