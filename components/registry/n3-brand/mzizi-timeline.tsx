"use client"

// ── INFRASTRUCTURE HARNESS (auto-wired) ──
// Every brand component participates in observability, motion, a11y,
// and health monitoring via the harness. Zero manual config.
import { useMziziHarness } from "@/lib/harness"

import * as React from "react"
import { Clock, MapPin, Users } from "@/lib/icons"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { cn } from "@/lib/utils"

/* ═══════════════════════════════════════════════════════════════
   NYUCHI TIMELINE — 4.2.0 signature date-railed discover list.

   A date-railed list: each day is a left rail (weekday · big day
   numeral · month) beside a stack of tight horizontal rows. Each row
   reads time · title · host · location with an avatar stack and a
   right thumbnail. Harness-wired for reduced-motion entry +
   observability. Quiet rows, full 1px borders, 13px muted metadata —
   the 4.2.0 density. Used for event/agenda discovery across the
   ecosystem (Mukoko Events, planner, any date-anchored feed).
   ═══════════════════════════════════════════════════════════════ */

type Mineral = "cobalt" | "tanzanite" | "malachite" | "gold" | "terracotta"

const mineralDot: Record<Mineral, string> = {
  cobalt: "var(--color-cobalt)",
  tanzanite: "var(--color-tanzanite)",
  malachite: "var(--color-malachite)",
  gold: "var(--color-gold)",
  terracotta: "var(--color-terracotta)",
}

interface TimelineItem {
  id: string
  /** Grouping + rail anchor. */
  date: string | Date
  time?: string
  title: string
  host?: string
  location?: string
  attendeeCount?: number
  /** Avatar image URLs (renders up to 3 as an overlapping stack). */
  avatars?: string[]
  /** Right-edge thumbnail. */
  thumbnail?: string
  href?: string
  mineral?: Mineral
  category?: string
}

interface MziziTimelineProps {
  items: TimelineItem[]
  loading?: boolean
  /** What this is called where it stands: "<label> couldn't load" (default "Timeline"). */
  label?: string
  /** Draws the failed or the not found version: the request for `items` went wrong. */
  state?: "failed" | "missing"
  /** Asks for the items again. Without it the failed version has no button. */
  onRetry?: () => void
  emptyState?: React.ReactNode
  className?: string
}

function toDate(d: string | Date): Date {
  return typeof d === "string" ? new Date(d.length <= 10 ? `${d}T00:00:00` : d) : d
}
function dayKey(d: Date): string {
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`
}

function AvatarStack({ avatars }: { avatars: string[] }) {
  const shown = avatars.slice(0, 3)
  return (
    <div className="flex -space-x-2" aria-hidden>
      {shown.map((src, i) => (
        // eslint-disable-next-line @next/next/no-img-element
        <img
          key={i}
          src={src}
          alt=""
          className="size-6 rounded-full border-2 border-card object-cover"
        />
      ))}
    </div>
  )
}

function TimelineRow({ item, index }: { item: TimelineItem; index: number }) {
  const { motion } = useMziziHarness("timeline-row")
  const style = React.useMemo(
    () =>
      motion.prefersReduced
        ? {}
        : {
            animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both`,
            animationDelay: `${motion.staggerDelay(index)}ms`,
          },
    [motion, index]
  )
  const dot = mineralDot[item.mineral ?? "malachite"]

  const body = (
    <>
      <div className="min-w-0 flex-1">
        <div className="flex items-center gap-2 text-sm text-muted-foreground">
          <span
            className="size-1.5 shrink-0 rounded-full"
            style={{ backgroundColor: dot }}
            aria-hidden
          />
          {item.time && (
            <span className="inline-flex items-center gap-2">
              <Clock className="size-3" aria-hidden />
              {item.time}
            </span>
          )}
          {item.category && <span className="truncate">{item.category}</span>}
        </div>
        <h3 className="mt-1 truncate text-[17px] leading-normal font-semibold text-foreground">
          {item.title}
        </h3>
        <div className="mt-1 flex flex-wrap items-center gap-x-3 gap-y-2 text-sm text-muted-foreground">
          {item.host && <span className="truncate">{item.host}</span>}
          {item.location && (
            <span className="inline-flex items-center gap-2 truncate">
              <MapPin className="size-3 shrink-0" aria-hidden />
              {item.location}
            </span>
          )}
          {item.attendeeCount != null && item.attendeeCount > 0 && (
            <span className="inline-flex items-center gap-2">
              <Users className="size-3 shrink-0" aria-hidden />
              {item.attendeeCount}
            </span>
          )}
        </div>
      </div>

      {item.avatars && item.avatars.length > 0 && <AvatarStack avatars={item.avatars} />}

      {item.thumbnail && (
        <div className="size-14 shrink-0 overflow-hidden rounded-[var(--radius-md,12px)] bg-muted">
          {/* eslint-disable-next-line @next/next/no-img-element */}
          <img src={item.thumbnail} alt="" className="size-full object-cover" />
        </div>
      )}
    </>
  )

  const classes =
    "group/timeline flex items-center gap-3 rounded-[var(--radius-card,14px)] border bg-card px-3.5 py-3 text-card-foreground transition-colors hover:border-border-control focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"

  return item.href ? (
    <a data-slot="mzizi-timeline-row" href={item.href} className={classes} style={style}>
      {body}
    </a>
  ) : (
    <div data-slot="mzizi-timeline-row" className={classes} style={style}>
      {body}
    </div>
  )
}

