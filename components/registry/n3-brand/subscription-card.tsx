"use client"

import * as React from "react"
import { Check } from "@/lib/icons"

import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { placeOf } from "@/lib/section-error"

type SubscriptionCardProps = {
  /** Render the skeleton instead of the content. */
  loading?: boolean
  /** Draws the failed or the not found version: the request for the plan went wrong. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  name: string
  price: string
  period: string
  features: string[]
  highlighted?: boolean
  onSelect?: () => void
} & React.ComponentProps<"div">

function SubscriptionCard({ state: asked, onRetry, ...card }: SubscriptionCardProps) {
  // While it is asked for again it is loading, whatever the last answer was.
  const state = card.loading ? undefined : asked
  return (
    <SectionErrorBoundary
      section={card.name || "This plan"}
      level={3}
      state={state}
      onRetry={onRetry}
      resetKey={card}
      // The app's own class places it in its list, so the failed version keeps it.
      frame={
        <div
          data-slot="subscription-card"
          role="article"
          {...placeOf(card)}
          className={card.className}
        />
      }
    >
      <Plan {...card} />
    </SectionErrorBoundary>
  )
}

/** Drawn inside the boundary. */
function Plan({
  loading = false,
  name,
  price,
  period,
  features,
  highlighted = false,
  onSelect,
  className,
  ...props
}: Omit<SubscriptionCardProps, "state" | "onRetry">) {
  if (loading)
    return (
      <div
        data-slot="subscription-card"
        data-portal="https://mzizi.dev/components/subscription-card"
        role="article"
        data-loading
        className={cn("animate-pulse space-y-3 rounded-[var(--radius-lg,14px)] bg-card p-4 shadow-soft", className)}
      >
        <div className="h-4 w-2/3 rounded bg-muted" />
        <div className="h-3 w-full rounded bg-muted" />
        <div className="h-3 w-1/2 rounded bg-muted" />
      </div>
    )

  return (
    <div
      data-slot="subscription-card"
      role="article"
      data-highlighted={highlighted || undefined}
      className={cn(
        "flex flex-col gap-6 rounded-[var(--radius-lg,14px)] bg-card p-6 text-card-foreground shadow-soft transition-shadow",
        highlighted && "shadow-lg ring-2 ring-primary",
        className
      )}
      {...props}
    >
      <div className="flex flex-col gap-2">
        <h3 className="text-lg font-semibold text-foreground">{name}</h3>
        <div className="flex items-baseline gap-2">
          <span className="text-3xl font-bold text-foreground">{price}</span>
          <span className="text-sm text-muted-foreground">/{period}</span>
        </div>
      </div>
      {features.length > 0 ? (
        <ul className="flex flex-1 flex-col gap-2.5">
          {features.map((feature) => (
            <li key={feature} className="flex items-start gap-2 text-sm text-foreground">
              <Check className="mt-0.5 size-4 shrink-0 text-status-success-text" />
              <span>{feature}</span>
            </li>
          ))}
        </ul>
      ) : (
        // The button stays at the bottom of the card.
        <div className="flex-1" />
      )}
      {onSelect && (
        <button
          type="button"
          onClick={onSelect}
          className={cn(
            "inline-flex h-control-lg pointer-coarse:h-touch-min items-center justify-center rounded-full px-6 text-sm font-medium transition-colors",
            highlighted
              ? "bg-primary text-primary-foreground hover:bg-primary/90"
              : "border border-border bg-input/30 text-foreground hover:bg-input/50"
          )}
        >
          Get started
        </button>
      )}
    </div>
  )
}

export { SubscriptionCard }
