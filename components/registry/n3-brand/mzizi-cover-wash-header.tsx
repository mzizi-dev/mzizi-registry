"use client"

// ── INFRASTRUCTURE HARNESS (auto-wired) ──
// Every brand component participates in observability, motion, a11y,
// and health monitoring via the harness. Zero manual config.
import { useMziziHarness } from "@/lib/harness"

import * as React from "react"
import { Calendar, MapPin, Users } from "@/lib/icons"
import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   NYUCHI COVER-WASH HEADER — 4.2.0 cover-wash signature.

   A full-bleed event/detail header that derives the whole page tint
   and CTA colour from the cover's category mineral. The cover is an
   image OR a gradient with a legibility scrim; the title, optional
   kicker/subtitle and a small inline meta row (date · location ·
   host) overlay it, and a CTA slot (children) sits with them.

   The point of the component: from an accent (or mineral) it emits
   --event-primary and --wash as inline custom properties on the
   root, so every descendant — and the rest of the detail page —
   inherits the wash context. Accent defaults to --brand-accent so
   each app swaps its own mineral. Harness-wired for reduced-motion
   entry + observability.
   ═══════════════════════════════════════════════════════════════ */

type Mineral = "cobalt" | "tanzanite" | "malachite" | "gold" | "terracotta"

const mineralColors: Record<Mineral, string> = {
  cobalt: "var(--color-cobalt)",
  tanzanite: "var(--color-tanzanite)",
  malachite: "var(--color-malachite)",
  gold: "var(--color-gold)",
  terracotta: "var(--color-terracotta)",
}

interface MziziCoverWashHeaderProps {
  /** Big page title. */
  title: string
  /** Optional supporting line under the title. */
  subtitle?: string
  /** Small eyebrow above the title. */
  kicker?: string
  /** Cover image URL (variant: image). Takes precedence over the gradient. */
  coverImage?: string
  /** CSS gradient for the cover when there is no image (variant: gradient). */
  coverGradient?: string
  /** Accent that seeds --event-primary + --wash. Defaults to --brand-accent. */
  accent?: string
  /** Mineral shortcut for the accent (ignored when `accent` is set). */
  mineral?: Mineral
  /** When the page already provides --event-primary / --wash (e.g. an event
      themed elsewhere), inherit them instead of re-emitting — avoids a
      self-referential custom-property cycle and keeps the header on-theme. */
  inheritWash?: boolean
  date?: string
  location?: string
  host?: string
  loading?: boolean
  /** What it is called where it couldn't be drawn: "<label> couldn't load" (default "This page's header"). */
  label?: string
  /** Draws the failed or the not found version: the request for what is in it went wrong. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  /** CTA slot — actions, right/bottom aligned. */
  children?: React.ReactNode
  className?: string
}

