"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { Clock } from "@/lib/icons"

interface MziziRateGateProps {
  children: React.ReactNode
  isLimited: boolean
  cooldownSeconds?: number
  remainingAttempts?: number
  maxAttempts?: number
  onCooldownEnd?: () => void
  loading?: boolean
  /** Draws the failed or the not found version: the check could not be made. */
  state?: "failed" | "missing"
  /** Makes the check again. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}

export function MziziRateGate({
  children,
  isLimited,
  cooldownSeconds = 60,
  remainingAttempts,
  maxAttempts,
  onCooldownEnd,
  loading = false,
  state,
  onRetry,
  className,
}: MziziRateGateProps) {
  const { log, motion } = useMziziHarness("rate-gate")
  const animStyle = React.useMemo(
    () =>
      motion.prefersReduced
        ? {}
        : {
            animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both`,
          },
    [motion]
  )
  const [remaining, setRemaining] = React.useState(cooldownSeconds)

  React.useEffect(() => {
    if (!isLimited) {
      setRemaining(cooldownSeconds)
      return
    }
    log.info(`rate_limited: cooldown=${cooldownSeconds}s`)
    setRemaining(cooldownSeconds)
    const interval = setInterval(() => {
      setRemaining((r) => {
        if (r <= 1) {
          clearInterval(interval)
          onCooldownEnd?.()
          return 0
        }
        return r - 1
      })
    }, 1000)
    return () => clearInterval(interval)
  }, [isLimited, cooldownSeconds, onCooldownEnd, log])

  if (loading)
    return (
      <div
        data-slot="mzizi-rate-gate"
        data-portal="https://mzizi.dev/components/mzizi-rate-gate"
        data-loading
        role="status"
        className={cn("h-24 animate-pulse rounded-[var(--radius-lg,14px)] bg-muted", className)}
      />
    )

  // A check that failed lets nobody through: what it guards is not drawn.
  if (state)
    return (
      <div data-slot="mzizi-rate-gate" className={className}>
        <SectionErrorBoundary
          section="The check on how often this is used"
          message="This part stays closed until the check is done."
          level={3}
          state={state}
          onRetry={onRetry}
        />
      </div>
    )
  if (!isLimited) return <SectionErrorBoundary section="This part">{children}</SectionErrorBoundary>

  const minutes = Math.floor(remaining / 60)
  const seconds = remaining % 60

  return (
    <div
      data-slot="mzizi-rate-gate"
      role="alert"
      aria-live="polite"
      style={animStyle}
      className={cn(
        "flex items-center gap-4 rounded-[var(--radius-lg,14px)] bg-card p-4 shadow-soft",
        className
      )}
    >
      <div className="flex size-12 shrink-0 items-center justify-center rounded-full bg-status-warning/15">
        <Clock size={24} color="var(--status-warning)" />
      </div>
      <div className="min-w-0 flex-1">
        <p className="text-sm font-medium text-foreground">Too many attempts</p>
        <p className="text-xs text-muted-foreground">
          Try again in{" "}
          <strong className="font-mono text-foreground">
            {minutes > 0 ? `${minutes}m ` : ""}
            {seconds.toString().padStart(2, "0")}s
          </strong>
        </p>
        {remainingAttempts != null && maxAttempts != null && (
          <div className="mt-1.5 h-1 overflow-hidden rounded-full bg-muted">
            <div
              className="h-full rounded-full bg-status-warning transition-all"
              style={{ width: `${(remainingAttempts / maxAttempts) * 100}%` }}
            />
          </div>
        )}
      </div>
    </div>
  )
}
export type { MziziRateGateProps }
