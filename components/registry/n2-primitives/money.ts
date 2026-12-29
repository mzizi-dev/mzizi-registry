/**
 * Money, provider-neutral (mzizi-registry#569): an amount in minor units plus
 * an ISO 4217 currency code, formatted for a locale with `Intl.NumberFormat`.
 *
 * Installs to lib/money.ts. Framework-free (no React, no `@/` import), so the
 * Astro and React builds of `app/money` and `app/plan-summary` and any server
 * share it.
 *
 * THE RULE. There is no default currency and no default locale: the caller
 * always passes both, because the platform cannot know what a business
 * charges in or where its reader is. Amounts are integers in the currency's
 * minor unit (cents for USD, none for JPY, fils for KWD), never floats, so
 * nothing is lost to rounding; the decimal is placed by the currency's own
 * digits from ISO 4217. A code that is not three capital letters is refused
 * (RangeError) rather than shown wrongly.
 *
 * The digits are a table here and not `Intl`'s answer: `Intl` gives the digits
 * a currency is usually WRITTEN with, which is 0 for COP, PKR or SOS in some
 * engines and 2 in others, so the same amount could read a hundred times too
 * large. The Rust build (`money.rs`) has the same table.
 */

/** An amount of money: integer minor units and an ISO 4217 code. */
export interface Money {
  /** The amount in the currency's minor unit, as an integer (1250 = 12.50 USD). */
  amountMinor: number | bigint
  /** An ISO 4217 code: three capital letters ("USD", "ZWG", "ZAR", "KES"). */
  currency: string
}

/** How the currency is shown. */
export type CurrencyDisplay = "symbol" | "narrowSymbol" | "code" | "name"

/** Whether `code` is a well-formed ISO 4217 code (three capital letters). */
export function isCurrencyCode(code: unknown): code is string {
  return typeof code === "string" && /^[A-Z]{3}$/.test(code)
}

function assertMoney(money: Money): void {
  if (!isCurrencyCode(money.currency))
    throw new RangeError(`money: "${String(money.currency)}" is not an ISO 4217 currency code (three capital letters)`)
  const a = money.amountMinor
  if (typeof a === "number" ? !Number.isSafeInteger(a) : typeof a !== "bigint")
    throw new RangeError(`money: amountMinor must be an integer number of minor units, not ${String(a)}`)
}

/**
 * The currency a component was given, or a clear error when it was given none.
 * For the older components that take a price only sometimes, or write an amount
 * and its unit side by side: a missing currency stops the render with the name
 * of the component and the prop, and is never replaced by a guess.
 */
export function requireCurrency(currency: string | null | undefined, component: string, prop = "currency"): string {
  if (typeof currency === "string" && currency.trim() !== "") return currency
  throw new TypeError(`${component}: \`${prop}\` is missing. Pass the currency the amount is in; there is no default.`)
}

/** Codes whose minor unit is not two digits, from ISO 4217. */
const MINOR_DIGITS: Readonly<Record<string, number>> = {
  BHD: 3, BIF: 0, CLF: 4, CLP: 0, DJF: 0, GNF: 0, IQD: 3, ISK: 0, JOD: 3,
  JPY: 0, KMF: 0, KRW: 0, KWD: 3, LYD: 3, OMR: 3, PYG: 0, RWF: 0, TND: 3,
  UGX: 0, UYI: 0, UYW: 4, VND: 0, VUV: 0, XAF: 0, XOF: 0, XPF: 0,
}

/** The number of minor-unit digits a currency uses (2 for USD, 0 for JPY, 3 for KWD). */
export function currencyDigits(currency: string): number {
  if (!isCurrencyCode(currency))
    throw new RangeError(`money: "${currency}" is not an ISO 4217 currency code (three capital letters)`)
  return MINOR_DIGITS[currency] ?? 2
}

/**
 * The amount as an exact decimal string in major units ("12.50", "-0.05",
 * "1235"), built from the integer, never through a float. It is the
 * machine-readable value (`<data value>`) and what `formatMoney` formats.
 */
export function moneyValue(money: Money): string {
  assertMoney(money)
  const digits = currencyDigits(money.currency)
  const n = BigInt(money.amountMinor)
  const negative = n < BigInt(0)
  const abs = (negative ? -n : n).toString().padStart(digits + 1, "0")
  const major = digits === 0 ? abs : `${abs.slice(0, -digits)}.${abs.slice(-digits)}`
  return negative ? `-${major}` : major
}

/**
 * Format money for a locale: `formatMoney({ amountMinor: 1250, currency: "USD" }, "en-ZW")`
 * → "US$12.50". Both the currency and the locale are required.
 */
export function formatMoney(money: Money, locale: string, display: CurrencyDisplay = "symbol"): string {
  const value = moneyValue(money)
  const digits = currencyDigits(money.currency)
  const format = new Intl.NumberFormat(locale, {
    style: "currency",
    currency: money.currency,
    currencyDisplay: display,
    minimumFractionDigits: digits,
    maximumFractionDigits: digits,
  })
  // A decimal string keeps the exact value (Intl.NumberFormat v3).
  return format.format(value as unknown as number)
}

/**
 * Display-only adapter for legacy ticket controls, whose prices are expressed
 * in major units. Do not use for payment arithmetic. Preserve a malformed
 * currency label rather than silently displaying the amount in another unit.
 */
export function formatTicketPrice(amount: number, currency: string, locale: string | undefined): string {
  const code = currency.trim().toUpperCase()
  if (!isCurrencyCode(code)) {
    return [code, new Intl.NumberFormat(locale).format(amount)].filter(Boolean).join(" ")
  }
  return new Intl.NumberFormat(locale, { style: "currency", currency: code }).format(amount)
}

/**
 * What a person has typed into an amount field: the text to keep in the field, and
 * the number it stands for. The text keeps a dot that has no digit after it yet, and
 * a last zero, which a number cannot hold ("12." and "12.50" are 12 and 12.5).
 */
export function readAmount(raw: string): { text: string; amount: number } {
  const [whole = "", ...rest] = raw.replace(/[^0-9.]/g, "").split(".")
  const text = rest.length ? `${whole}.${rest.join("")}` : whole
  return { text, amount: Number.parseFloat(text) || 0 }
}

/**
 * The text an amount field shows: what was typed while it still stands for the
 * amount, and the amount itself once the app has set another.
 */
export function amountText(typed: string | undefined, amount: number | undefined): string {
  if (typed !== undefined && readAmount(typed).amount === (amount ?? 0)) return typed
  return amount ? String(amount) : ""
}
