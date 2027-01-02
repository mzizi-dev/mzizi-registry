"use client"

import * as React from "react"
import { Check } from "@/lib/icons"
import { cn } from "@/lib/utils"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { Separator } from "@/components/ui/separator"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

interface PricingCardProps {
  /** Render the skeleton instead of the content. */
  loading?: boolean
  /** Draws the failed or the not found version: the request for the plan went wrong. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  /** Plan name (e.g., "Pro", "Enterprise") */
  name: string
  /** Price display (e.g., "$29", "Free") */
  price: string
  /** Billing period (e.g., "/month", "/year") */
  period?: string
  /** Short description of the plan */
  description?: string
  /** List of features included */
  features: string[]
  /** CTA button text */
  buttonText?: string
  /** Called when the CTA button is clicked */
  onSelect?: () => void
  /** CTA button href (renders an anchor instead) */
  href?: string
  /** Highlight this card as the recommended plan */
  highlighted?: boolean
  /** Badge text (e.g., "Most Popular", "Best Value") */
  badge?: string
  /** Disable the CTA button */
  disabled?: boolean
  className?: string
}

function PricingCard({ state: asked, onRetry, ...card }: PricingCardProps) {
  // While it is asked for again it is loading, whatever the last answer was.
  const state = card.loading ? undefined : asked
  const held = (
    <SectionErrorBoundary
      section={card.name || "This plan"}
      level={3}
      state={state}
      onRetry={onRetry}
      resetKey={card.features}
    >
      <Plan {...card} />
    </SectionErrorBoundary>
  )
  // The app's own class places it in its list, so the failed version keeps it.
  return state ? (
    <div data-slot="pricing-card" role="article" className={card.className}>
      {held}
    </div>
  ) : (
    held
  )
}

/** Drawn inside the boundary. */
function Plan({
  loading = false,
  name,
  price,
  period,
  description,
  features,
  buttonText = "Get started",
  onSelect,
  href,
  highlighted = false,
  badge,
  disabled = false,
  className,
}: Omit<PricingCardProps, "state" | "onRetry">) {
  if (loading)
    return (
      <div
        data-slot="pricing-card"
        data-portal="https://mzizi.dev/components/pricing-card"
        role="article"
        data-loading
        className="animate-pulse space-y-3 rounded-[var(--radius-lg,14px)] bg-card p-4 shadow-soft"
      >
        <div className="h-4 w-2/3 rounded bg-muted" />
        <div className="h-3 w-full rounded bg-muted" />
        <div className="h-3 w-1/2 rounded bg-muted" />
      </div>
    )

  return (
    <Card
      data-slot="pricing-card"
      role="article"
      className={cn("relative flex flex-col", highlighted && "ring-2 ring-primary", className)}
    >
      {badge && (
        <div className="absolute -top-3 left-1/2 -translate-x-1/2">
          <Badge variant={highlighted ? "default" : "secondary"} className="whitespace-nowrap">
            {badge}
          </Badge>
        </div>
      )}
      <CardHeader className="text-center">
        <CardTitle className="text-lg">{name}</CardTitle>
        {description && <p className="text-sm text-muted-foreground">{description}</p>}
        <div className="mt-4">
          <span className="text-4xl font-bold">{price}</span>
          {period && <span className="text-sm text-muted-foreground">{period}</span>}
        </div>
      </CardHeader>
      <CardContent className="flex flex-1 flex-col">
        <Separator className="mb-4" />
        {features.length > 0 ? (
          <ul className="flex-1 space-y-2.5">
            {features.map((feature) => (
              <li key={feature} className="flex items-start gap-2 text-sm">
                <Check className="mt-0.5 size-4 shrink-0 text-status-success-text" />
                <span>{feature}</span>
              </li>
            ))}
          </ul>
        ) : (
          // The button stays at the bottom of the card.
          <div className="flex-1" />
        )}
        <div className="mt-6">
          <Button
            variant={highlighted ? "default" : "outline"}
            className="w-full"
            disabled={disabled}
            onClick={onSelect}
            asChild={!!href}
          >
            {href ? <a href={href}>{buttonText}</a> : buttonText}
          </Button>
        </div>
      </CardContent>
    </Card>
  )
}

export { PricingCard }
export type { PricingCardProps }
