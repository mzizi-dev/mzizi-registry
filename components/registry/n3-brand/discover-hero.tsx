/**
 * DiscoverHero — the top of every Discover page: breadcrumbs, an eyebrow,
 * the page's one <h1>, a lead, then the search box and the actions. Larger on
 * the home page (`size="home"`). `aside` is one thing to look at beside the
 * words, `titleEnd` a menu inside the heading, and `afterTitle` what that menu
 * opens. Text props that arrive empty hide themselves.
 *
 * The React build of contract `discover/discover-hero`, beside
 * `discover-hero.astro`: the same markup. It carries no class: the look is in
 * `styles/pattern/mzizi-discover.css`, which an app loads once.
 */
import type { ReactNode } from "react"

export interface DiscoverHeroCrumb {
  label: string
  /** Omit on the last crumb: it is the current page. */
  href?: string
}

export interface DiscoverHeroProps {
  title: string
  eyebrow?: string
  lead?: string
  /** A short count beside the actions, e.g. "1,204 circles on Mukoko". */
  count?: string
  crumbs?: DiscoverHeroCrumb[]
  size?: "home" | "page"
  /** Inside the <h1>, after the title: a menu that is part of the sentence. */
  titleEnd?: ReactNode
  /** Between the title and the lead: what that menu opens. */
  afterTitle?: ReactNode
  /** The search box (a DiscoverSearch). */
  search?: ReactNode
  /** Links styled as buttons. */
  actions?: ReactNode
  /** Beside the words on a laptop and under them on a phone, e.g. a CardDeck. */
  aside?: ReactNode
}

const has = (n: ReactNode) => n !== undefined && n !== null && n !== false

export function DiscoverHero({
  title,
  eyebrow,
  lead,
  count,
  crumbs = [],
  size = "page",
  titleEnd,
  afterTitle,
  search,
  actions,
  aside,
}: DiscoverHeroProps) {
  const hasActions = has(actions) || count !== undefined
  return (
    <section data-slot="discover-hero" data-size={size}>
      <div data-slot="discover-hero-body">
        <div data-slot="discover-hero-words">
          {crumbs.length > 0 && (
            <nav aria-label="Breadcrumb" data-slot="discover-hero-crumbs">
              <ol role="list">
                {crumbs.map((c, i) => (
                  <li key={`${i}|${c.label}`}>
                    {i > 0 && <span aria-hidden="true">/</span>}{" "}
                    {c.href ? <a href={c.href}>{c.label}</a> : <span aria-current="page">{c.label}</span>}
                  </li>
                ))}
              </ol>
            </nav>
          )}
          {eyebrow !== undefined && <p data-slot="discover-hero-eyebrow">{eyebrow}</p>}
          <h1 data-slot="discover-hero-title">
            {title} {titleEnd}
          </h1>
          {afterTitle}
          {lead !== undefined && <p data-slot="discover-hero-lead">{lead}</p>}
          {has(search) && <div data-slot="discover-hero-search">{search}</div>}
          {hasActions && (
            <div data-slot="discover-hero-actions">
              {actions}
              {count !== undefined && <p data-slot="discover-hero-count">{count}</p>}
            </div>
          )}
        </div>
        {has(aside) && <div data-slot="discover-hero-aside">{aside}</div>}
      </div>
    </section>
  )
}
