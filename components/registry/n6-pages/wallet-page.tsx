"use client"
import * as React from "react"
import { requireCurrency } from "@/lib/money"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { PageErrorBoundary, SectionErrorBoundary } from "@/components/ui/section-error-boundary"

interface WalletPageProps {
  balance?: { amount: number; currency?: string; change?: number }
  /** The country the amounts are priced in, as two letters ("ZW"), where they have no currency of their own. Not the reader's. */
  country?: string
  /** `value` is in `valueCurrency`, or in the balance's currency when it has none of its own. */
  tokens?: { symbol: string; balance: number; value?: number; valueCurrency?: string }[]
  actions?: { label: string; icon: React.ReactNode; onClick: () => void }[]
  children?: React.ReactNode
  loading?: boolean
  /** Draws the failed or the not found version: the request for the wallet went wrong. No amount is claimed then. */
  state?: "failed" | "missing"
  /** Asks for the wallet again. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}

export function WalletPage({
  balance,
  country,
  tokens,
  actions,
  children,
  loading = false,
  state,
  onRetry,
  className,
}: WalletPageProps) {
  const { motion } = useMziziHarness("wallet-page")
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
      <main
        data-slot="wallet-page"
        data-portal="https://mzizi.dev/components/wallet-page"
        data-loading
        role="main"
        className={cn("animate-pulse space-y-4 p-4", className)}
      >
        <div className="h-32 rounded-[var(--radius-xl,17px)] bg-muted" />
        <div className="flex gap-3">
          {[1, 2, 3, 4].map((i) => (
            <div key={i} className="h-16 flex-1 rounded-[var(--radius-lg,14px)] bg-muted" />
          ))}
        </div>
        <div className="h-64 rounded-[var(--radius-lg,14px)] bg-muted" />
      </main>
    )

  return (
    <main
      data-slot="wallet-page"
      role="main"
      style={animStyle}
      className={cn("flex flex-col gap-4 p-4", className)}
    >
      {/* Balance card */}
      {state && <SectionErrorBoundary section="Your wallet" state={state} onRetry={onRetry} />}
      {balance && !state && (
        <section
          aria-label="Balance"
          className="rounded-[var(--radius-xl,17px)] bg-primary p-6 text-primary-foreground"
        >
          <p className="text-sm opacity-80">Total Balance</p>
          <p className="mt-1 text-3xl font-bold">
            {new Intl.NumberFormat(undefined, {
              style: "currency",
              currency: requireCurrency(balance.currency, "wallet-page", "balance.currency", country),
            }).format(balance.amount)}
          </p>
          {balance.change != null && (
            <p
              /* The sign says which way it went: a status colour can't be read on every brand's fill. */
              className="mt-1 text-sm"
            >
              {balance.change >= 0 ? "+" : ""}
              {balance.change.toFixed(2)}%
            </p>
          )}
        </section>
      )}
      {/* Quick actions */}
      {actions && actions.length > 0 && (
        <section aria-label="Quick actions" className="flex gap-3 overflow-x-auto">
          {actions.map((a, i) => (
            <button
              key={i}
              onClick={a.onClick}
              className="flex min-h-[48px] min-w-[72px] flex-1 flex-col items-center gap-2 rounded-[var(--radius-lg,14px)] shadow-soft bg-card p-3.5 text-xs font-medium transition-colors hover:bg-secondary focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
            >
              {a.icon}
              <span>{a.label}</span>
            </button>
          ))}
        </section>
      )}
      {/* Token portfolio */}
      {tokens && tokens.length > 0 && !state && (
        <section
          aria-label="Token portfolio"
          className="divide-y divide-border rounded-[var(--radius-lg,14px)] shadow-soft bg-card"
        >
          {tokens.map((t) => (
            <div key={t.symbol} className="flex items-center justify-between px-4 py-3">
              <span className="text-sm font-medium">{t.symbol}</span>
              <div className="text-right">
                <p className="text-sm font-medium">{t.balance.toLocaleString()}</p>
                {t.value != null && (
                  <p className="text-xs text-muted-foreground">
                    {new Intl.NumberFormat(undefined, {
                      style: "currency",
                      currency: requireCurrency(
                        t.valueCurrency ?? balance?.currency,
                        "wallet-page",
                        "valueCurrency",
                        country
                      ),
                    }).format(t.value)}
                  </p>
                )}
              </div>
            </div>
          ))}
        </section>
      )}
      <PageErrorBoundary section="This part" onRetry={onRetry}>
        {children}
      </PageErrorBoundary>
    </main>
  )
}
export type { WalletPageProps }
