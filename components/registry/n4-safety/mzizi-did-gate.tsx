"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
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
  className?: string
}

const STATUS_CONFIG: Record<DIDStatus, { color: string; label: string; icon: LucideIcon }> = {
  verified: {
    color: "var(--status-success, #22C55E)",
    label: "Verified",
    icon: CircleCheck,
  },
  "locally-verified": {
    color: "var(--status-warning, #F59E0B)",
    label: "Locally Verified — awaiting server confirmation",
    icon: Clock,
  },
  expired: {
    color: "var(--status-warning, #F59E0B)",
    label: "Credential Expired",
    icon: CircleAlert,
  },
  revoked: {
    color: "var(--status-error, #EF4444)",
    label: "Credential Revoked",
    icon: Ban,
  },
  missing: {
    color: "var(--color-muted-foreground, #6B6B66)",
    label: "No Credential Found",
    icon: FileText,
  },
  checking: {
    color: "var(--status-info, #3B82F6)",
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
        className="h-36 animate-pulse rounded-[var(--radius-lg,14px)] bg-muted"
      />
    )

  const status = credential?.status ?? "missing"
  const isAccessible = status === "verified" || status === "locally-verified"
  const typeMatch = !requiredType || credential?.type === requiredType

  if (isAccessible && typeMatch) return <>{children}</>
  if (fallback) return <>{fallback}</>

  const config = STATUS_CONFIG[status]
  return (
    <div
      data-slot="mzizi-did-gate"
      role="alert"
      aria-live="polite"
      style={animStyle}
      className={cn(
        "flex flex-col items-center gap-4 rounded-[var(--radius-lg,14px)] bg-card p-6 text-center ring-1 ring-border",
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
          className="min-h-[48px] rounded-full bg-secondary px-6 text-sm font-medium text-foreground transition-colors hover:bg-secondary/80 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--color-primary,#00B0FF)]"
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
