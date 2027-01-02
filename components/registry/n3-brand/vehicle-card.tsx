import * as React from "react"
import { requireCurrency } from "@/lib/money"
import { cn } from "@/lib/utils"
import { BadgeCheck, Star } from "@/lib/icons"

interface VehicleCardProps extends React.ComponentProps<"div"> {
  name: string
  type: string
  image?: string
  seats?: number
  rating?: number
  pricePerDay?: string
  /** The currency's code. With `pricePerDay`, pass this or `country`: there is no default. */
  currency?: string
  /** The country the amount is priced in, as two letters ("ZW"), where it has no currency of its own. Not the reader's. */
  country?: string
  available?: boolean
  driverName?: string
  verified?: boolean
  onBook?: () => void
}

function VehicleCard({
  name,
  type,
  image,
  seats,
  rating,
  pricePerDay,
  currency,
  country,
  available = true,
  driverName,
  verified,
  onBook,
  className,
  ...props
}: VehicleCardProps) {
  return (
    <div
      data-slot="vehicle-card"
      data-portal="https://mzizi.dev/components/vehicle-card"
      role="article"
      className={cn(
        "overflow-hidden rounded-[var(--radius-lg,14px)] shadow-soft bg-card",
        className
      )}
      {...props}
    >
      {image && (
        <div className="aspect-video bg-muted">
          <img src={image} alt={name} className="size-full object-cover" />
        </div>
      )}
      <div className="p-4">
        <div className="flex items-start justify-between">
          <div>
            <div className="text-sm font-medium">{name}</div>
            <div className="text-xs text-muted-foreground">
              {type}
              {seats ? ` · ${seats} seats` : ""}
            </div>
          </div>
          {rating !== undefined && (
            <span className="inline-flex items-center gap-2 text-xs font-medium text-gold-text">
              <Star className="size-4 fill-current" aria-hidden="true" />
              <span className="sr-only">Rating</span>
              {rating.toFixed(1)}
            </span>
          )}
        </div>
        {driverName && (
          <div className="mt-2 flex items-center gap-2 text-xs text-muted-foreground">
            <span>{driverName}</span>
            {verified && (
              <span className="text-gold-text">
                <BadgeCheck className="size-4" aria-hidden="true" />
                <span className="sr-only">Verified</span>
              </span>
            )}
          </div>
        )}
        <div className="mt-3 flex items-center justify-between">
          {pricePerDay && (
            <div>
              <span className="text-sm font-bold">
                {pricePerDay} {requireCurrency(currency, "vehicle-card", "currency", country)}
              </span>
              <span className="text-xs text-muted-foreground"> /day</span>
            </div>
          )}
          {onBook && (
            <button
              onClick={onBook}
              disabled={!available}
              className="h-control-lg pointer-coarse:h-touch-min rounded-full bg-primary px-4 text-xs font-medium text-primary-foreground disabled:opacity-50"
            >
              {available ? "Book" : "Unavailable"}
            </button>
          )}
        </div>
      </div>
    </div>
  )
}

export { VehicleCard }
export type { VehicleCardProps }
