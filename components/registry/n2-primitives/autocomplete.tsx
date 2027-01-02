"use client"

import * as React from "react"
import { Loader2 } from "@/lib/icons"

import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

interface AutocompleteProps extends Omit<React.ComponentProps<"input">, "value" | "onChange"> {
  value: string
  onChange: (value: string) => void
  onSearch?: (query: string) => void | Promise<void>
  suggestions?: string[]
  loading?: boolean
  /** Draws the failed or the not found version: the suggestions didn't come. What is typed still counts. */
  state?: "failed" | "missing"
  /** Asks for the suggestions again. Without it the failed version has no button. */
  onRetry?: () => void
}

function Autocomplete({
  className,
  value,
  onChange,
  onSearch,
  suggestions = [],
  loading = false,
  state,
  onRetry,
  placeholder,
  ...props
}: AutocompleteProps) {
  const [open, setOpen] = React.useState(false)
  const [activeIndex, setActiveIndex] = React.useState(-1)
  const rootRef = React.useRef<HTMLDivElement>(null)
  const inputRef = React.useRef<HTMLInputElement>(null)
  const listRef = React.useRef<HTMLUListElement>(null)

  React.useEffect(() => {
    if (value) {
      onSearch?.(value)
      setOpen(true)
    } else {
      setOpen(false)
    }
    setActiveIndex(-1)
  }, [value, onSearch])

  // Said only for something typed.
  const failed = !loading && !!state && value !== ""

  const handleSelect = React.useCallback(
    (suggestion: string) => {
      onChange(suggestion)
      setOpen(false)
      inputRef.current?.focus()
    },
    [onChange]
  )

  const handleKeyDown = React.useCallback(
    (e: React.KeyboardEvent) => {
      if (e.key === "Escape") setOpen(false)
      if (!open || failed || suggestions.length === 0) return

      if (e.key === "ArrowDown") {
        e.preventDefault()
        setActiveIndex((prev) => (prev + 1) % suggestions.length)
      } else if (e.key === "ArrowUp") {
        e.preventDefault()
        setActiveIndex((prev) => (prev <= 0 ? suggestions.length - 1 : prev - 1))
      } else if (e.key === "Enter" && activeIndex >= 0) {
        e.preventDefault()
        handleSelect(suggestions[activeIndex])
      }
    },
    [open, failed, suggestions, activeIndex, handleSelect]
  )

  // A press on a suggestion, or on Try again, comes after the field has lost the focus.
  const closeOnceLeft = () =>
    setTimeout(() => {
      if (!rootRef.current?.contains(document.activeElement)) setOpen(false)
    }, 200)
  const showDropdown = !failed && open && (suggestions.length > 0 || loading)

  return (
    <div
      ref={rootRef}
      data-slot="autocomplete"
      data-portal="https://mzizi.dev/components/autocomplete"
      className={cn("relative", className)}
    >
      <div className="relative">
        <input
          ref={inputRef}
          type="text"
          data-slot="autocomplete-input"
          role="combobox"
          aria-expanded={showDropdown}
          aria-autocomplete="list"
          aria-controls="autocomplete-list"
          aria-activedescendant={
            activeIndex >= 0 ? `autocomplete-option-${activeIndex}` : undefined
          }
          className={cn(
            "h-12 w-full min-w-0 rounded-full border border-border-control bg-input/30 px-3 py-1 text-base transition-colors outline-none placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:pointer-events-none disabled:opacity-50 md:text-sm"
          )}
          placeholder={placeholder}
          value={value}
          onChange={(e) => onChange(e.target.value)}
          onKeyDown={handleKeyDown}
          onFocus={() => value && (suggestions.length > 0 || state) && setOpen(true)}
          onBlur={closeOnceLeft}
          {...props}
        />
        {loading && (
          <Loader2 className="absolute top-1/2 right-3 size-4 -translate-y-1/2 animate-spin text-muted-foreground" />
        )}
      </div>
      {failed && open && (
        <div
          onBlur={closeOnceLeft}
          onKeyDown={(e) => {
            if (e.key !== "Escape") return
            inputRef.current?.focus()
            setOpen(false)
          }}
          className="absolute z-50 mt-1 w-full rounded-[var(--radius-xl,17px)] bg-popover text-sm shadow-lg ring-1 ring-foreground/10"
        >
          <SectionErrorBoundary
            section="Suggestions"
            look="plain"
            level={3}
            message="You can still type what you need."
            state={state}
            onRetry={onRetry}
          />
        </div>
      )}
      {showDropdown && (
        <ul
          ref={listRef}
          id="autocomplete-list"
          role="listbox"
          className="absolute z-50 mt-1 max-h-60 w-full overflow-auto rounded-[var(--radius-xl,17px)] bg-popover p-1 text-sm shadow-lg ring-1 ring-foreground/10"
        >
          {suggestions.map((suggestion, index) => (
            <li
              key={suggestion}
              id={`autocomplete-option-${index}`}
              role="option"
              aria-selected={index === activeIndex}
              className={cn(
                "cursor-pointer rounded-[var(--radius-md,12px)] px-3 py-2 transition-colors",
                index === activeIndex
                  ? "bg-foreground/10 text-foreground"
                  : "text-foreground hover:bg-foreground/10"
              )}
              onMouseDown={() => handleSelect(suggestion)}
              onMouseEnter={() => setActiveIndex(index)}
            >
              {suggestion}
            </li>
          ))}
          {loading && suggestions.length === 0 && (
            <li className="px-3 py-2 text-muted-foreground">Searching...</li>
          )}
        </ul>
      )}
    </div>
  )
}

export { Autocomplete, type AutocompleteProps }
