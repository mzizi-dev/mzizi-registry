"use client"

// ── INFRASTRUCTURE HARNESS (auto-wired) ──
// Every brand component participates in observability, motion, a11y,
// and health monitoring via the harness. Zero manual config.
import { useMziziHarness } from "@/lib/harness"

import * as React from "react"
import { Award, Calendar, Building2, Shield, Check, X, Clock, AlertTriangle } from "@/lib/icons"
import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

type CredentialStatus = "active" | "expired" | "revoked" | "suspended" | "pending"

const statusConfig: Record<
  CredentialStatus,
  { label: string; color: string; icon: React.ComponentType<React.SVGProps<SVGSVGElement>> }
> = {
  active: { label: "Active", color: "var(--status-success)", icon: Check },
  expired: { label: "Expired", color: "var(--status-warning)", icon: Clock },
  revoked: { label: "Revoked", color: "var(--destructive)", icon: X },
  suspended: { label: "Suspended", color: "var(--destructive)", icon: AlertTriangle },
  pending: { label: "Pending", color: "var(--status-info)", icon: Clock },
}

interface MziziCredentialCardProps {
  loading?: boolean
  /** Draws the failed or the not found version: the request for the credential went wrong. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  name: string
  issuingBody: string
  credentialType?: string
  status?: CredentialStatus
  issuedDate?: string
  expiryDate?: string
  licenseNumber?: string
  verifiedByPlatform?: boolean
  onClick?: () => void
  className?: string
}

function MziziCredentialCard({ state: asked, onRetry, ...card }: MziziCredentialCardProps) {
  // While it is asked for again it is loading, whatever the last answer was.
  const state = card.loading ? undefined : asked
  const held = (
    <SectionErrorBoundary
      section={card.name || "This credential"}
      level={3}
      state={state}
      onRetry={onRetry}
      resetKey={card.status}
    >
      <Credential {...card} />
    </SectionErrorBoundary>
  )
  // The app's own class places it in its list, so the failed version keeps it.
  return state ? (
    <div data-slot="mzizi-credential-card" role="article" className={card.className}>
      {held}
    </div>
  ) : (
    held
  )
}

/** Drawn inside the boundary. */
function Credential({
  loading = false,
  name,
  issuingBody,
  credentialType,
  status = "active",
  issuedDate,
  expiryDate,
  licenseNumber,
  verifiedByPlatform,
  onClick,
  className,
}: Omit<MziziCredentialCardProps, "state" | "onRetry">) {
  const { motion } = useMziziHarness("credential-card")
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
        data-slot="mzizi-credential-card"
        data-portal="https://mzizi.dev/components/mzizi-credential-card"
        data-loading
        role="article"
        className="animate-pulse space-y-3 rounded-[var(--radius-lg,14px)] bg-card p-4 shadow-soft"
      >
        <div className="flex items-center gap-3">
          <div className="size-10 rounded-full bg-muted" />
          <div className="flex-1 space-y-2">
            <div className="h-3.5 w-1/2 rounded bg-muted" />
            <div className="h-2.5 w-1/3 rounded bg-muted" />
          </div>
        </div>
        <div className="h-2 rounded-full bg-muted" />
      </div>
    )

  const sc = statusConfig[status]
  const StatusIcon = sc.icon

  return (
    <div
      data-slot="mzizi-credential-card"
      style={animStyle}
      role="article"
      tabIndex={0}
      data-status={status}
      onClick={onClick}
      className={cn(
        "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
        "rounded-[var(--radius-card,14px)] bg-card p-4 shadow-soft transition-shadow",
        onClick && "cursor-pointer hover:ring-1 hover:ring-border",
        className
      )}
    >
      <div className="flex items-start gap-3">
        <div className="flex size-control-sm shrink-0 items-center justify-center rounded-sm bg-status-premium/10">
          <Award className="size-6 text-status-premium-text" />
        </div>
        <div className="min-w-0 flex-1">
          <div className="flex items-start justify-between gap-2">
            <div>
              <h4 className="text-sm font-semibold text-foreground">{name}</h4>
              {credentialType && (
                <span className="text-sm font-medium tracking-wider text-muted-foreground uppercase">
                  {credentialType}
                </span>
              )}
            </div>
            <span
              className="flex shrink-0 items-center gap-2 rounded-full px-2 py-0.5 text-sm font-semibold"
              style={{
                backgroundColor: `color-mix(in srgb, ${sc.color} 15%, transparent)`,
                color: sc.color,
              }}
            >
              <StatusIcon className="size-3" strokeWidth={2.5} />
              {sc.label}
            </span>
          </div>
          <div className="mt-2 flex flex-col gap-2 text-xs text-muted-foreground">
            <span className="flex items-center gap-2">
              <Building2 className="size-3" />
              {issuingBody}
            </span>
            {licenseNumber && (
              <span className="font-mono text-sm">License: {licenseNumber}</span>
            )}
            <div className="flex items-center gap-3">
              {issuedDate && (
                <span className="flex items-center gap-2">
                  <Calendar className="size-3" />
                  Issued: {issuedDate}
                </span>
              )}
              {expiryDate && <span>Expires: {expiryDate}</span>}
            </div>
          </div>
          {verifiedByPlatform && (
            <div className="mt-2 flex items-center gap-2 text-sm font-medium text-status-premium-text">
              <Shield className="size-3" />
              Platform Verified
            </div>
          )}
        </div>
      </div>
    </div>
  )
}

export { MziziCredentialCard }
export type { MziziCredentialCardProps, CredentialStatus }
