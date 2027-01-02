"use client"

import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { ShieldCheck } from "@/lib/icons"

/* ═══════════════════════════════════════════════════════════════
   NYUCHI TRUST GATE — Layer 4 Safety & Trust
   
   Trust score thresholds for platform features.
   ✅ HARNESS  ✅ TOKENS  ✅ ARIA  ✅ LOADING  ✅ MOTION
   ═══════════════════════════════════════════════════════════════ */

interface TrustAction {
  label: string
  description: string
  mineral: string
}

/*
 * Each action is a rung of the verification ladder, so its dot is that tier's colour: contact
 * (`--tier-otp`), government ID (`--tier-government`) and community (`--tier-community`). The
 * `--tier-*` roles are defined once in the N1 tokens (#543). The upgrade button is the primary
 * pair (`bg-primary text-primary-foreground`), as on the permission gate since #550: black text
 * on light-mode gold (a dark brown) was unreadable.
 */
const IMPROVEMENT_ACTIONS: TrustAction[] = [
  {
    label: "Complete your profile",
    description: "Add a photo, bio, and verify your phone number",
    mineral: "var(--assurance-otp)",
  },
  {
    label: "Verify your identity",
    description: "Upload a government ID for higher trust",
    mineral: "var(--assurance-government)",
  },
  {
    label: "Engage with the community",
    description: "Post, comment, and help others to build trust",
    mineral: "var(--attestation-community)",
  },
]

interface MziziTrustGateProps {
  children: React.ReactNode
  requiredScore: number
  userScore: number
  featureName?: string
  fallback?: React.ReactNode
  onImprove?: () => void
  loading?: boolean
  /** Draws the failed or the not found version: the check could not be made. */
  state?: "failed" | "missing"
  /** Makes the check again. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}

export function MziziTrustGate({
  children,
  requiredScore,
  userScore,
  featureName = "this feature",
  fallback,
  onImprove,
  loading = false,
  state,
  onRetry,
  className,
}: MziziTrustGateProps) {
  const { log, motion } = useMziziHarness("trust-gate")
  const animStyle = React.useMemo(
    () =>
      motion.prefersReduced
        ? {}
        : {
            animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both`,
          },
    [motion]
  )

  const hasAccess = userScore >= requiredScore
  const percent = Math.min(100, Math.round((userScore / Math.max(requiredScore, 0.01)) * 100))

  React.useEffect(() => {
    if (!state && !hasAccess) log.info("blocked: the score is under the one required")
  }, [state, hasAccess, log])

  if (loading)
    return (
      <div
        data-slot="mzizi-trust-gate"
        data-portal="https://mzizi.dev/components/mzizi-trust-gate"
        data-loading
        role="status"
        className={cn("h-40 animate-pulse rounded-[var(--radius-lg,14px)] bg-muted", className)}
      />
    )

  // A check that failed lets nobody through: what it guards is not drawn.
  if (state)
    return (
      <div data-slot="mzizi-trust-gate" className={className}>
        <SectionErrorBoundary
          section="The trust check"
          message="This part stays closed until the check is done."
          level={3}
          state={state}
          onRetry={onRetry}
        />
      </div>
    )
  if (hasAccess) return <SectionErrorBoundary section="This part">{children}</SectionErrorBoundary>
  if (fallback) return <>{fallback}</>

  return (
    <div
      data-slot="mzizi-trust-gate"
      role="alert"
      aria-live="polite"
      style={animStyle}
      className={cn(
        "flex flex-col gap-4 rounded-[var(--radius-lg,14px)] bg-card p-6 shadow-soft",
        className
      )}
    >
      <div className="flex items-center gap-3">
        <div className="flex size-12 items-center justify-center rounded-full bg-tier-government/15">
          <ShieldCheck size={24} color="var(--assurance-government)" />
        </div>
        <div>
          <p
            className="text-base font-semibold text-foreground"
            style={{ fontFamily: "var(--font-serif)" }}
          >
            Trust Score Required
          </p>
          <p className="text-sm text-muted-foreground">
            {featureName} requires a trust score of {requiredScore.toFixed(1)}
          </p>
        </div>
      </div>

      {/* Progress bar */}
      <div>
        <div className="mb-1 flex justify-between text-xs text-muted-foreground">
          <span>
            Your score: <strong className="text-foreground">{userScore.toFixed(2)}</strong>
          </span>
          <span>Required: {requiredScore.toFixed(1)}</span>
        </div>
        <div className="h-2 overflow-hidden rounded-full bg-muted">
          <div
            className="h-full rounded-full bg-tier-government transition-all duration-500"
            style={{ width: `${percent}%` }}
          />
        </div>
      </div>

      {/* Improvement actions */}
      <div className="space-y-2">
        <p className="text-xs font-medium tracking-wider text-muted-foreground uppercase">
          How to improve
        </p>
        {IMPROVEMENT_ACTIONS.map((a, i) => (
          <div key={i} className="flex items-start gap-2 text-sm">
            <div
              className="mt-0.5 size-1.5 shrink-0 rounded-full"
              style={{ backgroundColor: a.mineral }}
            />
            <div>
              <strong className="text-foreground">{a.label}</strong>
              <span className="text-muted-foreground"> — {a.description}</span>
            </div>
          </div>
        ))}
      </div>

      {onImprove && (
        <button
          onClick={onImprove}
          className="min-h-[48px] self-start rounded-full bg-primary px-6 text-sm font-medium text-primary-foreground transition-colors hover:opacity-90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
        >
          Improve Trust Score
        </button>
      )}
    </div>
  )
}

export type { MziziTrustGateProps }
