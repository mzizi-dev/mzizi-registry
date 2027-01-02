/**
 * Invoice (React) — what is owed, to whom, for what and by when: its number, its
 * state in a word, its dates, who it is from and to, the lines and the total, and
 * what is still to pay. It prints: black on white, without its buttons.
 *
 * A receipt (`payment-receipt`) says a payment was made; this asks for one. It
 * adds nothing up and knows no tax rule: every line and amount is the app's.
 *
 * It carries no class: the look is in `styles/pattern/mzizi-payment.css`, which
 * an app loads once.
 *
 * Implements contract `ui/invoice` beside `invoice.astro`, with the same markup.
 */
import type { ReactNode } from "react"

import { Money } from "@/components/ui/app-money"
import { OrderSummary } from "@/components/ui/order-summary"
import {
  INVOICE_STATES,
  headingTag,
  invoiceState,
  type InvoiceParty,
  type InvoiceState,
  type OrderLine,
} from "@/lib/payment-parts"

interface InvoiceProps {
  /** The heading. */
  title: string
  number: string
  /** Where it stands. A state this does not know is not drawn. */
  state?: InvoiceState
  /** The state's word, in the reader's language. Without it, the state's own in English. */
  stateLabel?: string
  /** When it was made out, for machines: an ISO 8601 date. */
  date: string
  /** The same date for the reader. */
  dateText: string
  /** When it is to be paid by, for machines. */
  due?: string
  /** The same date for the reader. The date is drawn when both are given. */
  dueText?: string
  from: InvoiceParty
  to: InvoiceParty
  /** More facts, in order, such as an order number. */
  details?: { label: string; value: string }[]
  lines: OrderLine[]
  /** What it comes to, in the currency's minor unit, as an integer. */
  totalMinor: number
  /** What is still to pay, when that is not the total. */
  owedMinor?: number
  /** An ISO 4217 code. Or pass `country`: there is no default. */
  currency?: string
  /** The country the amount is priced in, as two letters ("ZW"), where it has no currency of its own. Not the reader's. */
  country?: string
  /** A BCP 47 locale ("en-ZW", "sn-ZW"). Or pass `country`: there is no default. */
  locale: string
  /** A sentence under it, such as how to pay. */
  note?: string
  /** The heading over the lines. */
  linesTitle?: string
  numberLabel?: string
  dateLabel?: string
  dueLabel?: string
  fromLabel?: string
  toLabel?: string
  totalLabel?: string
  owedLabel?: string
  /** The id the headings' are built from. */
  id?: string
  headingLevel?: 2 | 3
  /** What a person can do next. Not printed. */
  actions?: ReactNode
}

function Invoice({
  title,
  number,
  state: word,
  stateLabel,
  date,
  dateText,
  due,
  dueText,
  from,
  to,
  details = [],
  lines,
  totalMinor,
  owedMinor,
  currency,
  country,
  locale,
  note,
  linesTitle,
  numberLabel = "Invoice number",
  dateLabel = "Date",
  dueLabel = "Pay by",
  fromLabel = "From",
  toLabel = "To",
  totalLabel,
  owedLabel = "Still to pay",
  id = "invoice",
  headingLevel = 2,
  actions,
}: InvoiceProps) {
  const state = invoiceState(word)
  const H = headingTag(headingLevel)
  const parties = [
    { key: "from", label: fromLabel, party: from },
    { key: "to", label: toLabel, party: to },
  ]
  return (
    <section data-slot="invoice" data-state={state} aria-labelledby={`${id}-title`}>
      <div data-slot="invoice-head">
        <H data-slot="invoice-title" id={`${id}-title`}>
          {title}
        </H>
        {state && <span data-slot="payment-tag">{stateLabel ?? INVOICE_STATES[state]}</span>}
      </div>
      <dl data-slot="invoice-facts">
        <div data-slot="invoice-fact">
          <dt>{numberLabel}</dt>
          <dd>
            <span data-slot="invoice-number">{number}</span>
          </dd>
        </div>
        <div data-slot="invoice-fact">
          <dt>{dateLabel}</dt>
          <dd>
            <time dateTime={date}>{dateText}</time>
          </dd>
        </div>
        {due && dueText && (
          <div data-slot="invoice-fact">
            <dt>{dueLabel}</dt>
            <dd>
              <time dateTime={due}>{dueText}</time>
            </dd>
          </div>
        )}
        {details.map((d) => (
          <div key={d.label} data-slot="invoice-fact">
            <dt>{d.label}</dt>
            <dd>{d.value}</dd>
          </div>
        ))}
      </dl>
      <dl data-slot="invoice-parties">
        {parties.map(({ key, label, party }) => (
          <div key={key} data-slot="invoice-party">
            <dt>{label}</dt>
            <dd>
              <span data-slot="invoice-party-name">{party.name}</span>
              {(party.lines ?? []).map((line, i) => (
                <span key={i} data-slot="invoice-party-line">
                  {line}
                </span>
              ))}
            </dd>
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
      {owedMinor !== undefined && (
        <dl data-slot="invoice-owed">
          <div data-slot="invoice-owed-row">
            <dt>{owedLabel}</dt>
            <dd>
              <Money amountMinor={owedMinor} currency={currency} country={country} locale={locale} />
            </dd>
          </div>
        </dl>
      )}
      {note && <p data-slot="invoice-note">{note}</p>}
      {actions !== undefined && actions !== null && actions !== false && (
        <div data-slot="invoice-actions">{actions}</div>
      )}
    </section>
  )
}

export { Invoice, type InvoiceProps }