function MziziCoverWashHeader({
  title,
  subtitle,
  kicker,
  coverImage,
  coverGradient,
  accent,
  mineral,
  inheritWash = false,
  date,
  location,
  host,
  loading = false,
  label = "This page's header",
  state,
  onRetry,
  children,
  className,
}: MziziCoverWashHeaderProps) {
  const { motion } = useMziziHarness("cover-wash-header")
  const animStyle = React.useMemo(
    () =>
      motion.prefersReduced
        ? {}
        : {
            animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both`,
          },
    [motion]
  )

  const accentColor = inheritWash
    ? "var(--event-primary)"
    : (accent ?? (mineral ? mineralColors[mineral] : "var(--primary)"))
  const wash = `color-mix(in srgb, ${accentColor} 8%, var(--surface))`
  const fallbackGradient = `linear-gradient(135deg, color-mix(in srgb, ${accentColor} 40%, transparent), color-mix(in srgb, ${accentColor} 12%, transparent))`

  const rootStyle = (
    inheritWash
      ? { ...animStyle }
      : {
          ...animStyle,
          "--event-primary": accentColor,
          "--wash": wash,
          background: wash,
        }
  ) as React.CSSProperties

  if (loading) {
    return (
      <header
        data-slot="mzizi-cover-wash-header"
        aria-busy="true"
        className={cn("overflow-hidden rounded-[var(--radius-card,14px)] border", className)}
      >
        <div className="h-52 w-full animate-pulse bg-muted" />
        <div className="space-y-2 p-4">
          <div className="h-3 w-24 animate-pulse rounded bg-muted" />
          <div className="h-7 w-2/3 animate-pulse rounded bg-muted" />
          <div className="h-4 w-1/2 animate-pulse rounded bg-muted" />
        </div>
      </header>
    )
  }

  if (state) {
    return (
      <header
        data-slot="mzizi-cover-wash-header"
        data-state={state}
        className={cn("overflow-hidden rounded-[var(--radius-card,14px)] border", className)}
      >
        <SectionErrorBoundary section={label} look="plain" state={state} onRetry={onRetry} />
      </header>
    )
  }

  const hasMeta = Boolean(date || location || host)

  return (
    <header
      data-slot="mzizi-cover-wash-header"
      data-variant={coverImage ? "image" : "gradient"}
      style={rootStyle}
      className={cn("overflow-hidden rounded-[var(--radius-card,14px)] border", className)}
    >
      {/* Full-bleed cover with legibility scrim + overlaid content */}
      <div className="relative min-h-[13.125rem] w-full">
        {coverImage ? (
          // eslint-disable-next-line @next/next/no-img-element
          <img
            src={coverImage}
            alt=""
            aria-hidden
            className="absolute inset-0 size-full object-cover"
          />
        ) : (
          <div
            className="absolute inset-0"
            style={{ background: coverGradient ?? fallbackGradient }}
            aria-hidden
          />
        )}
        {/* Scrim */}
        <div
          className="absolute inset-0"
          style={{
            background:
              "linear-gradient(to top, rgba(0,0,0,0.72), rgba(0,0,0,0.15) 55%, transparent)",
          }}
          aria-hidden
        />

        <div className="relative flex min-h-[13.125rem] flex-col justify-end gap-3 p-4 sm:p-6">
          <div className="min-w-0">
            {kicker && (
              <div
                className="mb-1 text-sm leading-normal font-semibold tracking-wide uppercase"
                style={{ color: "color-mix(in srgb, var(--event-primary) 65%, white)" }}
              >
                {kicker}
              </div>
            )}
            <h1
              className="text-2xl leading-tight font-bold text-white sm:text-3xl"
              style={{ fontFamily: "var(--font-serif)" }}
            >
              {title}
            </h1>
            {subtitle && (
              <p className="mt-1 max-w-prose text-[15px] leading-normal text-white/85">{subtitle}</p>
            )}
          </div>

          {(hasMeta || children) && (
            <div className="flex flex-wrap items-center justify-between gap-3">
              {hasMeta && (
                <div className="flex flex-wrap items-center gap-x-4 gap-y-2 text-sm text-white/85">
                  {date && (
                    <span className="inline-flex items-center gap-2">
                      <Calendar className="size-4 shrink-0" aria-hidden />
                      {date}
                    </span>
                  )}
                  {location && (
                    <span className="inline-flex items-center gap-2">
                      <MapPin className="size-4 shrink-0" aria-hidden />
                      {location}
                    </span>
                  )}
                  {host && (
                    <span className="inline-flex items-center gap-2">
                      <Users className="size-4 shrink-0" aria-hidden />
                      {host}
                    </span>
                  )}
                </div>
              )}
              {children && <div className="ml-auto shrink-0">
                  <SectionErrorBoundary section="This part" size="inline">
                    {children}
                  </SectionErrorBoundary>
                </div>}
            </div>
          )}
        </div>
      </div>
    </header>
  )
}

export { MziziCoverWashHeader }
export type { MziziCoverWashHeaderProps }
