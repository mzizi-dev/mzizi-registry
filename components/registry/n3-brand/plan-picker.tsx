/**
 * PlanPicker (React) — which plan a person wants: each with its name, who it is
 * for, its price and what it includes. It is a <fieldset> of radio buttons, to
 * stand inside the app's own <form>, so it works with no script: the form sends
 * the plan's id. None is chosen unless the app says so, and none is pushed: a
 * word beside a plan ("Your plan") is the app's.
 *
 * Prices are integers in the minor unit of one currency, which the app passes
 * with the locale: there is no default for either.
 *
 * It carries no class: the look is in `styles/pattern/mzizi-payment.css`, which
 * an app loads once.
 *
 * Implements contract `ui/plan-picker` beside `plan-picker.astro`, with the same
 * markup. The radio buttons are uncontrolled: read the choice from the form, or
 * listen for `change` on it.
 */
import { Money } from "@/components/ui/app-money"
import { Icon } from "@/components/ui/site-icon"
import { PLAN_PER, type PlanInterval, type PlanOption } from "@/lib/payment-parts"

interface PlanPickerProps {
  /** The question it asks. */
  legend: string
  plans: PlanOption[]
  /** An ISO 4217 code for every price. Or pass `country`: there is no default. */
  currency?: string
  /** The country the amount is priced in, as two letters ("ZW"), where it has no currency of its own. Not the reader's. */
  country?: string
  /** A BCP 47 locale ("en-ZW", "sn-ZW"). Or pass `country`: there is no default. */
  locale: string
  /** The plan's name in the form. */
  name?: string
  /** The id of the plan that is chosen already. None is, unless it is given. */
  selected?: string
  /** What is wrong with the choice. */
  error?: string
  /** The words after a price ("per month"), in the reader's language. */
  per?: Partial<Record<PlanInterval, string>>
  /** The id the parts' are built from. */
  id?: string
}

function PlanPicker({
  legend,
  plans,
  currency,
  country,
  locale,
  name = "plan",
  selected,
  error,
  per = {},
  id = "plan",
}: PlanPickerProps) {
  return (
    <fieldset data-slot="plan-picker" aria-describedby={error ? `${id}-error` : undefined}>
      <legend data-slot="plan-picker-legend">{legend}</legend>
      {error && (
        <p data-slot="payment-error" id={`${id}-error`}>
          {error}
        </p>
      )}
      <div data-slot="plan-picker-list">
        {plans.map((plan, i) => {
          const features = plan.features ?? []
          return (
            <div key={plan.id} data-slot="plan-option">
              <label data-slot="plan-option-choice">
                <input
                  type="radio"
                  name={name}
                  value={plan.id}
                  required
                  defaultChecked={plan.id === selected}
                  aria-describedby={features.length ? `${id}-${i}-features` : undefined}
                />
                <span data-slot="plan-option-text">
                  <span data-slot="plan-option-label">{plan.label}</span>
                  {plan.tag && <span data-slot="payment-tag">{plan.tag}</span>}
                  {plan.note && <span data-slot="plan-option-note">{plan.note}</span>}
                  {plan.priceText ? (
                    <span data-slot="plan-option-price">{plan.priceText}</span>
                  ) : plan.amountMinor !== undefined ? (
                    <span data-slot="plan-option-price">
                      <Money amountMinor={plan.amountMinor} currency={currency} country={country} locale={locale} />
                      {plan.interval && (
                        <span data-slot="plan-option-per">
                          {per[plan.interval] ?? PLAN_PER[plan.interval]}
                        </span>
                      )}
                    </span>
                  ) : null}
                </span>
              </label>
              {features.length > 0 && (
                <ul data-slot="plan-option-features" id={`${id}-${i}-features`}>
                  {features.map((feature) => (
                    <li key={feature}>
                      <Icon name="check" />
                      <span>{feature}</span>
                    </li>
                  ))}
                </ul>
              )}
            </div>
          )
        })}
      </div>
    </fieldset>
  )
}

export { PlanPicker, type PlanPickerProps }
