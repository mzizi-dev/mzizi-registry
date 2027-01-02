"use client"

// ── INFRASTRUCTURE HARNESS (auto-wired) ──
// Every brand component participates in observability, motion, a11y,
// and health monitoring via the harness. Zero manual config.
import { useMziziHarness } from "@/lib/harness"

import * as React from "react"
import { cn } from "@/lib/utils"
import { Shield, Activity, Star, TrendingUp } from "@/lib/icons"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   MUKOKO PROFILE BLOCK — Brand Identity Component
   
   The profile header is the ONE place where all three trust
   axes are shown in full detail (not just as compact badges):
   
   1. VERIFIED BADGE — Mineral-colored tier icon next to name
   2. STATUS PILL — Platform lifecycle indicator
   3. TRUST SCORE — Visual meter showing composite score
   
   Everywhere else in the app, trust is communicated through
   the compact verified badge only. But on the profile, users
   can see the full picture: why their trust score is what it
   is, what tier they are, and what their platform status is.
   
   Design identity markers:
   - Centered layout (always)
   - Avatar with initials fallback in brand accent
   - Name in Noto Serif with inline verified badge
   - Three trust indicators below the name
   - Stats row at the bottom
   ═══════════════════════════════════════════════════════════════ */

/* ── Type imports from mzizi-verified-badge ──────────────── */
type VerificationTier = "unverified" | "community" | "otp" | "government" | "licensed"
type PlatformStatus =
  | "pre_verification"
  | "living"
  | "liveness_pending"
  | "suspended"
  | "presumed_ancestral"
  | "verified_ancestral"

/* ── Tier display config (mirrors mzizi-verified-badge) ──── */
const TIER_DISPLAY: Record<
  VerificationTier,
  { label: string; mineral: string | null; fg: string; bg: string; icon: string }
> = {
  unverified: {
    label: "Unverified",
    mineral: null,
    fg: "var(--assurance-none)",
    bg: "color-mix(in oklab,var(--assurance-none) 15%,transparent)",
    icon: "circle",
  },
  community: {
    label: "Community Verified",
    mineral: "Terracotta",
    fg: "var(--attestation-community)",
    bg: "color-mix(in oklab,var(--attestation-community) 15%,transparent)",
    icon: "users",
  },
  otp: {
    label: "Contact Verified",
    mineral: "Cobalt",
    fg: "var(--assurance-otp)",
    bg: "color-mix(in oklab,var(--assurance-otp) 15%,transparent)",
    icon: "phone",
  },
  government: {
    label: "Government Verified",
    mineral: "Gold",
    fg: "var(--assurance-government)",
    bg: "color-mix(in oklab,var(--assurance-government) 15%,transparent)",
    icon: "shield-check",
  },
  licensed: {
    label: "Licensed Professional",
    mineral: "Tanzanite",
    fg: "var(--assurance-licensed)",
    bg: "color-mix(in oklab,var(--assurance-licensed) 15%,transparent)",
    icon: "award",
  },
}

/* ── Status display config ───────────────────────────────── */
const STATUS_DISPLAY: Record<PlatformStatus, { label: string; color: string; bg: string }> = {
  pre_verification: {
    label: "New",
    color: "var(--status-neutral)",
    bg: "color-mix(in oklab, var(--status-neutral) 12%, transparent)",
  },
  living: { label: "Active", color: "var(--status-success)", bg: "color-mix(in oklab, var(--status-success) 12%, transparent)" },
  liveness_pending: {
    label: "Pending",
    color: "var(--status-warning)",
    bg: "color-mix(in oklab, var(--status-warning) 12%, transparent)",
  },
  suspended: {
    label: "Suspended",
    color: "var(--destructive)",
    bg: "color-mix(in oklab, var(--destructive) 12%, transparent)",
  },
  presumed_ancestral: {
    label: "Memorial",
    color: "var(--color-tanzanite)",
    bg: "color-mix(in oklab, var(--color-tanzanite) 12%, transparent)",
  },
  verified_ancestral: {
    label: "Ancestral",
    color: "var(--color-tanzanite)",
    bg: "color-mix(in oklab, var(--color-tanzanite) 12%, transparent)",
  },
}

