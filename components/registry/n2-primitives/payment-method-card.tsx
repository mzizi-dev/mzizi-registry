import * as React from "react"

import { Icon } from "@/components/ui/site-icon"
import { CreditCard } from "@/lib/icons"
import { safeHref } from "@/lib/markdown-parse"
import type { IconName } from "@/lib/site-icons"
import { cn } from "@/lib/utils"

interface PaymentMethodCardProps {
  /** Its name, as the person knows it. */
  label: string
  /** Enough of its number to know it by ("Ends in 4242"). Never the whole number. */
  detail?: string
  icon?: IconName
  /** The address of the app's own picture for it, drawn in place of `icon`. */
  image?: string
  /** More about it, such as when it expires. */
  note?: string
  /** What is wrong with it, such as that it has expired. */
  problem?: string
  /** Whether it is the one used first. */
  isDefault?: boolean
  defaultLabel?: string
  /** What a person can do with it. Name the method in each button. */
  actions?: React.ReactNode
}

/** @deprecated Pass `label`, `detail`, `note` and `actions`. */
type LegacyPaymentMethodCardProps = {
  /** Render the skeleton instead of the content. */
  loading?: boolean
  brand: string
  lastFour: string
  expiry: string
  isDefault?: boolean
  onSetDefault?: () => void
} & React.ComponentProps<"div">

/**
 * PaymentMethodCard (React) — a way to pay that a person has saved: its name,
 * enough of its number to know it by, and whether it is the one used first. The
 * app passes the words; this names no provider. It has no place for a whole card
 * or account number: `detail` is the end of one at most.
 *
 * Implements contract `ui/payment-method-card` beside `payment-method-card.astro`,
 * with the same markup and no class of its own: the look is in
 * `styles/pattern/mzizi-payment.css`, which an app loads once.
 *
 * An app that still passes `brand` and `lastFour` gets what it got before.
 */
function PaymentMethodCard(props: PaymentMethodCardProps | LegacyPaymentMethodCardProps) {
  return "label" in props ? <Method {...props} /> : <LegacyMethod {...props} />
}

function Method({
  label,
  detail,
  icon,
  image,
  note,
  problem,
  isDefault = false,
  defaultLabel = "Default",
  actions,
}: PaymentMethodCardProps) {
  // An address that is not a web address is never loaded.
  const picture = image ? safeHref(image) : null
  return (
    <div
      data-slot="payment-method-card"
      role="group"
      aria-label={detail ? `${label}, ${detail}` : label}
      data-default={isDefault ? "" : undefined}
      data-problem={problem ? "" : undefined}
    >
      {(picture || icon) && (
        <span data-slot="payment-method-mark">
          {picture ? <img src={picture} alt="" width="28" height="28" /> : <Icon name={icon!} />}
        </span>
      )}
      <div data-slot="payment-method-text">
        <span data-slot="payment-method-label">{label}</span>
        {detail && <span data-slot="payment-method-detail">{detail}</span>}
        {note && <span data-slot="payment-method-note">{note}</span>}
        {problem && <span data-slot="payment-method-problem">{problem}</span>}
      </div>
      {isDefault && <span data-slot="payment-tag">{defaultLabel}</span>}
      {actions !== undefined && actions !== null && actions !== false && (
        <div data-slot="payment-method-actions">{actions}</div>
      )}
    </div>
  )
}

function LegacyMethod({
  loading = false,
  brand,
  lastFour,
  expiry,
  isDefault = false,
  onSetDefault,
  className,
  ...props
}: LegacyPaymentMethodCardProps) {
  if (loading)
    return (
      <div
        data-slot="payment-method-card"
        data-portal="https://mzizi.dev/components/payment-method-card"
        role="article"
        data-loading
        className="animate-pulse space-y-3 rounded-[var(--radius-lg,14px)] bg-card p-4 ring-1 ring-foreground/10"
      >
        <div className="h-4 w-2/3 rounded bg-muted" />
        <div className="h-3 w-full rounded bg-muted" />
        <div className="h-3 w-1/2 rounded bg-muted" />
      </div>
    )

  return (
    <div
      data-slot="payment-method-card"
      role="article"
      data-default={isDefault || undefined}
      className={cn(
        "flex items-center gap-4 rounded-[var(--radius-xl,17px)] bg-card p-4 ring-1 ring-foreground/10 transition-shadow",
        isDefault && "ring-2 ring-[var(--color-primary,var(--color-cobalt,#00B0FF))]/40",
        className
      )}
      {...props}
    >
      <div className="flex size-10 items-center justify-center rounded-[var(--radius-lg,14px)] bg-muted">
        <CreditCard className="size-5 text-muted-foreground" />
      </div>
      <div className="flex min-w-0 flex-1 flex-col gap-2">
        <span className="text-sm font-medium text-foreground">{brand}</span>
        <span className="font-mono text-xs text-muted-foreground">
          {"•••• ".repeat(3)}
          {lastFour}
        </span>
      </div>
      <span className="text-xs text-muted-foreground tabular-nums">{expiry}</span>
      {isDefault ? (
        <span className="rounded-full bg-[var(--color-primary,var(--color-cobalt,#00B0FF))]/15 px-2 py-0.5 text-xs font-medium text-[var(--color-primary,var(--color-cobalt,#00B0FF))]">
          Default
        </span>
      ) : (
        onSetDefault && (
          <button
            type="button"
            onClick={onSetDefault}
            className="rounded-[var(--radius-lg,14px)] px-3 py-1.5 text-xs font-medium text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
          >
            Set default
          </button>
        )
      )}
    </div>
  )
}

export { PaymentMethodCard, type PaymentMethodCardProps }
