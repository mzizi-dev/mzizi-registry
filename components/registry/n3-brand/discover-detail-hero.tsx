/**
 * DetailHero — the top of the page for ONE item reached from a Discover page
 * (an article, an event, a public circle, a place): the breadcrumb, an
 * eyebrow, the page's one <h1>, when and where, a lead, the actions, and the
 * item's image (eager, decorative by default) or `media`. Text props that
 * arrive empty hide themselves.
 *
 * `look` is how the words and the picture stand together, the same three as in
 * DiscoverHero. Without a picture every look is the words. `loading` holds its
 * room while the item is read, and `state` says that it couldn't be read or
 * isn't there; put "Try again" in `actions`. What an app puts in `media` is
 * held, so a part that fails there leaves the words up.
 *
 * The React build of contract `discover/detail-hero`, beside
 * `discover-detail-hero.astro`: the same markup. It carries no class: the look
 * is in `styles/pattern/mzizi-discover.css`, which an app loads once.
 */
import type { ReactNode } from "react"

import type { HeroLook } from "@/components/ui/discover-hero"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { Icon } from "@/components/ui/site-icon"
import { PAGE_ERROR, sectionErrorWords } from "@/lib/section-error"

export interface DetailHeroProps {
  /**
   * The item's name: the page's only <h1>. Without one, an item that isn't
   * loading is "missing". With a `state`, what it says in place of the usual words.
   */
  title?: string
  /** The service, source or category, e.g. "Mukoko Events". */
  eyebrow?: string
  /** One or two sentences. With a `state`, what to do next. */
  lead?: string
  /** How the words and the picture stand together (default "words"). */
  look?: HeroLook
  /** An image URL; replaced by `media`. */
  image?: string
  imageAlt?: string
  /** ISO 8601 for <time datetime>; `dateLabel` is what reads. */
  datetime?: string
  dateLabel?: string
  /** Venue, town or region. */
  place?: string
  /** The item is being read. */
  loading?: boolean
  /** What a person who hears the page is told meanwhile (default "<label> is loading"). */
  loadingLabel?: string
  /** The item couldn't be read, or isn't there. */
  state?: "failed" | "missing"
  /** What the item is called where it can't be named, e.g. "This event" (default "This page"). */
  label?: string
  /** The trail above the eyebrow (a DiscoverBreadcrumb). */
  breadcrumb?: ReactNode
  /** Under the lead (a DetailActions). */
  actions?: ReactNode
  /** Replaces `image`: a date, an icon, a map, a weather figure, a gallery. */
  media?: ReactNode
}

const has = (n: ReactNode) => n !== undefined && n !== null && n !== false

export function DetailHero({
  title,
  eyebrow,
  lead,
  look = "words",
  image,
  imageAlt = "",
  datetime,
  dateLabel,
  place,
  loading = false,
  loadingLabel,
  state,
  label = "This page",
  breadcrumb,
  actions,
  media,
}: DetailHeroProps) {
  // A page is never left without a heading: an item with no name is one that isn't there.
  const kind = state ?? (loading || title ? undefined : "missing")
  const said = kind && sectionErrorWords(label, kind)
  const waiting = loading && !said
  const there = !waiting && !said
  // While it loads, the room that the picture will have, so nothing moves when it comes.
  const hasMedia = there ? has(media) || !!image : waiting && look !== "words"
  const drawn = hasMedia ? look : "words"
  const hasWhen = dateLabel !== undefined || place !== undefined
  // It stands for the whole page, so what still works is the menu round it.
  const about = said ? lead || (kind === "failed" ? PAGE_ERROR.message : said.message) : lead

  const picture =
    hasMedia &&
    (waiting || has(media) ? (
      <div key="media" data-slot="detail-hero-media">
        {!waiting && (
          <SectionErrorBoundary section="This part" look="plain">
            {media}
          </SectionErrorBoundary>
        )}
      </div>
    ) : (
      // eslint-disable-next-line @next/next/no-img-element
      <img
        key="media"
        src={image}
        alt={imageAlt}
        width="1200"
        height="675"
        decoding="async"
        data-slot="detail-hero-media"
      />
    ))
  const words = (
    <div key="words" data-slot="detail-hero-words" role={said ? "alert" : undefined}>
      {has(breadcrumb) && <div data-slot="detail-hero-crumbs">{breadcrumb}</div>}
      <div data-slot="detail-hero-head">
        {there && eyebrow !== undefined && <p data-slot="detail-hero-eyebrow">{eyebrow}</p>}
        <h1 data-slot="detail-hero-title">
          {waiting ? (
            // The heading is there from the start, so a person who hears the page knows what is coming.
            <span data-slot="discover-said">{loadingLabel ?? `${label} is loading`}</span>
          ) : (
            title || said?.title
          )}
        </h1>
        {waiting && <span data-slot="detail-hero-skeleton" />}
        {there && hasWhen && (
          <ul data-slot="detail-hero-when">
            {dateLabel !== undefined && (
              <li>
                <Icon name="calendar" />
                <time dateTime={datetime}>{dateLabel}</time>
              </li>
            )}
            {place !== undefined && (
              <li>
                <Icon name="map-pin" />
                <span>{place}</span>
              </li>
            )}
          </ul>
        )}
      </div>
      {!waiting && about !== undefined && <p data-slot="detail-hero-lead">{about}</p>}
      {!waiting && has(actions) && <div data-slot="detail-hero-actions">{actions}</div>}
    </div>
  )
  return (
    <header
      data-slot="detail-hero"
      data-look={drawn}
      data-media={hasMedia ? "true" : "false"}
      data-state={kind}
      data-loading={waiting ? "true" : undefined}
      aria-busy={waiting || undefined}
    >
      <div data-slot="detail-hero-body">
        {/* In the order they are seen, so they are read in it too. */}
        {drawn === "words" ? [words, picture] : [picture, words]}
      </div>
    </header>
  )
}
