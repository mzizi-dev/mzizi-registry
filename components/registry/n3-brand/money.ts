/**
 * Money, provider-neutral (mzizi-registry#569): an amount in minor units plus
 * an ISO 4217 currency code, formatted for a locale with `Intl.NumberFormat`.
 *
 * Installs to lib/money.ts. Framework-free (no React, no `@/` import), so the
 * Astro and React builds of `app/money` and `app/plan-summary` and any server
 * share it.
 *
 * THE RULE. Nothing guesses a currency or a locale. An amount that has its own
 * currency keeps it, whoever reads it. Where it has none, the country it is
 * priced in says which (`currencyOf`): the one passed in, or the one the app
 * sells in (`setAppCountry`). With neither, a part stops and asks. Nothing is
 * ever converted: another sign on the same figures is another price. Amounts are integers in the currency's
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
 * The currency prices are set in, by country: a code, then the countries that use it, in ISO 3166's
 * two letters. From Unicode's CLDR 49, with two choices of our own. **Zimbabwe is US dollars**, which
 * is how prices are shown there (owner, 2027-01-02); CLDR puts ZWG first. Lesotho is its own loti
 * and not the rand beside it. `money.rs` has the same text, and a test holds the two together.
 */
const COUNTRIES =
  "AEDAE AFNAF ALLAL AMDAM AOAAO ARSAR AUDAUCCCXHMKINFNRTV AWGAW AZNAZ BAMBA BBDBB BDTBD BHDBH BIFBI BMDBM " +
  "BNDBN BOBBO BRLBR BSDBS BTNBT BWPBW BYNBY BZDBZ CADCA CDFCD CHFCHLI CLPCL CNYCN COPCO CRCCR CUPCU CVECV " +
  "CZKCZ DJFDJ DKKDKFOGL DOPDO DZDDZ EGPEG ERNER ETBET " +
  "EURADATAXBEBGBLCYDEEAEEESEUFIFRGFGPGRHRICIEITLTLULVMCMEMFMQMTNLPMPTRESISKSMTFVAXKYT FJDFJ FKPFK " +
  "GBPGBGGGSIMJETA GELGE GHSGH GIPGI GMDGM GNFGN GTQGT GYDGY HKDHK HNLHN HTGHT HUFHU IDRID ILSILPS INRIN " +
  "IQDIQ IRRIR ISKIS JMDJM JODJO JPYJP KESKE KGSKG KHRKH KMFKM KPWKP KRWKR KWDKW KYDKY KZTKZ LAKLA LBPLB " +
  "LKRLK LRDLR LSLLS LYDLY MADEHMA MDLMD MGAMG MKDMK MMKMM MNTMN MOPMO MRUMR MURMU MVRMV MWKMW MXNMX MYRMY " +
  "MZNMZ NADNA NGNNG NIONI NOKBVNOSJ NPRNP NZDCKNUNZPNTK OMROM PABPA PENPE PGKPG PHPPH PKRPK PLNPL PYGPY " +
  "QARQA RONRO RSDRS RUBRU RWFRW SARSA SBDSB SCRSC SDGSD SEKSE SGDSG SHPACSH SLESL SOSSO SRDSR SSPSS STNST " +
  "SYPSY SZLSZ THBTH TJSTJ TMTTM TNDTN TOPTO TRYTR TTDTT TWDTW TZSTZ UAHUA UGXUG " +
  "USDASBQDGECFMGUIOMHMPPRPWSVTCTLUMUSVGVIZW UYUUY UZSUZ VESVE VNDVN VUVVU WSTWS XAFCFCGCMGAGQTD " +
  "XCDAGAIDMGDKNLCMSVC XCGCWSX XOFBFBJCIGWMLNESNTG XPFNCPFWF YERYE ZARZA ZMWZM"

/** The currency prices are set in in a country ("ZW" is "USD"), or nothing for letters that are no country. */
export function currencyOf(country: string): string | undefined {
  const two = country.trim().toUpperCase()
  if (!/^[A-Z]{2}$/.test(two)) return undefined
  return COUNTRIES.split(" ")
    .find((row) => row.slice(3).match(/../g)?.includes(two))
    ?.slice(0, 3)
}

const APP_COUNTRY = Symbol.for("mzizi.country")
const shared = globalThis as { [APP_COUNTRY]?: string }

/**
 * The country the app sells in, for an app that sells in one: `setAppCountry("ZW")`, once, where
 * the app starts (on the server and in the browser). Every part then prices in that country's
 * currency where an amount has none of its own.
 *
 * It is the app's and never the reader's: a server answers many readers at once, and a price does
 * not change with who looks at it. So a second country is refused. An app that sells in several
 * passes `country` or `currency` with each amount. `null` takes the setting back, for a test.
 */
export function setAppCountry(country: string | null): void {
  if (country === null) {
    delete shared[APP_COUNTRY]
    return
  }
  const two = country.trim().toUpperCase()
  if (!currencyOf(two)) throw new RangeError(`money: "${country}" is not a country's two letters from ISO 3166, such as "ZW"`)
  if (shared[APP_COUNTRY] && shared[APP_COUNTRY] !== two)
    throw new Error(`money: the app's country is ${shared[APP_COUNTRY]} already. Pass \`country\` with each amount where there are several.`)
  shared[APP_COUNTRY] = two
}

/** The country `setAppCountry` was given, or nothing. */
export function appCountry(): string | undefined {
  return shared[APP_COUNTRY]
}

/** The locale with the country in it where it names none: "en" in Zimbabwe is "en-ZW". One that names a country keeps it. */
export function localeIn(locale: string, country?: string | null): string
export function localeIn(locale: string | undefined, country?: string | null): string | undefined
export function localeIn(locale: string | undefined, country: string | null | undefined = appCountry()): string | undefined {
  const two = country?.trim().toUpperCase()
  if (!locale || !two || !currencyOf(two)) return locale
  const parts = locale.split("-")
  const named = parts.slice(1).some((part) => /^([A-Za-z]{2}|[0-9]{3})$/.test(part))
  if (named || parts.some((part) => part.length === 1)) return locale
  return `${locale}-${two}`
}

/**
 * The currency a component shows an amount in: the one it was given, or its
 * country's, or the app's own country's. With none of them the render stops with
 * the name of the component and the prop. It is never replaced by a guess.
 */
export function requireCurrency(
  currency: string | null | undefined,
  component: string,
  prop = "currency",
  country?: string | null,
): string {
  if (typeof currency === "string" && currency.trim() !== "") return currency
  const where = country?.trim() || appCountry()
  const own = where && currencyOf(where)
  if (own) return own
  if (where)
    throw new RangeError(`${component}: "${where}" is not a country's two letters from ISO 3166, such as "ZW". Pass \`${prop}\`, or a country.`)
  throw new TypeError(`${component}: \`${prop}\` is missing. Pass the currency the amount is in, or the \`country\` it is priced in; there is no default.`)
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
