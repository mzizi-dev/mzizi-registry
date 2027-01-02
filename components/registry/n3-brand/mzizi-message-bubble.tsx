"use client"

// ── INFRASTRUCTURE HARNESS (auto-wired) ──
// Every brand component participates in observability, motion, a11y,
// and health monitoring via the harness. Zero manual config.
import { useMziziHarness } from "@/lib/harness"

import * as React from "react"
import { Check, CheckCheck, Clock } from "@/lib/icons"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { cn } from "@/lib/utils"

type DeliveryStatus = "sending" | "sent" | "delivered" | "read"
type BubbleVariant = "sent" | "received"

const deliveryIcons: Record<
  DeliveryStatus,
  { icon: React.ComponentType<React.SVGProps<SVGSVGElement>>; color: string }
> = {
  sending: { icon: Clock, color: "var(--status-neutral)" },
  sent: { icon: Check, color: "var(--status-neutral)" },
  delivered: { icon: CheckCheck, color: "var(--status-neutral)" },
  read: { icon: CheckCheck, color: "var(--primary)" },
}

interface MziziMessageBubbleProps {
  /** Renders the skeleton branch this component already implements. */
  loading?: boolean
  /** Draws the failed or the not found version: the message didn't come, or was taken away. */
  state?: "failed" | "missing"
  /** Asks for the message again. Without it the failed version has no button. */
  onRetry?: () => void
  content: string
  variant?: BubbleVariant
  timestamp?: string
  /** How far a sent message got. Nothing is drawn when left out: never guess that it was read. */
  deliveryStatus?: DeliveryStatus
  senderName?: string
  senderAvatar?: string
  reactions?: { emoji: string; count: number }[]
  isFirstInGroup?: boolean
  className?: string
}

function MziziMessageBubble({
  loading = false,
  state,
  onRetry,
  content,
  variant = "received",
  timestamp,
  deliveryStatus,
  senderName,
  senderAvatar,
  reactions,
  isFirstInGroup = true,
  className,
}: MziziMessageBubbleProps) {
  const { motion } = useMziziHarness("message-bubble")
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
        data-slot="mzizi-message-bubble"
        data-portal="https://mzizi.dev/components/mzizi-message-bubble"
        data-loading
        role="article"
        className={cn("max-w-[75%] animate-pulse space-y-2 rounded-2xl bg-muted p-3", className)}
      >
        <div className="h-3 w-full rounded bg-foreground/5" />
        <div className="h-3 w-2/3 rounded bg-foreground/5" />
      </div>
    )

  const isSent = variant === "sent"
  const initials =
    senderName
      ?.split(" ")
      .map((n) => n[0])
      .join("")
      .slice(0, 2) || ""
  const ds = deliveryStatus && deliveryIcons[deliveryStatus]

  return (
    <div
      data-slot="mzizi-message-bubble"
      style={animStyle}
      role="article"
      className={cn("flex gap-2", isSent ? "flex-row-reverse" : "flex-row", className)}
    >
      {/* Avatar (received only, first in group) */}
      {!isSent && isFirstInGroup && (
        <div className="flex size-8 shrink-0 items-center justify-center rounded-full bg-muted text-xs font-semibold text-muted-foreground">
          {senderAvatar ? (
            <img src={senderAvatar} alt="" className="size-full rounded-full object-cover" />
          ) : (
            initials
          )}
        </div>
      )}
      {!isSent && !isFirstInGroup && <div className="size-8 shrink-0" />}

      <div className={cn("min-w-0 max-w-[85%]", isSent && "items-end", !isSent && "items-start")}>
        {/* Sender name */}
        {!isSent && isFirstInGroup && senderName && (
          <span className="mb-0.5 ml-1 text-sm font-medium text-muted-foreground">
            {senderName}
          </span>
        )}
        {/* Bubble */}
        <div
          className={cn(
            "rounded-2xl px-3.5 py-2.5 text-body leading-relaxed [overflow-wrap:anywhere]",
            isSent && !state
              ? "rounded-br-md bg-primary text-primary-foreground"
              : "rounded-bl-md bg-card text-foreground shadow-soft"
          )}
        >
          <SectionErrorBoundary
            section="This message"
            size="inline"
            state={state}
            onRetry={onRetry}
          >
            {content}
          </SectionErrorBoundary>
        </div>
        {/* Timestamp + delivery status */}
        <div
          className={cn(
            "mt-0.5 flex items-center gap-2 px-1",
            isSent ? "justify-end" : "justify-start"
          )}
        >
          {timestamp && <span className="text-sm text-muted-foreground">{timestamp}</span>}
          {isSent && ds && <ds.icon className="size-3" style={{ color: ds.color }} />}
        </div>
        {/* Reactions */}
        {reactions && reactions.length > 0 && (
          <div className={cn("mt-1 flex gap-2", isSent ? "justify-end" : "justify-start")}>
            {reactions.map((r, i) => (
              <span
                key={i}
                className="inline-flex items-center gap-2 rounded-full bg-card px-1.5 py-0.5 text-xs ring-1 ring-border"
              >
                {r.emoji}
                {r.count > 1 && (
                  <span className="text-sm text-muted-foreground">{r.count}</span>
                )}
              </span>
            ))}
          </div>
        )}
      </div>
    </div>
  )
}

export { MziziMessageBubble }
export type { MziziMessageBubbleProps, BubbleVariant, DeliveryStatus }
