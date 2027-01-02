"use client"

// ── INFRASTRUCTURE HARNESS (auto-wired) ──
// Every brand component participates in observability, motion, a11y,
// and health monitoring via the harness. Zero manual config.
import { useMziziHarness } from "@/lib/harness"

import * as React from "react"
import { ArrowUpRight, ArrowDownLeft, Repeat, Eye, EyeOff } from "@/lib/icons"
import { requireCurrency } from "@/lib/money"
import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

interface MziziBalanceDisplayProps {
  /** Renders the skeleton branch this component already implements. */
  loading?: boolean
  /** Draws the failed or the not found version: the request for the balance went wrong. No amount is claimed then. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  balance: number
  /** The currency's code or unit, written after each amount. Or pass `country`: there is no default. */
  currency?: string
  /** The country the amount is priced in, as two letters ("ZW"), where it has no currency of its own. Not the reader's. */
  country?: string
  fiatEquivalent?: string
  onSend?: () => void
  onReceive?: () => void
  onSwap?: () => void
  className?: string
}

function MziziBalanceDisplay({ state: asked, onRetry, ...card }: MziziBalanceDisplayProps) {
  // While it is asked for again it is loading, whatever the last answer was.
  const state = card.loading ? undefined : asked
  return (
    <SectionErrorBoundary
      section="Your balance"
      level={3}
      state={state}
      onRetry={onRetry}
      resetKey={card}
      // The app's own class places it in its list, so the failed version keeps it.
      frame={
        <div data-slot="mzizi-balance-display" className={card.className} />
      }
    >
      <Balance {...card} />
    </SectionErrorBoundary>
  )
}

/** Drawn inside the boundary. */
function Balance({
  loading = false,
  balance,
  currency,
  country,
  fiatEquivalent,
  onSend,
  onReceive,
  onSwap,
  className,
}: Omit<MziziBalanceDisplayProps, "state" | "onRetry">) {
  const [hidden, setHidden] = React.useState(false)
  const { motion } = useMziziHarness("balance-display")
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
        data-slot="mzizi-balance-display"
        data-portal="https://mzizi.dev/components/mzizi-balance-display"
        data-loading
        role="status"
        aria-label="Balance"
        className={cn("animate-pulse space-y-2 rounded-[var(--radius-lg,14px)] bg-card p-4 shadow-soft", className)}
      >
        <div className="h-2.5 w-16 rounded bg-muted" />
        <div className="h-7 w-1/3 rounded bg-muted" />
        <div className="h-2.5 w-24 rounded bg-muted" />
      </div>
    )
  if (loading)
    return (
      <div
        data-slot="mzizi-balance-display"
        data-loading
        role="status"
        aria-label="Balance"
        className={cn("animate-pulse space-y-2 p-4", className)}
      >
        <div className="h-2.5 w-16 rounded bg-muted" />
        <div className="h-8 w-32 rounded bg-muted" />
        <div className="flex gap-2">
          <div className="h-2.5 w-12 rounded bg-muted" />
          <div className="h-2.5 w-8 rounded bg-muted" />
        </div>
      </div>
    )


  return (
    <div
      data-slot="mzizi-balance-display"
      style={animStyle}
      role="status"
      aria-label="Balance"
      className={cn(
        "rounded-[var(--radius-card,14px)] bg-card p-5 shadow-soft",
        className
      )}
    >
      <div className="flex items-center justify-between">
        <span className="text-xs font-medium text-muted-foreground">Total Balance</span>
        <button onClick={() => setHidden(!hidden)} className="p-1 text-muted-foreground">
          {hidden ? <EyeOff className="size-4" /> : <Eye className="size-4" />}
        </button>
      </div>
      <div className="mt-2">
        <span className="text-3xl font-bold text-foreground tabular-nums">
          {hidden ? "••••••" : balance.toLocaleString()}
        </span>
        <span className="ml-1.5 text-sm font-medium text-muted-foreground">
          {requireCurrency(currency, "mzizi-balance-display", "currency", country)}
        </span>
      </div>
      {fiatEquivalent && !hidden && (
        <div className="mt-1 text-sm text-muted-foreground">≈ {fiatEquivalent}</div>
      )}
      {/* Quick actions */}
      <div className="mt-5 flex gap-3">
        {[
          {
            label: "Send",
            icon: ArrowUpRight,
            action: onSend,
            color: "var(--primary)",
          },
          {
            label: "Receive",
            icon: ArrowDownLeft,
            action: onReceive,
            color: "var(--primary)",
          },
          { label: "Swap", icon: Repeat, action: onSwap, color: "var(--primary)" },
        ].map(
          (a) =>
            a.action && (
              <button
                key={a.label}
                onClick={a.action}
                className="flex min-h-[48px] flex-1 flex-col items-center gap-2 rounded-sm py-3 transition-colors hover:bg-foreground/6 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
              >
                <div
                  className="flex size-10 items-center justify-center rounded-full"
                  style={{ backgroundColor: `color-mix(in srgb, ${a.color} 12%, transparent)` }}
                >
                  <a.icon className="size-5" style={{ color: a.color }} />
                </div>
                <span className="text-xs font-medium text-muted-foreground">{a.label}</span>
              </button>
            )
        )}
      </div>
    </div>
  )
}

export { MziziBalanceDisplay }
export type { MziziBalanceDisplayProps }
