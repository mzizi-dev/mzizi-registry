"use client"

import * as React from "react"
import { requireCurrency } from "@/lib/money"
import { cn } from "@/lib/utils"

type WalletMineral = "tanzanite" | "malachite" | "cobalt" | "gold"

interface WalletCardProps extends React.ComponentProps<"div"> {
  /** What the balance is in: a currency's code or a token's symbol. */
  symbol: string
  /** Its name in words. */
  name?: string
  /** The mineral the card is drawn in. */
  mineral?: WalletMineral
  balance: number
  /** What the balance is worth in `fiatCurrency`. */
  fiatValue?: number
  /** An ISO 4217 code. Required with `fiatValue`: there is no default. */
  fiatCurrency?: string
  /** The country the amount is priced in, as two letters ("ZW"), where it has no currency of its own. Not the reader's. */
  country?: string
  address?: string
}

/**
 * The app says which mineral a balance is drawn in, and every colour comes from N1.
 *
 * The fill runs from the mineral to its `-on-container` tone and the text is the
 * mineral's `-container` tone. Both pairs are theme-adaptive and swap together,
 * so the card stays legible in light and dark mode — deep fill with pale text in
 * light, bright fill with deep text in dark.
 */
const mineralStyles: Record<WalletMineral, { background: string; text: string }> = {
  tanzanite: {
    background:
      "linear-gradient(135deg, var(--color-tanzanite) 0%, var(--color-tanzanite-on-container) 100%)",
    text: "text-tanzanite-container",
  },
  malachite: {
    background:
      "linear-gradient(135deg, var(--color-malachite) 0%, var(--color-malachite-on-container) 100%)",
    text: "text-malachite-container",
  },
  cobalt: {
    background:
      "linear-gradient(135deg, var(--color-cobalt) 0%, var(--color-cobalt-on-container) 100%)",
    text: "text-cobalt-container",
  },
  gold: {
    background:
      "linear-gradient(135deg, var(--color-gold) 0%, var(--color-gold-on-container) 100%)",
    text: "text-gold-container",
  },
}

function WalletCard({
  symbol,
  name,
  mineral = "cobalt",
  balance,
  fiatValue,
  fiatCurrency,
  country,
  address,
  className,
  ...props
}: WalletCardProps) {
  return (
    <div
      data-slot="wallet-card"
      data-portal="https://mzizi.dev/components/wallet-card"
      role="article"
      className={cn(
        "overflow-hidden rounded-[var(--radius-xl,17px)] p-5",
        mineralStyles[mineral].text,
        className
      )}
      style={{ background: mineralStyles[mineral].background }}
      {...props}
    >
      <div className="flex items-center justify-between">
        <div className="text-xs font-medium opacity-80">{name}</div>
        <div className="text-lg font-bold">{symbol}</div>
      </div>
      <div className="mt-4">
        <div className="text-2xl font-bold tabular-nums">
          {balance.toLocaleString(undefined, { maximumFractionDigits: 2 })}
        </div>
        {fiatValue !== undefined && (
          <div className="mt-0.5 text-sm opacity-70">
            ≈ {requireCurrency(fiatCurrency, "wallet-card", "fiatCurrency", country)}{" "}
            {fiatValue.toLocaleString(undefined, { minimumFractionDigits: 2 })}
          </div>
        )}
      </div>
      {address && <div className="mt-4 truncate font-mono text-sm opacity-50">{address}</div>}
    </div>
  )
}

export { WalletCard }
export type { WalletCardProps, WalletMineral }