interface ProfileStat {
  value: string | number
  label: string
}

interface MziziProfileBlockProps {
  loading?: boolean
  /** Draws the failed or the not found version: the request for the profile went wrong. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  name: string
  subtitle?: string
  avatar?: string
  avatarSize?: number
  accentColor?: string
  /** Verification tier — controls the badge next to the name */
  verificationTier?: VerificationTier
  /** Platform status — shown as a status pill */
  platformStatus?: PlatformStatus
  /** Trust score (0.000 - 1.000) — shown as a visual meter */
  trustScore?: number
  /** Ubuntu points — shown alongside trust score */
  ubuntuPoints?: number
  stats?: ProfileStat[]
  actions?: React.ReactNode
  /** Render custom verified badge (if using the actual component) */
  verifiedBadge?: React.ReactNode
  className?: string
}

export function MziziProfileBlock({ state: asked, onRetry, ...card }: MziziProfileBlockProps) {
  // While it is asked for again it is loading, whatever the last answer was.
  const state = card.loading ? undefined : asked
  const held = (
    <SectionErrorBoundary
      section={card.name || "This profile"}
      level={3}
      state={state}
      onRetry={onRetry}
      resetKey={card.name}
    >
      <Profile {...card} />
    </SectionErrorBoundary>
  )
  // The app's own class places it in its list, so the failed version keeps it.
  return state ? (
    <div data-slot="mzizi-profile-block" role="region" aria-label="Profile" className={card.className}>
      {held}
    </div>
  ) : (
    held
  )
}

