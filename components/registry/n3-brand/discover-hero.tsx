/**
 * DiscoverHero — the top of every Discover page: breadcrumbs, an eyebrow,
 * the page's one <h1>, a lead, then the search box and the actions. Larger on
 * the home page (`size="home"`). `aside` is one thing to look at beside the
 * words, `titleEnd` a menu inside the heading, and `afterTitle` what that menu
 * opens. Text props that arrive empty hide themselves.
 *
 * `look` is how the words and the picture stand together: "words" first,
 * "side" by side, or the picture as the "cover". Without a picture every look
 * is the words. What an app puts in `media` and `aside` is held, so a part that
 * fails there leaves the heading and the search up.
 *
 * The React build of contract `discover/discover-hero`, beside
 * `discover-hero.astro`: the same markup. It carries no class: the look is in
 * `styles/pattern/mzizi-discover.css`, which an app loads once.
 */
import type { ReactNode } from "react"

import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

export interface DiscoverHeroCrumb {
  label: string
  /** Omit on the last crumb: it is the current page. */
  href?: string
}

export type HeroLook = "words" | "side" | "cover"

export interface DiscoverHeroProps {
  title: string
  eyebrow?: string
  lead?: string
  /** A short count beside the actions, e.g. "1,204 circles on Mukoko". */
  count?: string
  crumbs?: DiscoverHeroCrumb[]
  size?: "home" | "page"
  /** How the words and the picture stand together (default "words"). */
  look?: HeroLook
  /** The address of a picture, 16:9; replaced by `media`. */
  image?: string
  /** What the picture says that the title does not. */
  imageAlt?: string
  /** Inside the <h1>, after the title: a menu that is part of the sentence. */
  titleEnd?: ReactNode
  /** Between the title and the lead: what that menu opens. */
  afterTitle?: ReactNode
  /** The search box (a DiscoverSearch). */
  search?: ReactNode
  /** Links styled as buttons. */
  actions?: ReactNode
  /** In place of the picture: a date, an icon, a map. */
  media?: ReactNode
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
  look = "words",
  image,
  imageAlt = "",
  titleEnd,
  afterTitle,
  search,
  actions,
  media,
  aside,
}: DiscoverHeroProps) {
  const hasActions = has(actions) || count !== undefined
  const hasMedia = has(media) || !!image
  const drawn = hasMedia ? look : "words"
  const picture = has(media) ? (
    <div key="media" data-slot="discover-hero-media">
      <SectionErrorBoundary section="This part" look="plain">
        {media}
      </SectionErrorBoundary>
    </div>
  ) : (
    hasMedia && (
      // eslint-disable-next-line @next/next/no-img-element
      <img
        key="media"
        src={image}
        alt={imageAlt}
        width="1200"
        height="675"
        decoding="async"
        data-slot="discover-hero-media"
      />
    )
  )
  const words = (
    <div key="words" data-slot="discover-hero-words">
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
      <div data-slot="discover-hero-head">
        {eyebrow !== undefined && <p data-slot="discover-hero-eyebrow">{eyebrow}</p>}
        <h1 data-slot="discover-hero-title">
          {title} {titleEnd}
        </h1>
      </div>
      {has(afterTitle) && <div data-slot="discover-hero-after">{afterTitle}</div>}
      {lead !== undefined && <p data-slot="discover-hero-lead">{lead}</p>}
      {has(search) && <div data-slot="discover-hero-search">{search}</div>}
      {hasActions && (
        <div data-slot="discover-hero-actions">
          {actions}
          {count !== undefined && <p data-slot="discover-hero-count">{count}</p>}
        </div>
      )}
    </div>
  )
  return (
    <section
      data-slot="discover-hero"
      data-size={size}
      data-look={drawn}
      data-media={hasMedia ? "true" : "false"}
    >
      <div data-slot="discover-hero-body">
        {/* In the order they are seen, so they are read in it too. */}
        {drawn === "words" ? [words, picture] : [picture, words]}
        {has(aside) && (
          <div data-slot="discover-hero-aside">
            <SectionErrorBoundary section="This part" look="plain">
              {aside}
            </SectionErrorBoundary>
          </div>
        )}
      </div>
    </section>
  )
}
