/**
 * CategoryChip — one category link in a CategoryChips row: a pill with the
 * name and, optionally, an icon before it and how many items it holds. A link,
 * never a button. The chosen one wears the app's own colour. Renders its own
 * `<li>`; `current` may be true or the string "page".
 *
 * The React build of contract `discover/category-chip`, beside
 * `discover-category-chip.astro`: the same markup. It carries no class: the
 * look is in `styles/pattern/mzizi-discover.css`, which an app loads once.
 *
 * `linkComponent` (#543) renders the link with the app's router link (Next
 * `Link`, a React Router `Link`), as on `mzizi-place-card` (#549), so the app
 * keeps client-side navigation and prefetch. The Astro build has no router to
 * hand off to and always renders the plain `<a>`.
 */
import type * as React from "react"

import { Icon } from "@/components/ui/site-icon"
import type { IconName } from "@/lib/site-icons"

/**
 * The props `linkComponent` receives: `href` and `children`, plus every
 * attribute the plain `<a>` carries (`aria-current`, `data-slot`). The same
 * shape as `MziziPlaceCardLinkProps`.
 */
export type CategoryChipLinkProps = Omit<React.AnchorHTMLAttributes<HTMLAnchorElement>, "href"> & {
  href: string
  className?: string
  children?: React.ReactNode
  [dataAttribute: `data-${string}`]: string | undefined
}

export interface CategoryChipProps {
  href: string
  label: string
  /** A glyph from the design system's set, before the name; decorative. */
  icon?: IconName
  /** How many items, e.g. 12 or "1,204". Empty text hides itself. */
  count?: string | number
  /** The count as it is read aloud, e.g. "12 events". Without it, `count` is read. */
  countLabel?: string
  /** The current category: true (or "page") sets aria-current="page". */
  current?: boolean | string
  /**
   * The component that renders the link: Next's `Link`, a React Router `Link`,
   * or any component that renders an `<a>` from `href` and `children`. It
   * receives the same attributes the plain `<a>` would have, and must pass
   * them on: the look is keyed on `data-slot`. Unset, the chip renders a plain
   * `<a>`.
   */
  linkComponent?: React.ComponentType<CategoryChipLinkProps>
}

export function CategoryChip({ href, label, icon, count, countLabel, current, linkComponent }: CategoryChipProps) {
  const ariaCurrent = current === true ? "page" : current === false || current === undefined ? undefined : current
  const link: CategoryChipLinkProps = {
    href,
    "aria-current": ariaCurrent as "page" | undefined,
    "data-slot": "category-chip-link",
  }
  const children = (
    <>
      {icon !== undefined && <Icon name={icon} />} <span data-slot="category-chip-label">{label}</span>{" "}
      {count !== undefined && (
        <span data-slot="category-chip-count" aria-hidden={countLabel ? true : undefined}>
          {count}
        </span>
      )}{" "}
      {countLabel && <span data-slot="category-chip-said">{countLabel}</span>}
    </>
  )
  const Link = linkComponent
  return <li data-slot="category-chip">{Link ? <Link {...link}>{children}</Link> : <a {...link}>{children}</a>}</li>
}
