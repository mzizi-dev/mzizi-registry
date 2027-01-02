"use client"

// ── INFRASTRUCTURE HARNESS (auto-wired) ──
// Every brand component participates in observability, motion, a11y,
// and health monitoring via the harness. Zero manual config.
import { useMziziHarness } from "@/lib/harness"

import * as React from "react"
import { Minus, Plus, Ticket, Loader2, Check } from "@/lib/icons"
import { formatTicketPrice, localeIn, requireCurrency } from "@/lib/money"
import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { EmptyState } from "@/components/ui/app-empty-state"

/* ═══════════════════════════════════════════════════════════════
   NYUCHI REGISTRATION CARD — 4.2.0 ticket registration panel.

   A labelled header, a selectable ticket-tier list (radio
   semantics), a clamped quantity stepper, and one saturated accent
   CTA. Prices use the event currency (Free for 0); sold-out tiers disable.
   Harness-wired so tier + quantity changes announce through the
   auto-mounted live region (imperative announce()). The CTA fill
   defaults to --brand-accent so each app swaps its own mineral, and
   its text uses --brand-accent-foreground for AAA on-accent contrast.
   ═══════════════════════════════════════════════════════════════ */

interface RegistrationTier {
  id: string
  name: string
  price: string | number
  note?: string
  soldOut?: boolean
  remaining?: number
}

interface MziziRegistrationCardProps {
  tiers: RegistrationTier[]
  /** ISO 4217 for numeric ticket prices. Required with a numeric price other than 0: there is no default. */
  currency?: string
  /** The country the amount is priced in, as two letters ("ZW"), where it has no currency of its own. Not the reader's. */
  country?: string
  /** BCP 47 locale. Omit to keep the existing runtime locale. */
  locale?: string
  selectedTierId?: string
  onSelectTier?: (id: string) => void
  quantity?: number
  min?: number
  max?: number
  onQuantityChange?: (quantity: number) => void
  /** Header label. */
  label?: string
  /** Optional helper line under the label. */
  helper?: string
  ctaLabel?: string
  onSubmit?: (payload: { tierId: string | null; quantity: number }) => void
  /** Saturated CTA fill. Defaults to --brand-accent. */
  accent?: string
  loading?: boolean
  /** Draws the failed or the not found version: the request for the tickets went wrong. */
  state?: "failed" | "missing"
  /** Asks for the tickets again. Without it the failed version has no button. */
  onRetry?: () => void
  /** What it says when there is nothing in it. */
  emptyTitle?: string
  emptyMessage?: string
  disabled?: boolean
  className?: string
}

function formatPrice(price: string | number, currency?: string, country?: string, locale?: string): string {
  if (price === 0 || price === "Free" || price === "0") return "Free"
  return typeof price === "number"
    ? formatTicketPrice(price, requireCurrency(currency, "mzizi-registration-card", "currency", country), localeIn(locale, country))
    : price
}

