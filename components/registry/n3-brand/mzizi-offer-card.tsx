"use client"

// ── INFRASTRUCTURE HARNESS (auto-wired) ──
// Every brand component participates in observability, motion, a11y,
// and health monitoring via the harness. Zero manual config.
import { useMziziHarness } from "@/lib/harness"

import * as React from "react"
import { ShoppingBag, MessageCircle, Shield } from "@/lib/icons"
import { requireCurrency } from "@/lib/money"
import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

interface MziziOfferCardProps {
  /** Renders the skeleton branch this component already implements. */
  loading?: boolean
  /** Draws the failed or the not found version: the request for the offer went wrong. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  title: string
  image?: string
  price: number
  originalPrice?: number
  /** An ISO 4217 code. Or pass `country`: there is no default. */
  currency?: string
  /** The country the amount is priced in, as two letters ("ZW"), where it has no currency of its own. Not the reader's. */
  country?: string
  sellerName?: string
  sellerVerified?: boolean
  category?: string
  condition?: "new" | "used" | "refurbished"
  mineral?: "malachite" | "cobalt" | "gold" | "tanzanite" | "terracotta"
  onInquire?: () => void
  onClick?: () => void
  className?: string
}

function MziziOfferCard({ state: asked, onRetry, ...card }: MziziOfferCardProps) {
  // While it is asked for again it is loading, whatever the last answer was.
  const state = card.loading ? undefined : asked
  return (
    <SectionErrorBoundary
      section={card.title || "This offer"}
      level={3}
      state={state}
      onRetry={onRetry}
      resetKey={card}
      // The app's own class places it in its list, so the failed version keeps it.
      frame={
        <div data-slot="mzizi-offer-card" role="article" className={card.className} />
      }
    >
      <Offer {...card} />
    </SectionErrorBoundary>
  )
}

/** Drawn inside the boundary. */
function Offer({
  loading = false,
  title,
  image,
  price,
  originalPrice,
  currency: given,
  country,
  sellerName,
  sellerVerified,
  category,
  condition,
  mineral = "malachite",
  onInquire,
  onClick,
  className,
}: Omit<MziziOfferCardProps, "state" | "onRetry">) {
  const { motion } = useMziziHarness("offer-card")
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
        data-slot="mzizi-offer-card"
        data-portal="https://mzizi.dev/components/mzizi-offer-card"
        data-loading
        role="article"
        className={cn("animate-pulse space-y-3 rounded-[var(--radius-lg,14px)] bg-card p-4 shadow-soft", className)}
      >
        <div className="flex gap-3">
          <div className="size-20 shrink-0 rounded-[var(--radius-md,12px)] bg-muted" />
          <div className="flex-1 space-y-2">
            <div className="h-3.5 w-3/4 rounded bg-muted" />
            <div className="h-2.5 w-1/2 rounded bg-muted" />
            <div className="h-4 w-1/3 rounded bg-muted" />
          </div>
        </div>
      </div>
    )

  const currency = requireCurrency(given, "mzizi-offer-card", "currency", country)
  const formatter = new Intl.NumberFormat(undefined, { style: "currency", currency })
  const hasDiscount = originalPrice != null && originalPrice > price
  const discountPercent = hasDiscount ? Math.round((1 - price / originalPrice!) * 100) : 0

  const mineralColors: Record<string, string> = {
    malachite: "var(--color-malachite)",
    cobalt: "var(--color-cobalt)",
    gold: "var(--color-gold)",
    tanzanite: "var(--color-tanzanite)",
    terracotta: "var(--color-terracotta)",
  }
  const accent = mineralColors[mineral]

  return (
    <div
      data-slot="mzizi-offer-card"
      style={animStyle}
      role="article"
      tabIndex={0}
      onClick={onClick}
      className={cn(
        "min-h-[48px] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
        "overflow-hidden rounded-[var(--radius-card,14px)] bg-card shadow-soft",
        onClick && "cursor-pointer transition-shadow hover:ring-1 hover:ring-border",
        className
      )}
    >
      {/* Image */}
      {image && (
        <div className="relative aspect-[var(--aspect-media,1/1)] overflow-hidden bg-muted">
          <img
            src={image}
            alt={title}
            className="size-full object-cover"
          />
          {hasDiscount && (
            <span
              className="absolute top-2 left-2 rounded-full px-2 py-0.5 text-sm font-bold text-background"
              style={{ backgroundColor: accent }}
            >
              -{discountPercent}%
            </span>
          )}
          {condition && condition !== "new" && (
            <span className="absolute top-2 right-2 rounded-full bg-black/50 px-2 py-0.5 text-sm font-medium text-white capitalize backdrop-blur-sm">
              {condition}
            </span>
          )}
        </div>
      )}
      <div className="p-3">
        {category && (
          <span className="text-sm font-semibold tracking-wider text-muted-foreground uppercase">
            {category}
          </span>
        )}
        <h4 className="mt-0.5 line-clamp-2 text-sm font-medium text-foreground">{title}</h4>
        {/* Price */}
        <div className="mt-1.5 flex items-baseline gap-2">
          <span className="text-base font-bold text-foreground">{formatter.format(price)}</span>
          {hasDiscount && (
            <span className="text-xs text-muted-foreground line-through">
              {formatter.format(originalPrice!)}
            </span>
          )}
        </div>
        {/* Seller info */}
        {sellerName && (
          <div className="mt-2 flex items-center gap-2 text-xs text-muted-foreground">
            <ShoppingBag className="size-3" />
            <span>{sellerName}</span>
            {sellerVerified && <Shield className="size-3 text-status-warning-text" />}
          </div>
        )}
        {/* Inquiry CTA */}
        {onInquire && (
          <button
            onClick={(e) => {
              e.stopPropagation()
              onInquire()
            }}
            className="mt-3 flex h-9 w-full items-center justify-center gap-2 rounded-full text-xs font-semibold text-background transition-colors"
            style={{ backgroundColor: accent }}
          >
            <MessageCircle className="size-3.5" />
            Inquire
          </button>
        )}
      </div>
    </div>
  )
}

export { MziziOfferCard }
export type { MziziOfferCardProps }
