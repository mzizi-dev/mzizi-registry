"use client"

import * as React from "react"
import { cn } from "@/lib/utils"
import { Globe, Lock } from "@/lib/icons"
import { useMziziHarness } from "@/lib/harness"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   NYUCHI GROUP CARD — Brand Component (Pre-Wired)
   Mineral: Terracotta (community, Ubuntu, connection).
   ✅ HARNESS  ✅ TOKENS  ✅ STRICT MINERAL RULES  ✅ TOUCH 45px+
   ═══════════════════════════════════════════════════════════════ */

interface CircleMember {
  name: string
  avatarUrl?: string
}

interface MziziGroupCardProps {
  loading?: boolean
  /** Draws the failed or the not found version: the group didn't come, or isn't there. */
  state?: "failed" | "missing"
  /** Asks for the group again. Without it the failed version has no button. */
  onRetry?: () => void
  name: string
  description?: string
  memberCount: number
  members?: CircleMember[]
  topics?: string[]
  joined?: boolean
  activity?: "quiet" | "active" | "buzzing"
  privacy?: "open" | "closed" | "secret"
  coverUrl?: string
  onJoin?: () => void
  onClick?: () => void
  className?: string
}

const activityDot = {
  quiet: "bg-muted-foreground/40",
  active: "bg-status-success",
  buzzing: "bg-status-warning",
} as const

/** Drawn inside the boundary, so a group with something missing takes only the card's own room. */
function Group({
  name,
  description,
  memberCount,
  members = [],
  topics = [],
  joined = false,
  activity = "active",
  privacy = "open",
  coverUrl,
  onJoin,
}: Omit<MziziGroupCardProps, "loading" | "state" | "onRetry" | "onClick" | "className">) {
  return (
    <>
      <div
        className="relative h-20 bg-gradient-to-br from-primary/20 to-primary/5"
        style={
          coverUrl
            ? {
                backgroundImage: `url(${coverUrl})`,
                backgroundSize: "cover",
                backgroundPosition: "center",
              }
            : undefined
        }
      >
        <span className="absolute top-3 right-3 inline-flex items-center gap-2 rounded-full bg-background/80 px-2 py-0.5 text-sm font-medium text-muted-foreground backdrop-blur-sm">
          {privacy === "open" ? (
            <Globe className="size-4" aria-hidden="true" />
          ) : (
            <Lock className="size-4" aria-hidden="true" />
          )}
          {privacy === "secret" ? "Secret" : privacy === "closed" ? "Closed" : "Open"}
        </span>
      </div>
      <div className="space-y-3 p-4">
        <div>
          <h3
            className="truncate text-sm font-semibold text-foreground"
          >
            {name}
          </h3>
          <div className="mt-0.5 flex items-center gap-2 text-sm text-muted-foreground">
            <span className={cn("size-1.5 rounded-full", activityDot[activity])} />
            <span>{activity}</span>
            <span>·</span>
            <span>{memberCount.toLocaleString()} members</span>
          </div>
        </div>
        {description && (
          <p className="line-clamp-2 text-xs leading-relaxed text-muted-foreground">
            {description}
          </p>
        )}
        {members.length > 0 && (
          <div className="flex items-center -space-x-2">
            {members.slice(0, 5).map((m, i) => (
              <div
                key={i}
                className="flex size-7 items-center justify-center overflow-hidden rounded-full border-2 border-card bg-muted text-sm font-bold text-muted-foreground"
              >
                {m.avatarUrl ? (
                  <img src={m.avatarUrl} alt={m.name} className="size-full object-cover" />
                ) : (
                  m.name.charAt(0).toUpperCase()
                )}
              </div>
            ))}
            {memberCount > 5 && (
              <div className="flex size-7 items-center justify-center rounded-full border-2 border-card bg-muted text-sm font-medium text-muted-foreground">
                +{Math.min(memberCount - 5, 99)}
              </div>
            )}
          </div>
        )}
        {topics.length > 0 && (
          <div className="flex flex-wrap gap-2">
            {topics.slice(0, 3).map((t) => (
              <span
                key={t}
                className="rounded-full bg-primary/10 px-2 py-0.5 text-sm font-medium text-foreground"
              >
                {t}
              </span>
            ))}
          </div>
        )}
        {onJoin && (
          <button
            onClick={(e) => {
              e.stopPropagation()
              onJoin()
            }}
            className={cn(
              "flex h-12 w-full items-center justify-center rounded-full text-sm font-medium transition-opacity hover:opacity-80",
              joined
                ? "border border-border bg-secondary text-foreground"
                : "bg-primary text-primary-foreground"
            )}
          >
            {joined ? "Joined" : "Join Circle"}
          </button>
        )}
      </div>
    </>
  )
}

export function MziziGroupCard({
  loading = false,
  state,
  onRetry,
  name,
  description,
  memberCount,
  members,
  topics,
  joined,
  activity,
  privacy,
  coverUrl,
  onJoin,
  onClick,
  className,
}: MziziGroupCardProps) {
  const { motion } = useMziziHarness("group-card")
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
        data-slot="mzizi-group-card"
        data-loading
        role="article"
        className={cn("animate-pulse overflow-hidden rounded-[var(--radius-lg,14px)] bg-card shadow-soft", className)}
      >
        <div className="h-20 bg-muted" />
        <div className="space-y-2 p-4">
          <div className="h-4 w-1/2 rounded bg-muted" />
          <div className="h-2.5 w-2/3 rounded bg-muted" />
          <div className="mt-2 flex gap-2">
            {Array.from({ length: 4 }).map((_, i) => (
              <div key={i} className="size-6 rounded-full bg-muted" />
            ))}
          </div>
        </div>
      </div>
    )
  return (
    <div
      data-slot="mzizi-group-card"
      role="article"
      onClick={onClick}
      style={animStyle}
      className={cn(
        "group/circle overflow-hidden rounded-[var(--radius-lg,14px)] shadow-soft bg-card text-card-foreground transition-colors hover:ring-1 hover:ring-border focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
        onClick && "cursor-pointer",
        className
      )}
    >
      <SectionErrorBoundary section={name || "This group"} look="plain" level={3} state={state} onRetry={onRetry}>
        <Group
          name={name}
          description={description}
          memberCount={memberCount}
          members={members}
          topics={topics}
          joined={joined}
          activity={activity}
          privacy={privacy}
          coverUrl={coverUrl}
          onJoin={onJoin}
        />
      </SectionErrorBoundary>
    </div>
  )
}