function MziziRegistrationCard({
  tiers,
  currency,
  country,
  locale,
  selectedTierId,
  onSelectTier,
  quantity,
  min = 1,
  max = 10,
  onQuantityChange,
  label = "Registration",
  helper,
  ctaLabel,
  onSubmit,
  accent = "var(--primary)",
  loading = false,
  state: asked,
  onRetry,
  emptyTitle = "No tickets yet",
  emptyMessage,
  disabled = false,
  className,
}: MziziRegistrationCardProps) {
  // While they are asked for again it is loading, whatever the last answer was.
  const state = loading ? undefined : asked
  const { motion, announce } = useMziziHarness("registration-card")
  const animStyle = React.useMemo(
    () =>
      motion.prefersReduced
        ? {}
        : {
            animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both`,
          },
    [motion]
  )

  const firstAvailable = tiers.find((t) => !t.soldOut)?.id ?? null
  const [selected, setSelected] = React.useState<string | null>(selectedTierId ?? firstAvailable)
  const [qty, setQty] = React.useState<number>(quantity ?? min)

  React.useEffect(() => {
    if (selectedTierId !== undefined) setSelected(selectedTierId)
  }, [selectedTierId])
  React.useEffect(() => {
    if (quantity !== undefined) setQty(quantity)
  }, [quantity])

  const clamp = (n: number) => Math.max(min, Math.min(max, n))

  function pickTier(tier: RegistrationTier) {
    if (tier.soldOut || disabled) return
    setSelected(tier.id)
    onSelectTier?.(tier.id)
    announce(`${tier.name} selected`)
  }

  function setQuantity(next: number) {
    const clamped = clamp(next)
    setQty(clamped)
    onQuantityChange?.(clamped)
    announce(`Quantity ${clamped}`)
  }

  const activeTier = tiers.find((t) => t.id === selected) ?? null
  const unitPrice = activeTier && typeof activeTier.price === "number" ? activeTier.price : null
  const totalPrice = unitPrice != null ? unitPrice * qty : null
  const isFreeTier =
    activeTier != null &&
    (activeTier.price === 0 || activeTier.price === "Free" || activeTier.price === "0")
  const cta =
    ctaLabel ??
    (totalPrice != null
      ? `Register — ${formatPrice(totalPrice, currency, country, locale)}`
      : isFreeTier
        ? "Register — Free"
        : "Register")

  return (
    <section
      data-slot="mzizi-registration-card"
      style={animStyle}
      className={cn(
        "flex flex-col gap-4 rounded-[var(--radius-card,14px)] border bg-card p-4 text-card-foreground",
        className
      )}
    >
      {/* Header */}
      <div className="flex items-center gap-2">
        <span
          className="inline-flex size-8 shrink-0 items-center justify-center rounded-full"
          style={{
            backgroundColor: `color-mix(in srgb, ${accent} 14%, transparent)`,
            color: accent,
          }}
          aria-hidden
        >
          <Ticket className="size-4" strokeWidth={2.2} />
        </span>
        <div className="min-w-0">
          <div className="text-[17px] leading-normal font-semibold text-foreground">{label}</div>
          {helper && <div className="mt-1 text-sm text-muted-foreground">{helper}</div>}
        </div>
      </div>

      {/* With nothing to choose there is no quantity and no Register button. */}
      {state ? (
        <SectionErrorBoundary
          section="Tickets"
          look="plain"
          level={3}
          state={state}
          onRetry={onRetry}
        />
      ) : !loading && tiers.length === 0 ? (
        <EmptyState look="plain" level={3} title={emptyTitle} message={emptyMessage} />
      ) : (
        <>
      {/* Tier list */}
      <div role="radiogroup" aria-label="Ticket tiers" className="flex flex-col gap-2">
        {tiers.map((tier) => {
          const isSelected = tier.id === selected
          const sub = tier.soldOut
            ? "Sold out"
            : (tier.note ?? (tier.remaining != null ? `${tier.remaining} left` : null))
          return (
            <button
              key={tier.id}
              type="button"
              role="radio"
              aria-checked={isSelected}
              disabled={tier.soldOut || disabled}
              onClick={() => pickTier(tier)}
              style={
                isSelected
                  ? {
                      borderColor: accent,
                      backgroundColor: `color-mix(in srgb, ${accent} 8%, transparent)`,
                    }
                  : undefined
              }
              className={cn(
                "flex min-h-[48px] items-center justify-between gap-3 rounded-[var(--radius-md,12px)] border px-3.5 py-2.5 text-left transition-colors",
                "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
                "disabled:cursor-not-allowed disabled:opacity-55",
                !isSelected && "border-border hover:bg-foreground/6"
              )}
            >
              <span className="min-w-0">
                <span className="flex items-center gap-2">
                  <span className="truncate text-[15px] font-medium text-foreground">
                    {tier.name}
                  </span>
                  {isSelected && (
                    <Check className="size-4 shrink-0" style={{ color: accent }} aria-hidden />
                  )}
                </span>
                {sub && (
                  <span className="mt-0.5 block truncate text-sm text-muted-foreground">
                    {sub}
                  </span>
                )}
              </span>
              <span
                className="shrink-0 text-[15px] font-semibold"
                style={{ color: tier.soldOut ? "var(--muted-foreground)" : accent }}
              >
                {formatPrice(tier.price, currency, country, locale)}
              </span>
            </button>
          )
        })}
      </div>

      {/* Quantity stepper */}
      <div className="flex items-center justify-between">
        <span className="text-sm font-medium text-muted-foreground">Quantity</span>
        <div className="flex items-center gap-2">
          <button
            type="button"
            aria-label="Decrease quantity"
            onClick={() => setQuantity(qty - 1)}
            disabled={disabled || qty <= min}
            className="inline-flex size-12 items-center justify-center rounded-full border transition-colors hover:bg-foreground/6 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring disabled:opacity-40"
          >
            <Minus className="size-4" aria-hidden />
          </button>
          <span className="w-10 text-center text-[17px] font-semibold text-foreground tabular-nums">
            {qty}
          </span>
          <button
            type="button"
            aria-label="Increase quantity"
            onClick={() => setQuantity(qty + 1)}
            disabled={disabled || qty >= max}
            className="inline-flex size-12 items-center justify-center rounded-full border transition-colors hover:bg-foreground/6 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring disabled:opacity-40"
          >
            <Plus className="size-4" aria-hidden />
          </button>
        </div>
      </div>

      {/* CTA */}
      <button
        type="button"
        onClick={() => onSubmit?.({ tierId: selected, quantity: qty })}
        disabled={disabled || loading || selected === null}
        className="flex h-[53px] min-h-[48px] w-full items-center justify-center gap-2 rounded-full text-[17px] font-semibold transition-all focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring disabled:opacity-50"
        style={{
          backgroundColor: accent,
          color: "var(--primary-foreground)",
        }}
      >
        {loading && <Loader2 className="size-5 animate-spin" aria-hidden />}
        {loading ? "Processing…" : cta}
      </button>
        </>
      )}
    </section>
  )
}

export { MziziRegistrationCard }
export type { MziziRegistrationCardProps, RegistrationTier }
