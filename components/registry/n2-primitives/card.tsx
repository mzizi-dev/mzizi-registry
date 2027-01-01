import * as React from "react"

import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   CARD — Layer 2 Primitive
   
   Nyuchi Frontend Architecture: Layer 2 (Primitives)
   
   Token compliance:
   ✅ Radius: rounded-[var(--radius-lg,14px)] — THE Nyuchi card radius
   ✅ Inner radius: rounded-[var(--radius-md,12px)] for header/footer corners
   ✅ Colors: uses semantic tokens (card, card-foreground, foreground)
   ✅ Edge: `edge` and `tone`, below. Never an edge on one side only
   ✅ data-slot: present on all sub-components
   
   The card is the most composed primitive in the system.
   Every brand component that shows content in a container
   ultimately renders a card.
   ═══════════════════════════════════════════════════════════════ */

/**
 * A card's edge. `lift` (the default): no line, a slight lift, which becomes a hairline
 * when a device asks for more contrast. `line`: a hairline all the way round. `line-lift`: both.
 */
type CardEdge = "lift" | "line" | "line-lift"
/** A palette colour for the whole hairline. Only where a card has to be told apart; most cards have none. */
type CardTone = keyof typeof cardTones

/* Complete literal class strings, so Tailwind generates every one. */
const cardTones = {
  cobalt: "[--card-tone:var(--color-cobalt)]",
  tanzanite: "[--card-tone:var(--color-tanzanite)]",
  malachite: "[--card-tone:var(--color-malachite)]",
  gold: "[--card-tone:var(--color-gold)]",
  terracotta: "[--card-tone:var(--color-terracotta)]",
  sodalite: "[--card-tone:var(--color-sodalite)]",
  copper: "[--card-tone:var(--color-copper)]",
  indigo: "[--card-tone:var(--color-indigo)]",
  savanna: "[--card-tone:var(--color-savanna)]",
  baobab: "[--card-tone:var(--color-baobab)]",
  sunset: "[--card-tone:var(--color-sunset)]",
  river: "[--card-tone:var(--color-river)]",
  hematite: "[--card-tone:var(--color-hematite)]",
  kalahari: "[--card-tone:var(--color-kalahari)]",
  ember: "[--card-tone:var(--exp-ember-ui)]",
  acacia: "[--card-tone:var(--exp-acacia-ui)]",
  fern: "[--card-tone:var(--exp-fern-ui)]",
  lagoon: "[--card-tone:var(--exp-lagoon-ui)]",
  storm: "[--card-tone:var(--exp-storm-ui)]",
  dusk: "[--card-tone:var(--exp-dusk-ui)]",
  protea: "[--card-tone:var(--exp-protea-ui)]",
} as const
const cardEdges = {
  lift: "shadow-soft",
  line: "ring-1 ring-border",
  "line-lift": "ring-1 ring-border shadow-soft",
} as const
/** The palette colour is mixed into the edge, so it stays as quiet as the plain one. */
const toned = "ring-1 ring-[color-mix(in_oklab,var(--card-tone)_60%,var(--border))]"
const edgeOf = (edge: CardEdge, tone?: CardTone) => cn(cardEdges[edge], tone && [toned, cardTones[tone]])

function Card({
  className,
  size = "default",
  edge = "lift",
  tone,
  loading = false,
  label = "This card",
  state,
  onRetry,
  children,
  ...props
}: React.ComponentProps<"div"> & {
  size?: "default" | "sm"
  edge?: CardEdge
  tone?: CardTone
  loading?: boolean
  /** What it is called where it couldn't be drawn: "<label> couldn't load" (default "This card"). */
  label?: string
  /** Draws the failed or the not found version: the request for what is in it went wrong. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
}) {
  // Built-in loading state — every component from L2 up renders its own skeleton
  if (loading) {
    return (
      <div
        data-slot="card"
        data-portal="https://mzizi.dev/components/card"
        data-loading
        className={cn(
          "group/card flex animate-pulse flex-col gap-4 overflow-hidden rounded-[var(--radius-lg,14px)] bg-card p-6 text-sm",
          edgeOf(edge, tone),
          size === "sm" && "gap-3 p-4",
          className
        )}
      >
        <div className="h-4 w-2/3 rounded bg-muted" />
        <div className="h-3 w-full rounded bg-muted" />
        <div className="h-3 w-4/5 rounded bg-muted" />
      </div>
    )
  }

  return (
    <div
      data-slot="card"
      data-size={size}
      data-edge={edge}
      data-tone={tone}
      className={cn(
        "group/card flex flex-col gap-6 overflow-hidden rounded-[var(--radius-lg,14px)] bg-card py-6 text-sm text-card-foreground has-[>img:first-child]:pt-0 data-[size=sm]:gap-4 data-[size=sm]:py-4 *:[img:first-child]:rounded-t-[var(--radius-md,12px)] *:[img:last-child]:rounded-b-[var(--radius-md,12px)]",
        edgeOf(edge, tone),
        className
      )}
      {...props}
    >
      <SectionErrorBoundary section={label} look="plain" state={state} onRetry={onRetry}>
        {children}
      </SectionErrorBoundary>
    </div>
  )
}

function CardHeader({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div
      data-slot="card-header"
      className={cn(
        "group/card-header @container/card-header grid auto-rows-min items-start gap-2 rounded-t-[var(--radius-md,12px)] px-6 group-data-[size=sm]/card:px-4 has-data-[slot=card-action]:grid-cols-[1fr_auto] has-data-[slot=card-description]:grid-rows-[auto_auto] [.border-b]:pb-6 group-data-[size=sm]/card:[.border-b]:pb-4",
        className
      )}
      {...props}
    />
  )
}

function CardTitle({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div data-slot="card-title" className={cn("text-base font-medium", className)} {...props} />
  )
}

function CardDescription({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div
      data-slot="card-description"
      className={cn("text-sm text-muted-foreground", className)}
      {...props}
    />
  )
}

function CardAction({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div
      data-slot="card-action"
      className={cn("col-start-2 row-span-2 row-start-1 self-start justify-self-end", className)}
      {...props}
    />
  )
}

function CardContent({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div
      data-slot="card-content"
      className={cn("px-6 group-data-[size=sm]/card:px-4", className)}
      {...props}
    />
  )
}

function CardFooter({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div
      data-slot="card-footer"
      className={cn(
        "flex items-center rounded-b-[var(--radius-md,12px)] px-6 group-data-[size=sm]/card:px-4 [.border-t]:pt-6 group-data-[size=sm]/card:[.border-t]:pt-4",
        className
      )}
      {...props}
    />
  )
}

export { Card, CardHeader, CardFooter, CardTitle, CardAction, CardDescription, CardContent }
