"use client"

// ── INFRASTRUCTURE HARNESS (auto-wired) ──
// Every brand component participates in observability, motion, a11y,
// and health monitoring via the harness. Zero manual config.
import { useMziziHarness } from "@/lib/harness"

import * as React from "react"
import {
  Bell,
  Heart,
  MessageCircle,
  UserPlus,
  Calendar,
  ShieldCheck,
  Star,
  TrendingUp,
  AlertTriangle,
  Package,
  Newspaper,
  MapPin,
} from "@/lib/icons"
import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   MUKOKO NOTIFICATION ITEM
   
   Maps to system.notifications in nyuchi_platform_db.
   Each notification type gets a mineral-colored icon so users
   can scan their notification feed by color.
   ═══════════════════════════════════════════════════════════════ */

type NotificationType =
  | "like"
  | "comment"
  | "follow"
  | "event"
  | "verification"
  | "trust"
  | "achievement"
  | "alert"
  | "commerce"
  | "news"
  | "place"
  | "system"

const typeConfig: Record<
  NotificationType,
  { icon: React.ComponentType<React.SVGProps<SVGSVGElement>>; color: string }
> = {
  like: { icon: Heart, color: "var(--destructive)" },
  comment: { icon: MessageCircle, color: "var(--color-cobalt)" },
  follow: { icon: UserPlus, color: "var(--status-success)" },
  event: { icon: Calendar, color: "var(--color-tanzanite)" },
  verification: { icon: ShieldCheck, color: "var(--status-warning)" },
  trust: { icon: TrendingUp, color: "var(--status-success)" },
  achievement: { icon: Star, color: "var(--status-warning)" },
  alert: { icon: AlertTriangle, color: "var(--color-terracotta)" },
  commerce: { icon: Package, color: "var(--color-cobalt)" },
  news: { icon: Newspaper, color: "var(--color-tanzanite)" },
  place: { icon: MapPin, color: "var(--status-success)" },
  system: { icon: Bell, color: "var(--status-neutral)" },
}

interface MziziNotificationItemProps {
  /** Renders the skeleton branch this component already implements. */
  loading?: boolean
  /** Draws the failed or the not found version: the request for the notification went wrong. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  type: NotificationType
  title: string
  message?: string
  timestamp: string | Date
  read?: boolean
  actorName?: string
  actorAvatar?: string
  onClick?: () => void
  className?: string
}

function MziziNotificationItem({ state: asked, onRetry, ...card }: MziziNotificationItemProps) {
  // While it is asked for again it is loading, whatever the last answer was.
  const state = card.loading ? undefined : asked
  return (
    <SectionErrorBoundary
      section={card.title || "This notification"}
      level={3}
      size="inline"
      state={state}
      onRetry={onRetry}
      resetKey={card}
      // The app's own class places it in its list, so the failed version keeps it.
      frame={
        <div
          data-slot="mzizi-notification-item"
          role="article"
          className={cn("flex flex-wrap items-center gap-x-3 px-4 py-3", card.className)}
        >
          {state !== "missing" && (
            <span className="min-w-0 flex-auto text-sm text-foreground">{`${card.title ?? ""}`}</span>
          )}
        </div>
      }
    >
      <Notification {...card} />
    </SectionErrorBoundary>
  )
}

/** Drawn inside the boundary. */
function Notification({
  loading = false,
  type,
  title,
  message,
  timestamp,
  read = false,
  actorName,
  actorAvatar,
  onClick,
  className,
}: Omit<MziziNotificationItemProps, "state" | "onRetry">) {
  const { motion } = useMziziHarness("notification-item")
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
        data-slot="mzizi-notification-item"
        data-portal="https://mzizi.dev/components/mzizi-notification-item"
        data-loading
        role="article"
        className={cn("flex animate-pulse items-start gap-3 p-3", className)}
      >
        <div className="size-9 shrink-0 rounded-full bg-muted" />
        <div className="flex-1 space-y-2">
          <div className="h-3 w-3/4 rounded bg-muted" />
          <div className="h-2.5 w-1/2 rounded bg-muted" />
        </div>
        <div className="h-2.5 w-8 shrink-0 rounded bg-muted" />
      </div>
    )
  if (loading)
    return (
      <div
        data-slot="mzizi-notification-item"
        data-loading
        role="article"
        className={cn("flex animate-pulse items-start gap-3 px-4 py-3", className)}
      >
        <div className="size-10 shrink-0 rounded-full bg-muted" />
        <div className="flex-1 space-y-2">
          <div className="h-3 w-3/4 rounded bg-muted" />
          <div className="h-2.5 w-1/2 rounded bg-muted" />
        </div>
        <div className="h-2 w-10 shrink-0 rounded bg-muted" />
      </div>
    )

  const config = typeConfig[type] || typeConfig.system
  const Icon = config.icon
  const time = typeof timestamp === "string" ? timestamp : timestamp.toLocaleDateString()
  const initials =
    actorName
      ?.split(" ")
      .map((n) => n[0])
      .join("")
      .slice(0, 2) || ""

  return (
    <div
      data-slot="mzizi-notification-item"
      style={animStyle}
      role="article"
      data-read={read}
      onClick={onClick}
      className={cn(
        "flex gap-3 px-4 py-3 transition-colors",
        !read && "bg-primary/5",
        onClick &&
          "cursor-pointer hover:bg-foreground/6 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
        className
      )}
    >
      {/* Actor avatar or type icon */}
      {actorAvatar || actorName ? (
        <div className="relative shrink-0">
          <div className="flex size-10 items-center justify-center overflow-hidden rounded-full bg-muted">
            {actorAvatar ? (
              <img src={actorAvatar} alt="" className="size-full object-cover" />
            ) : (
              <span className="text-xs font-semibold text-muted-foreground">{initials}</span>
            )}
          </div>
          {/* Type badge overlay */}
          <div
            className="absolute -right-0.5 -bottom-0.5 flex size-[18px] items-center justify-center rounded-full ring-2 ring-card"
            style={{ backgroundColor: config.color }}
          >
            <Icon className="size-2.5 text-background" strokeWidth={2.5} />
          </div>
        </div>
      ) : (
        <div
          className="flex size-10 shrink-0 items-center justify-center rounded-sm"
          style={{ backgroundColor: `color-mix(in srgb, ${config.color} 15%, transparent)` }}
        >
          <Icon className="size-5" style={{ color: config.color }} />
        </div>
      )}
      {/* Content */}
      <div className="min-w-0 flex-1">
        <div
          className={cn("text-sm", read ? "text-muted-foreground" : "font-medium text-foreground")}
        >
          {title}
        </div>
        {message && (
          <div className="mt-0.5 line-clamp-2 text-xs text-muted-foreground">{message}</div>
        )}
        <div className="mt-1 text-sm text-muted-foreground/60">{time}</div>
      </div>
      {/* Unread dot */}
      {!read && <div className="mt-2 size-2 shrink-0 rounded-full bg-primary" />}
    </div>
  )
}

export { MziziNotificationItem }
export type { MziziNotificationItemProps, NotificationType }