/** Drawn inside the boundary: it reads every date before it draws the first day. */
function Days({ items }: { items: TimelineItem[] }) {
  const groups = React.useMemo(() => {
    const map = new Map<string, { date: Date; items: TimelineItem[] }>()
    for (const item of items) {
      const d = toDate(item.date)
      const key = dayKey(d)
      const g = map.get(key)
      if (g) g.items.push(item)
      else map.set(key, { date: d, items: [item] })
    }
    return Array.from(map.values()).sort((a, b) => a.date.getTime() - b.date.getTime())
  }, [items])

  return groups.map((group) => {
    const weekday = group.date.toLocaleDateString(undefined, { weekday: "short" })
    const month = group.date.toLocaleDateString(undefined, { month: "short" })
    return (
      <div key={dayKey(group.date)} className="flex gap-4">
        {/* Date rail */}
        <div className="w-12 shrink-0 pt-2 text-center">
          <div className="text-sm leading-normal font-medium tracking-wide text-muted-foreground uppercase">
            {weekday}
          </div>
          <div
            className="mt-1 text-2xl leading-none font-bold text-foreground"
            style={{ fontFamily: "var(--font-serif)" }}
          >
            {group.date.getDate()}
          </div>
          <div className="mt-0.5 text-sm leading-normal tracking-wide text-muted-foreground uppercase">
            {month}
          </div>
        </div>
        {/* Rows */}
        <div className="flex min-w-0 flex-1 flex-col gap-2">
          {group.items.map((item, i) => (
            <TimelineRow key={item.id} item={item} index={i} />
          ))}
        </div>
      </div>
    )
  })
}

function MziziTimeline({
  items,
  loading = false,
  label = "Timeline",
  state,
  onRetry,
  emptyState,
  className,
}: MziziTimelineProps) {
  useMziziHarness("timeline")

  if (loading) {
    return (
      <div
        data-slot="mzizi-timeline"
        data-portal="https://mzizi.dev/components/mzizi-timeline"
        aria-busy="true"
        className={cn("flex flex-col gap-6", className)}
      >
        {Array.from({ length: 3 }).map((_, gi) => (
          <div key={gi} className="flex gap-4">
            <div className="w-12 shrink-0 animate-pulse space-y-2">
              <div className="h-3 w-8 rounded bg-muted" />
              <div className="h-6 w-8 rounded bg-muted" />
            </div>
            <div className="flex flex-1 flex-col gap-2">
              {Array.from({ length: 2 }).map((_, ri) => (
                <div
                  key={ri}
                  className="h-[77px] animate-pulse rounded-[var(--radius-card,14px)] border bg-card"
                />
              ))}
            </div>
          </div>
        ))}
      </div>
    )
  }

  if (!state && items?.length === 0) return <>{emptyState}</>

  return (
    <div data-slot="mzizi-timeline" className={cn("flex flex-col gap-6", className)}>
      <SectionErrorBoundary section={label} state={state} onRetry={onRetry} resetKey={items}>
        <Days items={items} />
      </SectionErrorBoundary>
    </div>
  )
}

export { MziziTimeline }
export type { MziziTimelineProps, TimelineItem }
