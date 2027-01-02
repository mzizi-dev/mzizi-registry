import * as React from "react"

import { Money } from "@/components/ui/app-money"
import { requireCurrency } from "@/lib/money"
import { headingTag, type OrderLine } from "@/lib/payment-parts"
import { cn } from "@/lib/utils"

/** @deprecated Pass `lines` with `amountMinor`. */
interface OrderSummaryItem {
  label: string
  amount: number
}

interface OrderSummaryProps {
  lines: OrderLine[]
  /** What is paid, in the currency's minor unit, as an integer. */
  totalMinor: number
  /** An ISO 4217 code. Or pass `country`: there is no default. */
  currency?: string
  /** The country the amounts are priced in, as two letters ("ZW"), where they have no currency of their own. Not the reader's. */
  country?: string
  /** A BCP 47 locale ("en-ZW", "sn-ZW"). Required: there is no default. */
  locale: string
  /** The heading. Leave it out where something round it already names it. */
  title?: string
  /** The word beside the total. */
  totalLabel?: string
  /** The id the heading's is built from. */
  id?: string
  headingLevel?: 2 | 3 | 4
}

/** @deprecated Amounts in major units as floats. The currency has no default. */
type LegacyOrderSummaryProps = {
  items: OrderSummaryItem[]
  total: number
  currency?: string
  country?: string
} & React.ComponentProps<"div">

/**
 * OrderSummary (React) — what a person pays for, line by line, and the total.
 * The whole order is in one currency, so amounts are integers in its minor unit
 * and two currencies cannot be mixed. It adds nothing up: the total is the one
 * the payment is made for, given by the app.
 *
 * Implements contract `ui/order-summary` beside `order-summary.astro`, with the
 * same markup and no class of its own: the look is in
 * `styles/pattern/mzizi-payment.css`, which an app loads once.
 *
 * An app that still passes `items` and `total` gets what it got before, in the
 * currency it names: there is no default.
 */
function OrderSummary(props: OrderSummaryProps | LegacyOrderSummaryProps) {
  return "lines" in props ? <Order {...props} /> : <LegacyOrder {...props} />
}

function Order({
  lines,
  totalMinor,
  currency,
  country,
  locale,
  title,
  totalLabel = "Total",
  id = "order-summary",
  headingLevel = 2,
}: OrderSummaryProps) {
  const H = headingTag(headingLevel)
  return (
    <section data-slot="order-summary" aria-labelledby={title ? `${id}-title` : undefined}>
      {title && (
        <H data-slot="order-summary-title" id={`${id}-title`}>
          {title}
        </H>
      )}
      <dl data-slot="order-summary-lines">
        {lines.map((line, i) => (
          <div key={i} data-slot="order-summary-line" data-kind={line.kind ?? "item"}>
            <dt>
              <span data-slot="order-summary-label">{line.label}</span>
              {line.detail && <span data-slot="order-summary-detail">{line.detail}</span>}
            </dt>
            <dd>
              <Money amountMinor={line.amountMinor} currency={currency} country={country} locale={locale} />
            </dd>
          </div>
        ))}
        <div data-slot="order-summary-total">
          <dt>{totalLabel}</dt>
          <dd>
            <Money amountMinor={totalMinor} currency={currency} country={country} locale={locale} />
          </dd>
        </div>
      </dl>
    </section>
  )
}

function LegacyOrder({
  items,
  total,
  currency: given,
  country,
  className,
  ...props
}: LegacyOrderSummaryProps) {
  const currency = requireCurrency(given, "order-summary", "currency", country)
  const formatter = new Intl.NumberFormat(undefined, { style: "currency", currency })

  return (
    <div
      data-slot="order-summary"
      data-portal="https://mzizi.dev/components/order-summary"
      className={cn("flex flex-col gap-3", className)}
      {...props}
    >
      {items.map((item) => (
        <div key={item.label} className="flex items-center justify-between text-sm">
          <span className="text-muted-foreground">{item.label}</span>
          <span className="text-foreground tabular-nums">{formatter.format(item.amount)}</span>
        </div>
      ))}
      <div className="h-px bg-border" role="separator" />
      <div className="flex items-center justify-between">
        <span className="text-sm font-semibold text-foreground">Total</span>
        <span className="text-base font-bold text-foreground tabular-nums">
          {formatter.format(total)}
        </span>
      </div>
    </div>
  )
}

export { OrderSummary, type OrderSummaryItem, type OrderSummaryProps }
