"use client"

import * as React from "react"

import { EmptyState } from "@/components/ui/app-empty-state"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { cn } from "@/lib/utils"

interface ThreadMessage {
  id: string
  content: string
  sender: string
  timestamp: string
  replies?: ThreadMessage[]
}

function MessageItem({
  loading = false,
  message,
  onReply,
  depth = 0,
}: {
  /** Render the skeleton instead of the content. */
  loading?: boolean
  message: ThreadMessage
  onReply?: (parentId: string) => void
  depth?: number
}) {
  const [collapsed, setCollapsed] = React.useState(false)
  const hasReplies = message.replies && message.replies.length > 0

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
      data-slot="message-item"
      data-portal="https://mzizi.dev/components/message-item"
      className="flex gap-3"
    >
      {depth > 0 && (
        <div className="flex w-4 shrink-0 justify-center">
          <div className="w-px bg-border" />
        </div>
      )}
      <div className="min-w-0 flex-1">
        <div className="flex items-baseline gap-2">
          <span className="text-sm font-medium text-foreground">{message.sender}</span>
          <span className="text-xs text-muted-foreground">{message.timestamp}</span>
        </div>
        <p className="mt-1 text-body text-foreground [overflow-wrap:anywhere]">{message.content}</p>
        <div className="mt-1.5 flex items-center gap-3">
          {onReply && (
            <button
              onClick={() => onReply(message.id)}
              className="text-xs font-medium text-muted-foreground transition-colors hover:text-foreground"
            >
              Reply
            </button>
          )}
          {hasReplies && (
            <button
              onClick={() => setCollapsed(!collapsed)}
              className="text-xs font-medium text-muted-foreground transition-colors hover:text-foreground"
            >
              {collapsed ? `Show ${message.replies!.length} replies` : "Hide replies"}
            </button>
          )}
        </div>
        {hasReplies && !collapsed && (
          <div className="mt-2 flex flex-col gap-3">
            {message.replies!.map((reply) => (
              <MessageItem key={reply.id} message={reply} onReply={onReply} depth={depth + 1} />
            ))}
          </div>
        )}
      </div>
    </div>
  )
}

/** Each message is held by itself with its replies, so one that can't be drawn leaves the others. */
function Messages({
  messages,
  onReply,
}: {
  messages: ThreadMessage[]
  onReply?: (parentId: string) => void
}) {
  return messages.map((message, i) => (
    <SectionErrorBoundary
      key={message?.id ?? i}
      section="This message"
      size="row"
      resetKey={message}
    >
      <MessageItem message={message} onReply={onReply} />
    </SectionErrorBoundary>
  ))
}

function MessageThread({
  loading = false,
  className,
  messages,
  label = "Messages",
  state,
  onRetry,
  emptyTitle = "No messages yet",
  emptyMessage = "What people write shows up here.",
  onReply,
  ...props
}: React.ComponentProps<"div"> & {
  /** Render the skeleton instead of the thread. */
  loading?: boolean
  messages: ThreadMessage[]
  /** What this is called where it stands: "<label> couldn't load" (default "Messages"). */
  label?: string
  /** Draws the failed or the not found version: the request for `messages` went wrong. */
  state?: "failed" | "missing"
  /** Asks for the messages again. Without it the failed version has no button. */
  onRetry?: () => void
  /** What it says when `messages` is empty. */
  emptyTitle?: string
  emptyMessage?: string
  onReply?: (parentId: string) => void
}) {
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
      data-slot="message-thread"
      role="log"
      aria-label={label}
      aria-live="polite"
      className={cn("flex flex-col gap-4", className)}
      {...props}
    >
      <SectionErrorBoundary section={label} look="plain" state={state} onRetry={onRetry}>
        {messages?.length === 0 ? (
          <EmptyState look="plain" icon="inbox" title={emptyTitle} message={emptyMessage} />
        ) : (
          <Messages messages={messages} onReply={onReply} />
        )}
      </SectionErrorBoundary>
    </div>
  )
}

export { MessageThread, type ThreadMessage }
