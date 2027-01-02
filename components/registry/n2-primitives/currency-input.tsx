"use client"

import * as React from "react"
import { amountText, readAmount, requireCurrency } from "@/lib/money"
import { cn } from "@/lib/utils"

interface CurrencyInputProps extends Omit<React.ComponentProps<"input">, "value" | "onChange"> {
  value?: number
  onChange?: (value: number) => void
  /** The currency's code or unit, written after each amount. Or pass `country`: there is no default. */
  currency?: string
  /** The country the amount is priced in, as two letters ("ZW"), where it has no currency of its own. Not the reader's. */
  country?: string
  onCurrencyChange?: (currency: string) => void
  /** The currencies to choose from. Required with `onCurrencyChange`: there is no default list. */
  currencies?: string[]
  placeholder?: string
}

function CurrencyInput({
  value,
  onChange,
  currency: currencyProp,
  country,
  onCurrencyChange,
  currencies,
  placeholder = "0.00",
  className,
  ...props
}: CurrencyInputProps) {
  const currency = requireCurrency(currencyProp, "currency-input", "currency", country)
  if (onCurrencyChange && !currencies?.length)
    throw new TypeError("currency-input: `onCurrencyChange` needs `currencies`, the list to choose from; there is no default.")
  const [typed, setTyped] = React.useState<string>()
  const handleChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const { text, amount } = readAmount(e.target.value)
    setTyped(text)
    onChange?.(amount)
  }

  return (
    <div
      data-slot="currency-input"
      data-portal="https://mzizi.dev/components/currency-input"
      className={cn(
        "flex h-12 items-center rounded-full border border-border-control bg-input/30 transition-colors focus-within:border-ring focus-within:ring-[3px] focus-within:ring-ring/50",
        className
      )}
    >
      {onCurrencyChange ? (
        <select
          value={currency}
          onChange={(e) => onCurrencyChange(e.target.value)}
          className="h-full rounded-l-full border-r border-border bg-transparent px-3 text-xs font-bold outline-none"
          aria-label="Currency"
        >
          {currencies?.map((c) => (
            <option key={c} value={c}>
              {c}
            </option>
          ))}
        </select>
      ) : (
        <span className="flex h-full items-center border-r border-border px-3 text-xs font-bold text-muted-foreground">
          {currency}
        </span>
      )}
      <input
        type="text"
        inputMode="decimal"
        value={amountText(typed ?? (value === 0 ? "0" : undefined), value)}
        onChange={handleChange}
        placeholder={placeholder}
        className="h-full flex-1 bg-transparent px-3 text-right font-mono text-sm outline-none placeholder:text-muted-foreground"
        aria-label={`Amount in ${currency}`}
        {...props}
      />
    </div>
  )
}

export { CurrencyInput }
export type { CurrencyInputProps }
