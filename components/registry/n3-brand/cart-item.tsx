"use client"

import * as React from "react"
import { Minus, Plus, Trash2 } from "@/lib/icons"

import { requireCurrency } from "@/lib/money"
import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { placeOf } from "@/lib/section-error"

type CartItemProps = {
  /** Render the skeleton instead of the content. */
  loading?: boolean
  /** Draws the failed or the not found version: the request for the item went wrong. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  title: string
  image: string
  price: number
  /** An ISO 4217 code. Or pass `country`: there is no default. */
  currency?: string
  /** The country the amount is priced in, as two letters ("ZW"), where it has no currency of its own. Not the reader's. */
  country?: string
  quantity: number
  onQuantityChange: (quantity: number) => void
  onRemove: () => void
} & React.ComponentProps<"div">

function CartItem({ state: asked, onRetry, ...card }: CartItemProps) {
  // While it is asked for again it is loading, whatever the last answer was.
  const state = card.loading ? undefined : asked
  return (
    <SectionErrorBoundary
      section={card.title || "This item"}
      level={3}
      size="inline"
      state={state}
      onRetry={onRetry}
      resetKey={card}
      // The app's own class places it in its list, so the failed version keeps it.
      frame={
        <div
          data-slot="cart-item"
          {...placeOf(card)}
          className={cn(
            "flex flex-wrap items-center gap-4 border-b border-border py-4 last:border-b-0",
            card.className
          )}
        >
          {state !== "missing" && (
            <span className="min-w-0 flex-auto text-sm font-medium text-foreground">{`${card.title ?? ""}`}</span>
          )}
        </div>
      }
    >
      <Item {...card} />
    </SectionErrorBoundary>
  )
}

/** Drawn inside the boundary. */
function Item({
  loading = false,
  title,
  image,
  price,
  currency: given,
  country,
  quantity,
  onQuantityChange,
  onRemove,
  className,
  ...props
}: Omit<CartItemProps, "state" | "onRetry">) {
  if (loading)
    return (
      <div
        data-slot="cart-item"
        data-portal="https://mzizi.dev/components/cart-item"
        data-loading
        className={cn("animate-pulse space-y-3 rounded-[var(--radius-lg,14px)] bg-card p-4 shadow-soft", className)}
      >
        <div className="h-4 w-2/3 rounded bg-muted" />
        <div className="h-3 w-full rounded bg-muted" />
        <div className="h-3 w-1/2 rounded bg-muted" />
      </div>
    )

  const currency = requireCurrency(given, "cart-item", "currency", country)
  const formatter = new Intl.NumberFormat(undefined, { style: "currency", currency })

  return (
    <div
      data-slot="cart-item"
      className={cn(
        "flex items-center gap-4 border-b border-border py-4 last:border-b-0",
        className
      )}
      {...props}
    >
      <div className="size-16 shrink-0 overflow-hidden rounded-[var(--radius-lg,14px)] bg-muted">
        <img src={image} alt={title} className="size-full object-cover" />
      </div>
      <div className="flex min-w-0 flex-1 flex-col gap-2">
        <h4 className="truncate text-sm font-medium text-foreground">{title}</h4>
        <span className="text-sm text-muted-foreground">{formatter.format(price)} each</span>
      </div>
      <div className="flex items-center gap-2">
        <button
          type="button"
          onClick={() => onQuantityChange(Math.max(1, quantity - 1))}
          disabled={quantity <= 1}
          className="flex size-8 items-center justify-center rounded-[var(--radius-lg,14px)] border border-border text-muted-foreground transition-colors hover:bg-foreground/6 disabled:opacity-50"
          aria-label="Decrease quantity"
        >
          <Minus className="size-3.5" />
        </button>
        <span className="w-8 text-center text-sm font-medium tabular-nums">{quantity}</span>
        <button
          type="button"
          onClick={() => onQuantityChange(quantity + 1)}
          className="flex size-8 items-center justify-center rounded-[var(--radius-lg,14px)] border border-border text-muted-foreground transition-colors hover:bg-foreground/6"
          aria-label="Increase quantity"
        >
          <Plus className="size-3.5" />
        </button>
      </div>
      <span className="w-20 text-right text-sm font-semibold tabular-nums">
        {formatter.format(price * quantity)}
      </span>
      <button
        type="button"
        onClick={onRemove}
        className="shrink-0 rounded-[var(--radius-md,12px)] p-1.5 text-muted-foreground transition-colors hover:text-destructive-text"
        aria-label={`Remove ${title}`}
      >
        <Trash2 className="size-4" />
      </button>
    </div>
  )
}

export { CartItem }
