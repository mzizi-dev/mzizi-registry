"use client"

// ── INFRASTRUCTURE HARNESS (auto-wired) ──
// Every brand component participates in observability, motion, a11y,
// and health monitoring via the harness. Zero manual config.
import { useMziziHarness } from "@/lib/harness"

import * as React from "react"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { cn } from "@/lib/utils"

interface MziziConversationRowProps {
  /** Renders the skeleton branch this component already implements. */
  loading?: boolean
  /** Draws the failed or the not found version: the last message didn't come. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  name: string
  avatar?: string
  lastMessage?: string
  lastMessageTime?: string
  unreadCount?: number
  isOnline?: boolean
  onClick?: () => void
  className?: string
}

/** Drawn inside the boundary. The name stays when the last message didn't come. */
function Conversation({
  state,
  onRetry,
  name,
  avatar,
  lastMessage,
  lastMessageTime,
  unreadCount = 0,
  isOnline,
}: Omit<MziziConversationRowProps, "loading" | "onClick" | "className">) {
  const initials = name
    .split(" ")
    .map((n) => n[0])
    .join("")
    .slice(0, 2)
  const hasUnread = unreadCount > 0

  return (
    <>
      {/* Avatar with online dot */}
      <div className="relative shrink-0">
        <div className="flex size-12 items-center justify-center overflow-hidden rounded-full bg-muted">
          {avatar ? (
            <img src={avatar} alt="" className="size-full object-cover" />
          ) : (
            <span className="text-sm font-semibold text-muted-foreground">{initials}</span>
          )}
        </div>
        {isOnline && (
          <div className="absolute right-0 bottom-0 size-3 rounded-full bg-status-success ring-2 ring-card" />
        )}
      </div>
      {/* Content */}
      <div className="min-w-0 flex-1">
        <div className="flex items-center justify-between gap-2">
          <span
            className={cn(
              "truncate text-sm",
              hasUnread ? "font-semibold text-foreground" : "font-medium text-foreground"
            )}
          >
            {name}
          </span>
          {lastMessageTime && (
            <span
              className={cn(
                "shrink-0 text-sm",
                hasUnread ? "font-semibold text-primary" : "text-muted-foreground"
              )}
            >
              {lastMessageTime}
            </span>
          )}
        </div>
        {state ? (
          <SectionErrorBoundary
            section={`The chat with ${name}`}
            size="inline"
            state={state}
            onRetry={onRetry}
          />
        ) : (
          (lastMessage || hasUnread) && (
            <div className="flex items-center justify-between gap-2">
              {lastMessage && (
                <span
                  className={cn(
                    "truncate text-xs",
                    hasUnread ? "text-foreground" : "text-muted-foreground"
                  )}
                >
                  {lastMessage}
                </span>
              )}
              {hasUnread && (
                <span className="ml-auto flex h-6 min-w-6 px-1 shrink-0 items-center justify-center rounded-full bg-primary text-sm font-bold text-primary-foreground leading-none">
                  {unreadCount > 99 ? "99+" : unreadCount}
                </span>
              )}
            </div>
          )
        )}
      </div>
    </>
  )
}

function MziziConversationRow({
  loading = false,
  state,
  onRetry,
  name,
  avatar,
  lastMessage,
  lastMessageTime,
  unreadCount = 0,
  isOnline,
  onClick,
  className,
}: MziziConversationRowProps) {
  const { motion } = useMziziHarness("conversation-row")
  const animStyle = React.useMemo(
    () =>
      motion.prefersReduced
        ? {}
        : {
            animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both`,
          },
    [motion]
  )
  if (loading)
    return (
      <div
        data-slot="mzizi-conversation-row"
        data-portal="https://mzizi.dev/components/mzizi-conversation-row"
        data-loading
        role="listitem"
        className={cn("flex animate-pulse items-center gap-3 px-4 py-3", className)}
      >
        <div className="size-12 shrink-0 rounded-full bg-muted" />
        <div className="flex-1 space-y-2">
          <div className="h-3.5 w-1/3 rounded bg-muted" />
          <div className="h-2.5 w-2/3 rounded bg-muted" />
        </div>
        <div className="h-2.5 w-8 rounded bg-muted" />
      </div>
    )


  return (
    <div
      data-slot="mzizi-conversation-row"
      style={animStyle}
      role="listitem"
      onClick={onClick}
      className={cn(
        "flex items-center gap-3 px-4 py-3 transition-colors",
        onClick &&
          "cursor-pointer hover:bg-foreground/6 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
        className
      )}
    >
      <SectionErrorBoundary
        section="This conversation"
        size="row"
        onRetry={onRetry}
      >
        <Conversation
          state={state}
          onRetry={onRetry}
          name={name}
          avatar={avatar}
          lastMessage={lastMessage}
          lastMessageTime={lastMessageTime}
          unreadCount={unreadCount}
          isOnline={isOnline}
        />
      </SectionErrorBoundary>
    </div>
  )
}

export { MziziConversationRow }
export type { MziziConversationRowProps }
