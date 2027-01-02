"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import {
  Ban,
  CircleAlert,
  CircleCheck,
  Clock,
  FileText,
  RefreshCw,
  type LucideIcon,
} from "@/lib/icons"

type DIDStatus = "verified" | "locally-verified" | "expired" | "revoked" | "missing" | "checking"

interface VerifiableCredential {
  type: string
  issuer: string
  issuanceDate: string
  expirationDate?: string
  status: DIDStatus
}

interface MziziDIDGateProps {
  children: React.ReactNode
  credential: VerifiableCredential | null
  requiredType?: string
  onVerify?: () => void
  fallback?: React.ReactNode
  loading?: boolean
  /** Draws the failed or the not found version: the check could not be made. */
  state?: "failed" | "missing"
  /** Makes the check again. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}

const STATUS_CONFIG: Record<DIDStatus, { color: string; label: string; icon: LucideIcon }> = {
  verified: {
    color: "var(--status-success)",
    label: "Verified",
    icon: CircleCheck,
  },
  "locally-verified": {
    color: "var(--status-warning)",
    label: "Locally Verified — awaiting server confirmation",
    icon: Clock,
  },
  expired: {
    color: "var(--status-warning)",
    label: "Credential Expired",
    icon: CircleAlert,
  },
  revoked: {
    color: "var(--destructive)",
    label: "Credential Revoked",
    icon: Ban,
  },
  missing: {
    color: "var(--muted-foreground)",
    label: "No Credential Found",
    icon: FileText,
  },
  checking: {
    color: "var(--status-info)",
    label: "Checking credential...",
    icon: RefreshCw,
  },
}

export function MziziDIDGate({
  children,
  credential,
  requiredType,
  onVerify,
  fallback,
  loading = false,
  state,
  onRetry,
  className,
}: MziziDIDGateProps) {
  const { motion } = useMziziHarness("did-gate")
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
        data-slot="mzizi-did-gate"
        data-portal="https://mzizi.dev/components/mzizi-did-gate"
        data-loading
        role="status"
        className={cn("h-36 animate-pulse rounded-[var(--radius-lg,14px)] bg-muted", className)}
      />
    )

  // A check that failed lets nobody through: what it guards is not drawn.
  if (state)
    return (
      <div data-slot="mzizi-did-gate" className={className}>
        <SectionErrorBoundary
          section="The credential check"
          message="This part stays closed until the check is done."
          level={3}
          state={state}
          onRetry={onRetry}
        />
      </div>
    )

  const status = credential?.status ?? "missing"
  const isAccessible = status === "verified" || status === "locally-verified"
  const typeMatch = !requiredType || credential?.type === requiredType

  if (isAccessible && typeMatch) return <SectionErrorBoundary section="This part">{children}</SectionErrorBoundary>
  if (fallback) return <>{fallback}</>

  const config = STATUS_CONFIG[status]
  return (
    <div
      data-slot="mzizi-did-gate"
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
        <config.icon
          className={status === "checking" ? "animate-spin" : ""}
          size={28}
          color={config.color}
        />
      </div>
      <div>
        <p
          className="text-base font-semibold text-foreground"
          style={{ fontFamily: "var(--font-serif)" }}
        >
          Digital Credential Required
        </p>
        <p className="mt-1 text-sm" style={{ color: config.color }}>
          {config.label}
        </p>
        {requiredType && (
          <p className="mt-1 text-xs text-muted-foreground">Required: {requiredType}</p>
        )}
        {credential?.issuer && (
          <p className="mt-1 text-xs text-muted-foreground">Issuer: {credential.issuer}</p>
        )}
      </div>
      {onVerify && status !== "checking" && (
        <button
          onClick={onVerify}
          className="min-h-[48px] rounded-full bg-secondary px-6 text-sm font-medium text-foreground transition-colors hover:bg-secondary/80 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
        >
          {status === "missing"
            ? "Get Credential"
            : status === "expired"
              ? "Renew Credential"
              : "Verify Again"}
        </button>
      )}
    </div>
  )
}
export type { DIDStatus, VerifiableCredential, MziziDIDGateProps }
