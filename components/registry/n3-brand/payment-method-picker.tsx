/**
 * PaymentMethodPicker (React) — how a person wants to pay. The app passes the
 * methods in the order it wants; this names none and chooses none. It is a
 * <fieldset> of radio buttons and a phone number field, to stand inside the
 * app's own <form>, so it works with no script: the form sends the method's id
 * and the number.
 *
 * The phone number field is always in the page when a method needs one, and the
 * stylesheet shows it while such a method is chosen. The browser asks for the
 * number only where every method needs it, so the server checks it too.
 *
 * It carries no class: the look is in `styles/pattern/mzizi-payment.css`, which
 * an app loads once.
 *
 * Implements contract `ui/payment-method-picker` beside
 * `payment-method-picker.astro`, with the same markup.
 */
import { Icon } from "@/components/ui/site-icon"
import { safeHref } from "@/lib/markdown-parse"
import type { PaymentMethod, PhoneField } from "@/lib/payment-parts"

interface PaymentMethodPickerProps {
  /** The question it asks. */
  legend: string
  methods: PaymentMethod[]
  /** The method's name in the form. */
  name?: string
  /** The id of the method that is chosen already. None is, unless it is given. */
  selected?: string
  /** What is wrong with the choice. */
  error?: string
  /** The phone number field, drawn when a method needs one. */
  phone?: PhoneField
  /** Said in place of the methods when there are none. */
  emptyMessage?: string
  /** The id the parts' are built from. */
  id?: string
}

function PaymentMethodPicker({
  legend,
  methods,
  name = "method",
  selected,
  error,
  phone = {},
  emptyMessage = "There is no way to pay here yet.",
  id = "payment-method",
}: PaymentMethodPickerProps) {
  const phoneId = `${id}-phone`
  const asksPhone = methods.some((m) => m.needsPhone)
  const always = methods.every((m) => m.needsPhone)
  const described = [phone.hint && `${phoneId}-hint`, phone.error && `${phoneId}-error`]
    .filter(Boolean)
    .join(" ")
  return (
    <fieldset
      data-slot="payment-method-picker"
      aria-describedby={error ? `${id}-error` : undefined}
    >
      <legend data-slot="payment-method-legend">{legend}</legend>
      {error && (
        <p data-slot="payment-error" id={`${id}-error`}>
          {error}
        </p>
      )}
      {methods.length === 0 && <p data-slot="payment-method-empty">{emptyMessage}</p>}
      {methods.length > 0 && (
        <div data-slot="payment-method-list">
          {methods.map((m) => {
            // An address that is not a web address is never loaded.
            const image = m.image ? safeHref(m.image) : null
            return (
              <label key={m.id} data-slot="payment-method">
                <input
                  type="radio"
                  name={name}
                  value={m.id}
                  required
                  defaultChecked={m.id === selected}
                  data-phone={m.needsPhone ? "" : undefined}
                />
                {(image || m.icon) && (
                  <span data-slot="payment-method-mark">
                    {image ? (
                      <img src={image} alt="" width="28" height="28" />
                    ) : (
                      m.icon && <Icon name={m.icon} />
                    )}
                  </span>
                )}
                <span data-slot="payment-method-text">
                  <span data-slot="payment-method-label">{m.label}</span>
                  {m.note && <span data-slot="payment-method-note">{m.note}</span>}
                </span>
              </label>
            )
          })}
        </div>
      )}
      {asksPhone && (
        <div data-slot="payment-phone" data-when={always ? "always" : "chosen"}>
          <label data-slot="payment-phone-label" htmlFor={phoneId}>
            {phone.label ?? "Phone number"}
          </label>
          {phone.hint && (
            <p data-slot="payment-phone-hint" id={`${phoneId}-hint`}>
              {phone.hint}
            </p>
          )}
          <input
            data-slot="payment-phone-input"
            id={phoneId}
            type="tel"
            name={phone.name ?? "phone"}
            autoComplete="tel"
            defaultValue={phone.value || undefined}
            required={always}
            aria-describedby={described || undefined}
            aria-invalid={phone.error ? "true" : undefined}
          />
          {phone.error && (
            <p data-slot="payment-error" id={`${phoneId}-error`}>
              {phone.error}
            </p>
          )}
        </div>
      )}
    </fieldset>
  )
}

export { PaymentMethodPicker, type PaymentMethodPickerProps }
