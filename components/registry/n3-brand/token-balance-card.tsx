"use client"

import * as React from "react"
import { cn } from "@/lib/utils"
import { EmptyState } from "@/components/ui/app-empty-state"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

interface TokenBalance {
  symbol: "MIT" | "MXT" | "NST" | "NHC"
  name: string
  balance: number
  fiatValue?: number
  fiatCurrency?: string
  change24h?: number
}

interface TokenBalanceCardProps extends React.ComponentProps<"div"> {
  tokens: TokenBalance[]
  totalFiatValue?: number
  fiatCurrency?: string
  /** The list is still on its way: it doesn't say yet that there is nothing in it. */
  loading?: boolean
  /** Draws the failed or the not found version: the list didn't come. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  /** What it says when there is nothing in it. */
  emptyTitle?: string
  emptyMessage?: string
}

const tokenColors: Record<string, string> = {
  MIT: "var(--color-tanzanite)",
  MXT: "var(--color-malachite)",
  NST: "var(--color-cobalt)",
  NHC: "var(--color-gold)",
}

function TokenBalanceCard({
  tokens,
  totalFiatValue,
  fiatCurrency = "USD",
  loading = false,
  state,
  onRetry,
  emptyTitle = "Nothing in this wallet yet",
  emptyMessage,
  className,
  ...props
}: TokenBalanceCardProps) {
  // `fiatCurrency` was destructured and never read while both value sites
  // hardcoded "$". A consumer setting `fiatCurrency="ZWL"` was shown dollars —
  // on a balance card that is not a cosmetic slip, it misstates the amount.
  const fiat = (value: number) =>
    new Intl.NumberFormat(undefined, {
      style: "currency",
      currency: fiatCurrency,
      minimumFractionDigits: 2,
    }).format(value)

  const failed = loading ? undefined : state

  return (
    <div
      data-slot="token-balance-card"
      data-portal="https://mzizi.dev/components/token-balance-card"
      role="article"
      className={cn("rounded-[var(--radius-xl,17px)] shadow-soft bg-card p-5", className)}
      {...props}
    >
      {!failed && totalFiatValue !== undefined && (
        <div className="mb-4">
          <div className="text-xs text-muted-foreground">Total Portfolio</div>
          <div className="text-2xl font-bold tabular-nums">{fiat(totalFiatValue)}</div>
        </div>
      )}
      {failed && (
        <SectionErrorBoundary
          section="Your wallet"
          look="plain"
          level={3}
          state={failed}
          onRetry={onRetry}
        />
      )}
      {!loading && !failed && tokens.length === 0 && !totalFiatValue && (
        <EmptyState look="plain" level={3} title={emptyTitle} message={emptyMessage} />
      )}
      <div className="space-y-3">
        {!failed && tokens.map((token) => (
          <div key={token.symbol} className="flex items-center justify-between">
            <div className="flex items-center gap-2.5">
              <div
                className="flex size-8 items-center justify-center rounded-full text-sm font-bold"
                style={{
                  backgroundColor: `${tokenColors[token.symbol]}20`,
                  color: tokenColors[token.symbol],
                }}
              >
                {token.symbol.charAt(0)}
              </div>
              <div>
                <div className="text-sm font-medium">{token.symbol}</div>
                <div className="text-sm text-muted-foreground">{token.name}</div>
              </div>
            </div>
            <div className="text-right">
              <div className="text-sm font-medium tabular-nums">
                {token.balance.toLocaleString()}
              </div>
              {token.fiatValue !== undefined && (
                <div className="flex items-center gap-2 text-sm text-muted-foreground">
                  <span>{fiat(token.fiatValue)}</span>
                  {token.change24h !== undefined && (
                    <span
                      className={
                        token.change24h >= 0
                          ? "text-status-success-text"
                          : "text-destructive-text"
                      }
                    >
                      {token.change24h >= 0 ? "+" : ""}
                      {token.change24h.toFixed(1)}%
                    </span>
                  )}
                </div>
              )}
            </div>
          </div>
        ))}
      </div>
    </div>
  )
}

export { TokenBalanceCard }
export type { TokenBalanceCardProps, TokenBalance }
