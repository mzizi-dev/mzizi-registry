/**
 * PaymentReceipt (React) — what a person keeps after paying: its reference, when
 * it was paid, what else they may want to see, what it was for and the total. It
 * prints: black on white, without its buttons.
 *
 * The date is two texts, one for machines and one for the reader, because only
 * the app knows the reader's time zone.
 *
 * It carries no class: the look is in `styles/pattern/mzizi-payment.css`, which
 * an app loads once.
 *
 * Implements contract `ui/payment-receipt` beside `payment-receipt.astro`, with
 * the same markup.
 */
import type { ReactNode } from "react"

import { OrderSummary } from "@/components/ui/order-summary"
import { headingTag, type OrderLine } from "@/lib/payment-parts"

interface PaymentReceiptProps {
  /** The heading. */
  title: string
  /** The reference a person gives when they ask about the payment. */
  reference: string
  /** When it was paid, for machines: an ISO 8601 date, or date and time with its offset. */
  date: string
  /** The same moment for the reader, in their language and time zone. */
  dateText: string
  lines: OrderLine[]
  /** What was paid, in the currency's minor unit, as an integer. */
  totalMinor: number
  /** An ISO 4217 code. Or pass `country`: there is no default. */
  currency?: string
  /** The country the amount is priced in, as two letters ("ZW"), where it has no currency of its own. Not the reader's. */
  country?: string
  /** A BCP 47 locale ("en-ZW", "sn-ZW"). Or pass `country`: there is no default. */
  locale: string
  /** More facts, in order, such as who was paid and how. */
  details?: { label: string; value: string }[]
  /** The heading over what was paid for. */
  linesTitle?: string
  referenceLabel?: string
  dateLabel?: string
  totalLabel?: string
  /** The id the headings' are built from. */
  id?: string
  headingLevel?: 2 | 3
  /** What a person can do next. Not printed. */
  actions?: ReactNode
}

function PaymentReceipt({
  title,
  reference,
  date,
  dateText,
  lines,
  totalMinor,
  currency,
  country,
  locale,
  details = [],
  linesTitle,
  referenceLabel = "Reference",
  dateLabel = "Date",
  totalLabel,
  id = "payment-receipt",
  headingLevel = 2,
  actions,
}: PaymentReceiptProps) {
  const H = headingTag(headingLevel)
  return (
    <section data-slot="payment-receipt" aria-labelledby={`${id}-title`}>
      <H data-slot="payment-receipt-title" id={`${id}-title`}>
        {title}
      </H>
      <dl data-slot="payment-receipt-facts">
        <div data-slot="payment-receipt-fact">
          <dt>{referenceLabel}</dt>
          <dd>
            <span data-slot="payment-receipt-reference">{reference}</span>
          </dd>
        </div>
        <div data-slot="payment-receipt-fact">
          <dt>{dateLabel}</dt>
          <dd>
            <time dateTime={date}>{dateText}</time>
          </dd>
        </div>
        {details.map((d) => (
          <div key={d.label} data-slot="payment-receipt-fact">
            <dt>{d.label}</dt>
            <dd>{d.value}</dd>
          </div>
        ))}
      </dl>
      <OrderSummary
        title={linesTitle}
        lines={lines}
        totalMinor={totalMinor}
        currency={currency} country={country}
        locale={locale}
        totalLabel={totalLabel}
        id={`${id}-lines`}
        headingLevel={headingLevel === 3 ? 4 : 3}
      />
      {actions !== undefined && actions !== null && actions !== false && (
        <div data-slot="payment-receipt-actions">{actions}</div>
      )}
    </section>
  )
}

export { PaymentReceipt, type PaymentReceiptProps }
