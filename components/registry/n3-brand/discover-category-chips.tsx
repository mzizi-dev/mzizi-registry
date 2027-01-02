/**
 * CategoryChips — the row of category links on a Discover page, as a named
 * navigation landmark. Chips wrap; the page never scrolls sideways. Pass
 * `items`, or CategoryChip elements as children, or both: items render first.
 * With no chip at all it renders nothing.
 *
 * The React build of contract `discover/category-chips`, beside
 * `discover-category-chips.astro`: the same markup. It carries no class: the
 * look is in `styles/pattern/mzizi-discover.css`, which an app loads once.
 */
import { Children, type ReactNode } from "react"

import { CategoryChip, type CategoryChipProps } from "@/components/ui/discover-category-chip"

export type CategoryChipsItem = Omit<CategoryChipProps, "linkComponent">

export interface CategoryChipsProps {
  /** The landmark's name, e.g. "Categories". */
  label: string
  items?: CategoryChipsItem[]
  /** An "All" chip first, linking here. */
  allHref?: string
  allLabel?: string
  /** Whether "All" is the current view. */
  allCurrent?: boolean | string
  /** The app's router link for the chips it draws, as on CategoryChip. */
  linkComponent?: CategoryChipProps["linkComponent"]
  /** More CategoryChip elements. */
  children?: ReactNode
}

export function CategoryChips({
  label,
  items = [],
  allHref,
  allLabel = "All",
  allCurrent,
  linkComponent,
  children,
}: CategoryChipsProps) {
  if (items.length === 0 && !allHref && Children.toArray(children).length === 0) return null
  return (
    <nav aria-label={label} data-slot="category-chips">
      <ul data-slot="category-chips-list" role="list">
        {allHref && <CategoryChip href={allHref} label={allLabel} current={allCurrent} linkComponent={linkComponent} />}
        {items.map((c) => (
          <CategoryChip key={`${c.href}|${c.label}`} {...c} linkComponent={linkComponent} />
        ))}
        {children}
      </ul>
    </nav>
  )
}