/** Drawn inside the boundary. */
function Profile({
  loading = false,
  name,
  subtitle,
  avatar,
  avatarSize = 80,
  accentColor = "var(--primary)",
  verificationTier = "unverified",
  platformStatus = "pre_verification",
  trustScore,
  ubuntuPoints,
  stats,
  actions,
  verifiedBadge,
  className,
}: Omit<MziziProfileBlockProps, "state" | "onRetry">) {
  const { motion } = useMziziHarness("profile-block")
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
        data-slot="mzizi-profile-block"
        data-portal="https://mzizi.dev/components/mzizi-profile-block"
        data-loading
        role="region"
        aria-label="Profile"
        className="flex animate-pulse flex-col items-center gap-3 p-4"
      >
        <div className="size-16 rounded-full bg-muted" />
        <div className="h-4 w-24 rounded bg-muted" />
        <div className="h-2.5 w-16 rounded bg-muted" />
        <div className="mt-2 flex gap-6">
          {Array.from({ length: 3 }).map((_, i) => (
            <div key={i} className="space-y-2 text-center">
              <div className="mx-auto h-4 w-8 rounded bg-muted" />
              <div className="h-2 w-10 rounded bg-muted" />
            </div>
          ))}
        </div>
      </div>
    )

  const initials = name
    .split(" ")
    .map((n) => n[0])
    .join("")
    .slice(0, 2)
    .toUpperCase()

  const tierConfig = TIER_DISPLAY[verificationTier]
  const statusConfig = STATUS_DISPLAY[platformStatus]
  const showTrustIndicators = verificationTier !== "unverified" || trustScore != null

  /* Trust score percentage for the meter */
  const trustPercent = trustScore != null ? Math.round(trustScore * 100) : 0
  /* Trust score color based on value */
  const trustColor =
    trustScore != null
      ? trustScore >= 0.4
        ? "var(--status-success)" /* Green — strong trust */
        : trustScore >= 0.2
          ? "var(--status-warning)" /* Amber — growing trust */
          : "var(--destructive)" /* Red — low trust */
      : "var(--status-neutral)"

  return (
    <div
      data-slot="mzizi-profile-block"
      style={animStyle}
      role="region"
      aria-label="Profile"
      className={cn("flex flex-col items-center px-5 py-3", className)}
    >
      {/* Avatar */}
      <div
        className="flex items-center justify-center overflow-hidden rounded-full"
        style={{
          width: avatarSize,
          height: avatarSize,
          backgroundColor: avatar ? undefined : accentColor,
        }}
      >
        {avatar ? (
          <img src={avatar} alt={name} className="size-full object-cover" />
        ) : (
          <span className="font-bold text-background" style={{ fontSize: avatarSize * 0.35 }}>
            {initials}
          </span>
        )}
      </div>

      {/* Name + inline verified badge */}
      <div className="mt-3.5 flex items-center gap-2">
        <h2 className="font-serif text-xl font-bold text-foreground">{name}</h2>
        {/* Render custom badge component if provided, otherwise show built-in */}
        {verifiedBadge
          ? verifiedBadge
          : verificationTier !== "unverified" && (
              <span
                className="inline-flex size-[18px] items-center justify-center rounded-full"
                style={{ backgroundColor: tierConfig.bg }}
                title={tierConfig.label}
              >
                <Shield className="size-3" style={{ color: tierConfig.fg }} strokeWidth={2.5} />
              </span>
            )}
      </div>

      {/* Subtitle */}
      {subtitle && <p className="mt-1 text-sm text-muted-foreground">{subtitle}</p>}

      {/* ═══ TRUST INDICATORS (profile-only expanded view) ═══ */}
      {showTrustIndicators && (
        <div className="mt-4 flex w-full max-w-xs flex-col gap-3">
          {/* Row 1: Verification tier + Status pill */}
          <div className="flex items-center justify-center gap-3">
            {/* Verification tier pill */}
            <span
              className="inline-flex items-center gap-2 rounded-full px-2.5 py-1 text-sm font-semibold"
              style={{ backgroundColor: tierConfig.bg, color: tierConfig.fg }}
            >
              <Shield className="size-3" strokeWidth={2.5} />
              {tierConfig.label}
            </span>
            {/* Status pill */}
            <span
              className="inline-flex items-center gap-2 rounded-full px-2.5 py-1 text-sm font-semibold"
              style={{ backgroundColor: statusConfig.bg, color: statusConfig.color }}
            >
              <Activity className="size-3" strokeWidth={2.5} />
              {statusConfig.label}
            </span>
          </div>

          {/* Row 2: Trust score meter */}
          {trustScore != null && (
            <div className="flex flex-col items-center gap-2">
              <div className="flex w-full items-center justify-between text-sm">
                <span className="flex items-center gap-2 font-medium text-muted-foreground">
                  <TrendingUp className="size-3" />
                  Trust Score
                </span>
                <span className="font-bold" style={{ color: trustColor }}>
                  {trustScore.toFixed(3)}
                </span>
              </div>
              {/* Visual meter bar */}
              <div className="h-1.5 w-full overflow-hidden rounded-full bg-foreground/10">
                <div
                  className="h-full rounded-full transition-all duration-500"
                  style={{
                    width: `${trustPercent}%`,
                    backgroundColor: trustColor,
                  }}
                />
              </div>
              {/* Ubuntu points */}
              {ubuntuPoints != null && (
                <span className="flex items-center gap-2 text-sm text-muted-foreground">
                  <Star
                    className="size-2.5"
                    style={{ color: "var(--color-gold)" }}
                  />
                  {ubuntuPoints.toLocaleString()} Ubuntu Points
                </span>
              )}
            </div>
          )}
        </div>
      )}

      {/* Stats row */}
      {stats && stats.length > 0 && (
        <div className="mt-5 flex items-center gap-8">
          {stats.map((stat) => (
            <div key={stat.label} className="text-center">
              <div className="text-xl font-bold text-foreground">{stat.value}</div>
              <div className="text-xs text-muted-foreground">{stat.label}</div>
            </div>
          ))}
        </div>
      )}

      {/* Actions slot */}
      {actions && <div className="mt-5 flex items-center gap-3">{actions}</div>}
    </div>
  )
}

export type { MziziProfileBlockProps, ProfileStat, VerificationTier, PlatformStatus }
