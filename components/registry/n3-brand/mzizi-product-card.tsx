import * as React from "react"

import { requireCurrency } from "@/lib/money"
import { cn } from "@/lib/utils"

function ProductCard({
  title,
  image,
  price,
  currency: given,
  country,
  originalPrice,
  badge,
  className,
  ...props
}: {
  title: string
  image: string
  price: number
  /** An ISO 4217 code. Or pass `country`: there is no default. */
  currency?: string
  /** The country the amount is priced in, as two letters ("ZW"), where it has no currency of its own. Not the reader's. */
  country?: string
  originalPrice?: number
  badge?: string
} & React.ComponentProps<"div">) {
  const currency = requireCurrency(given, "mzizi-product-card", "currency", country)
  const formatter = new Intl.NumberFormat(undefined, { style: "currency", currency })

  return (
    <div
      data-slot="product-card"
      className={cn(
        "group/product flex flex-col overflow-hidden rounded-2xl bg-card text-card-foreground shadow-soft transition-shadow hover:ring-1 hover:ring-border",
        className
      )}
      {...props}
    >
      <div className="relative aspect-square overflow-hidden bg-muted">
        <img
          src={image}
          alt={title}
          className="size-full object-cover"
        />
        {badge && (
          <span className="absolute top-3 left-3 rounded-4xl bg-primary px-2.5 py-0.5 text-xs font-medium text-primary-foreground">
            {badge}
          </span>
        )}
      </div>
      <div className="flex flex-col gap-2 p-4">
        <h3 className="line-clamp-2 text-sm font-medium text-foreground">{title}</h3>
        <div className="flex items-baseline gap-2">
          <span className="text-base font-semibold text-foreground">{formatter.format(price)}</span>
          {originalPrice != null && originalPrice > price && (
            <span className="text-sm text-muted-foreground line-through">
              {formatter.format(originalPrice)}
            </span>
          )}
        </div>
      </div>
    </div>
  )
}

export { ProductCard }
