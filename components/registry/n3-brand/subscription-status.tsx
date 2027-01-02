/**
 * SubscriptionStatus (React) — how a person's plan is doing, in words and a
 * picture: on trial, active, a payment due, on hold, cancelled or ended, with
 * the date that matters next. One rule: a plan nobody could check is never shown
 * as ended, because a person who reads "ended" pays for a second one. A word
 * that is no state is that one, for the same reason.
 *
 * `app/plan-summary` says what the plan is and costs; this says how it is doing
 * and what to do. The app says which of its provider's answers is which state.
 *
 * It carries no class: the look is in `styles/pattern/mzizi-payment.css`, which
 * an app loads once.
 *
 * Implements contract `ui/subscription-status` beside `subscription-status.astro`,
 * with the same markup.
 */
import type { ReactNode } from "react"

import { Icon } from "@/components/ui/site-icon"
import {
  SUBSCRIPTION_STATES,
  headingTag,
  subscriptionState,
  type SubscriptionState,
} from "@/lib/payment-parts"

interface SubscriptionStatusProps {
  state: SubscriptionState
  /** The heading, in the reader's language. Without it, the state's own in English. */
  title?: string
  /** The sentence under it. Without it, the state's own in English; "" for none. */
  message?: string
  /** The date that matters next, for machines: an ISO 8601 date. */
  date?: string
  /** The same date for the reader. The date is drawn when both are given. */
  dateText?: string
  /** The word beside it. Without it, the state's own in English. */
  dateLabel?: string
  /** The id the heading's is built from. */
  id?: string
  headingLevel?: 2 | 3 | 4
  /** What a person can do next. */
  actions?: ReactNode
}

function SubscriptionStatus({
  state: word,
  title,
  message,
  date,
  dateText,
  dateLabel,
  id = "subscription-status",
  headingLevel = 2,
  actions,
}: SubscriptionStatusProps) {
  const state = subscriptionState(word)
  const words = SUBSCRIPTION_STATES[state]
  const sentence = message ?? words.message
  const beside = dateLabel ?? words.dateLabel
  const H = headingTag(headingLevel)
  return (
    <section data-slot="subscription-status" data-state={state} aria-labelledby={`${id}-title`}>
      <span data-slot="subscription-status-mark">
        <Icon name={words.icon} />
      </span>
      <div data-slot="subscription-status-words">
        <H data-slot="subscription-status-title" id={`${id}-title`}>
          {title ?? words.title}
        </H>
        {sentence && <p data-slot="subscription-status-message">{sentence}</p>}
        {date && dateText && (
          <p data-slot="subscription-status-date">
            {beside && `${beside} `}
            <time dateTime={date}>{dateText}</time>
          </p>
        )}
      </div>
      {actions !== undefined && actions !== null && actions !== false && (
        <div data-slot="subscription-status-actions">{actions}</div>
      )}
    </section>
  )
}

export { SubscriptionStatus, type SubscriptionStatusProps }
