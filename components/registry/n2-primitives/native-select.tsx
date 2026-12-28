import * as React from "react"

import { cn } from "@/lib/utils"
import { ChevronDownIcon } from "@/lib/icons"

type NativeSelectProps = Omit<React.ComponentProps<"select">, "size"> & {
  size?: "sm" | "default"
  /** `[value, label]` pairs, one <option> each, in order. Or pass <option> children. */
  options?: [string, string][]
}

/**
 * NativeSelect — a real <select> in the pill input style, with a decorative chevron that
 * never intercepts clicks. One contract for every build: `contracts/ui/native-select`
 * (`native-select.astro` renders the same markup). `name` defaults to `id`, so the field
 * submits with a plain form.
 */
function NativeSelect({
  className,
  size = "default",
  options,
  children,
  id,
  name,
  value,
  defaultValue,
  onChange,
  ...props
}: NativeSelectProps) {
  // A value with no onChange is the selected option, not a controlled field.
  const selection = onChange ? { value, onChange } : { defaultValue: value ?? defaultValue }
  return (
    <div
      className={cn(
        "group/native-select relative w-fit has-[select:disabled]:opacity-50",
        className
      )}
      data-slot="native-select-wrapper"
      data-portal="https://mzizi.dev/components/native-select-wrapper"
      data-size={size}
    >
      <select
        data-slot="native-select"
        data-size={size}
        id={id}
        name={name ?? id}
        {...selection}
        className="h-field w-full min-w-0 appearance-none rounded-full border border-border-control bg-input/30 py-1 pr-8 pl-3 text-sm transition-colors outline-none select-none selection:bg-primary selection:text-primary-foreground placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:pointer-events-none disabled:cursor-not-allowed aria-invalid:border-destructive aria-invalid:ring-[3px] aria-invalid:ring-destructive/20 data-[size=sm]:h-field-sm dark:bg-input/30 dark:hover:bg-input/50 dark:aria-invalid:border-destructive/50 dark:aria-invalid:ring-destructive/40"
        {...props}
      >
        {options
          ? options.map(([v, label]) => (
              <option key={v} value={v} data-slot="native-select-option">
                {label}
              </option>
            ))
          : children}
      </select>
      <ChevronDownIcon
        className="pointer-events-none absolute top-1/2 right-3.5 size-4 -translate-y-1/2 text-muted-foreground select-none"
        aria-hidden="true"
        data-slot="native-select-icon"
      />
    </div>
  )
}

function NativeSelectOption({ ...props }: React.ComponentProps<"option">) {
  return <option data-slot="native-select-option" {...props} />
}

function NativeSelectOptGroup({ className, ...props }: React.ComponentProps<"optgroup">) {
  return <optgroup data-slot="native-select-optgroup" className={cn(className)} {...props} />
}

export { NativeSelect, NativeSelectOptGroup, NativeSelectOption }
