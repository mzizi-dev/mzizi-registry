"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { Lock } from "@/lib/icons"

type CryptoLevel = "quantum-safe" | "classical" | "weak" | "none" | "checking"

interface MziziCryptoGateProps {
  children: React.ReactNode
  currentLevel: CryptoLevel
  requiredLevel?: CryptoLevel
  algorithmInfo?: { classical?: string; pqc?: string }
  onUpgrade?: () => void
  fallback?: React.ReactNode
  loading?: boolean
  /** Draws the failed or the not found version: the check could not be made. */
  state?: "failed" | "missing"
  /** Makes the check again. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}

const LEVEL_ORDER: Record<CryptoLevel, number> = {
  none: 0,
  weak: 1,
  classical: 2,
  "quantum-safe": 3,
  checking: -1,
}
const LEVEL_CONFIG: Record<CryptoLevel, { color: string; label: string; desc: string }> = {
  "quantum-safe": {
    color: "var(--status-success)",
    label: "Quantum Safe",
    desc: "Dual-signature: CRYSTALS-Dilithium + ECDSA",
  },
  classical: {
    color: "var(--status-info)",
    label: "Standard Security",
    desc: "Classical ECDSA signatures — secure today",
  },
  weak: {
    color: "var(--status-warning)",
    label: "Reduced Security",
    desc: "Weak or deprecated algorithm detected",
  },
  none: {
    color: "var(--destructive)",
    label: "No Cryptographic Verification",
    desc: "Unsigned or unverified content",
  },
  checking: {
    color: "var(--color-muted-foreground)",
    label: "Verifying...",
    desc: "Checking cryptographic signatures",
  },
}

export function MziziCryptoGate({
  children,
  currentLevel,
  requiredLevel = "classical",
  algorithmInfo,
  onUpgrade,
  fallback,
  loading = false,
  state,
  onRetry,
  className,
}: MziziCryptoGateProps) {
  const { motion } = useMziziHarness("crypto-gate")
  const animStyle = React.useMemo(
    () =>
      motion.prefersReduced
        ? {}
        : {
            animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both`,
          },
    [motion]
  )

  if (loading || currentLevel === "checking")
    return (
      <div
        data-slot="mzizi-crypto-gate"
        data-portal="https://mzizi.dev/components/mzizi-crypto-gate"
        data-loading
        role="status"
        className={cn("h-28 animate-pulse rounded-[var(--radius-lg,14px)] bg-muted", className)}
      />
    )

  // A check that failed lets nobody through: what it guards is not drawn.
  if (state)
    return (
      <div data-slot="mzizi-crypto-gate" className={className}>
        <SectionErrorBoundary
          section="The security check"
          message="This part stays closed until the check is done."
          level={3}
          state={state}
          onRetry={onRetry}
        />
      </div>
    )
  if (LEVEL_ORDER[currentLevel] >= LEVEL_ORDER[requiredLevel]) {
    return <SectionErrorBoundary section="This part">{children}</SectionErrorBoundary>
  }
  if (fallback) return <>{fallback}</>

  const config = LEVEL_CONFIG[currentLevel]
  const required = LEVEL_CONFIG[requiredLevel]
  return (
    <div
      data-slot="mzizi-crypto-gate"
      role="alert"
      aria-live="polite"
      style={animStyle}
      className={cn(
        "flex flex-col items-center gap-4 rounded-[var(--radius-lg,14px)] bg-card p-6 text-center shadow-soft",
        className
      )}
    >
      <div
        className="flex size-14 items-center justify-center rounded-full"
        style={{ backgroundColor: `color-mix(in srgb, ${config.color} 15%, transparent)` }}
      >
        <Lock size={28} color={config.color} />
      </div>
      <div>
        <p
          className="text-base font-semibold text-foreground"
          style={{ fontFamily: "var(--font-serif)" }}
        >
          Security Level Insufficient
        </p>
        <p className="mt-1 text-sm" style={{ color: config.color }}>
          Current: {config.label}
        </p>
        <p className="mt-0.5 text-sm text-muted-foreground">
          Required: <strong style={{ color: required.color }}>{required.label}</strong>
        </p>
        {algorithmInfo?.classical && (
          <p className="mt-1 text-xs text-muted-foreground">Classical: {algorithmInfo.classical}</p>
        )}
        {algorithmInfo?.pqc && (
          <p className="text-xs text-muted-foreground">PQC: {algorithmInfo.pqc}</p>
        )}
      </div>
      {onUpgrade && (
        <button
          onClick={onUpgrade}
          className="min-h-[48px] rounded-full bg-secondary px-6 text-sm font-medium text-foreground transition-colors hover:bg-secondary/80 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
        >
          Upgrade Security
        </button>
      )}
    </div>
  )
}
export type { CryptoLevel, MziziCryptoGateProps }
