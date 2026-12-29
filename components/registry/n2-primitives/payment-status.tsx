/**
 * PaymentStatus (React) — how a payment is doing, in words and a picture, in a
 * live region a screen reader hears. Six states, and one rule: a payment nobody
 * could confirm is never shown as failed, because a person who reads "failed"
 * pays again. A word that is no state is that one, for the same reason.
 *
 * `children` is more about the payment (an order summary) and is not read out
 * when the state changes. `actions` is what a person can do next.
 *
 * It carries no class: the look is in `styles/pattern/mzizi-payment.css`, which
 * an app loads once.
 *
 * Implements contract `ui/payment-status` beside `payment-status.astro`, with
 * the same markup.
 */
import type { ReactNode } from "react"

import { Icon } from "@/components/ui/site-icon"
import {
  PAYMENT_STATES,
  headingTag,
  paymentState,
  type PaymentState,
} from "@/lib/payment-parts"

interface PaymentStatusProps {
  state: PaymentState
  /** The heading, in the reader's language. Without it, the state's own in English. */
  title?: string
  /** The sentence under it. Without it, the state's own in English; "" for none. */
  message?: string
  /** The id the heading's is built from. */
  id?: string
  headingLevel?: 2 | 3 | 4
  children?: ReactNode
  actions?: ReactNode
}

const has = (node: ReactNode) => node !== undefined && node !== null && node !== false

function PaymentStatus({
  state: word,
  title,
  message,
  id = "payment-status",
  headingLevel = 2,
  children,
  actions,
}: PaymentStatusProps) {
  const state = paymentState(word)
  const words = PAYMENT_STATES[state]
  const sentence = message ?? words.message
  const H = headingTag(headingLevel)
  return (
    <section data-slot="payment-status" data-state={state} aria-labelledby={`${id}-title`}>
      <div data-slot="payment-status-words" role="status" aria-live="polite" aria-atomic="true">
        <span data-slot="payment-status-mark">
          <Icon name={words.icon} />
        </span>
        <H data-slot="payment-status-title" id={`${id}-title`} tabIndex={-1}>
          {title ?? words.title}
        </H>
        {sentence && <p data-slot="payment-status-message">{sentence}</p>}
      </div>
      {has(children) && <div data-slot="payment-status-details">{children}</div>}
      {has(actions) && <div data-slot="payment-status-actions">{actions}</div>}
    </section>
  )
}

export { PaymentStatus, type PaymentStatusProps }
