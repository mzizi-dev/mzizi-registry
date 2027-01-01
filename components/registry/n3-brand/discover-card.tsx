/**
 * DiscoverCard — ONE card for every Discover page, with typed variants
 * (`article`, `event`, `circle`, `place`) that share one anatomy: media ·
 * eyebrow · title (the primary link, covering the card) · time · badge ·
 * figure · summary · meta · facts · actions. Renders its own `<li>` for a
 * ResultGrid, or a `<div>` where it isn't in a list, such as in a card deck;
 * empty text hides itself. Badge tones are a data attribute styled by classes.
 *
 * The React build of contract `discover/discover-card`, beside
 * `discover-card.astro`: the same markup and classes.
 */
import type { ReactNode } from "react"

import { cn } from "@/lib/ui-utils"
import { buttonVariants } from "@/lib/ui-variants"

export interface DiscoverCardProps {
  variant: "article" | "event" | "circle" | "place"
  /** The item's page: the title link, which covers the card. */
  href: string
  title: string
  eyebrow?: string
  summary?: string
  /** An image URL. Decorative by default: the title names the item. */
  image?: string
  imageAlt?: string
  /** A monogram when there is no image (one or two characters). */
  initial?: string
  /** ISO 8601 for <time datetime>; `dateLabel` is what reads. */
  datetime?: string
  dateLabel?: string
  /** Venue, town or region. */
  place?: string
  /** A large figure, e.g. a temperature or a price. */
  figure?: string
  figureLabel?: string
  /** More facts, in order: "1,204 members", "Running · Harare". */
  meta?: string[]
  badge?: string
  /** neutral | brand | info | success | warning | danger (or a placeholder). */
  badgeTone?: string
  /** An "Open in Mukoko" link to the item in the app. */
  appHref?: string
  appLabel?: string
  /** The title link leaves the site (a news source): rel="external noopener". */
  external?: boolean
  /** Heading level of the title (default 3: under a section's h2). */
  level?: 2 | 3 | 4
  /**
   * Where the picture goes: across the top, or a small square on the right.
   * Unset, `media` and the images of `article` and `event` go on top, and the
   * image of `circle` and `place` is a small round one beside the title.
   */
  mediaPosition?: "top" | "end"
  /** `div` where the card isn't in a list. */
  as?: "li" | "div"
  /** Custom media in place of `image`. */
  media?: ReactNode
  /** Who took the picture, in a badge inside it: "Photo: name on source", with links. */
  credit?: ReactNode
  /**
   * Facts with an icon, one to a line, e.g. how many events there are and the
   * weather now. Each child is a line; an empty child keeps its line's room, so
   * a fact that is read after the card shows moves nothing when it arrives.
   * With a square picture on the right they sit beside it, under the title.
   */
  facts?: ReactNode
  /** More actions after "Open in Mukoko". */
  actions?: ReactNode
}

const has = (n: ReactNode) => n !== undefined && n !== null && n !== false

const tones =
  "data-[tone=neutral]:bg-muted data-[tone=neutral]:text-foreground data-[tone=brand]:bg-primary/15 data-[tone=brand]:text-foreground data-[tone=info]:bg-status-info-container data-[tone=info]:text-status-info-on-container data-[tone=success]:bg-status-success-container data-[tone=success]:text-status-success-on-container data-[tone=warning]:bg-status-warning-container data-[tone=warning]:text-status-warning-on-container data-[tone=danger]:bg-status-danger-container data-[tone=danger]:text-status-danger-on-container"

export function DiscoverCard({
  variant,
  href,
  title,
  eyebrow,
  summary,
  image,
  imageAlt = "",
  initial,
  datetime,
  dateLabel,
  place,
  figure,
  figureLabel,
  meta = [],
  badge,
  badgeTone = "neutral",
  appHref,
  appLabel = "Open in Mukoko",
  external = false,
  level = 3,
  mediaPosition,
  as: Card = "li",
  media,
  credit,
  facts,
  actions,
}: DiscoverCardProps) {
  const Heading = `h${level}` as "h2" | "h3" | "h4"
  const hasMedia = has(media)
  const top = variant === "article" || variant === "event"
  const picture = hasMedia || image !== undefined
  const atEnd = picture && mediaPosition === "end"
  const onTop = picture && !atEnd && (hasMedia || top || mediaPosition === "top")
  const hasMeta = place !== undefined || meta.length > 0
  const hasActions = appHref !== undefined || has(actions)
  // Beside a square picture they go under the title, so the card stays short.
  const factLines = has(facts) && (
    <div
      className={cn(
        "grid gap-2 text-body-sm text-foreground *:flex *:min-h-[1lh] *:items-start *:gap-2 [&_svg]:mt-[calc((1lh-1rem)/2)] [&_svg]:size-4 [&_svg]:shrink-0",
        atEnd ? "mt-3" : "mt-auto"
      )}
      data-slot="discover-card-facts"
    >
      {facts}
    </div>
  )
  return (
    <Card
      className="group/card relative flex min-w-0 flex-col overflow-hidden rounded-lg bg-card shadow-soft text-card-foreground transition-colors duration-200 hover:ring-1 hover:ring-border has-[[data-card-link]:focus-visible]:ring-2 has-[[data-card-link]:focus-visible]:ring-ring"
      data-slot="discover-card"
      data-variant={variant}
      data-media={onTop ? "top" : undefined}
    >
      <article className="flex h-full flex-col">
        {onTop && (
          <div className="relative bg-muted" data-slot={hasMedia ? "discover-card-media" : undefined}>
            {hasMedia ? (
              media
            ) : (
              <img
                src={image}
                alt={imageAlt}
                width="640"
                height="360"
                loading="lazy"
                decoding="async"
                className="aspect-video w-full bg-muted object-cover"
                data-slot="discover-card-media"
              />
            )}
            {has(credit) && (
              <span className="dark absolute right-2 bottom-2 z-10 max-w-[calc(100%-1rem)] rounded-md bg-background/80 px-3.5 py-0.5 text-caption text-foreground [&_a]:rounded-sm [&_a]:underline [&_a]:underline-offset-2 [&_a]:focus-visible:outline-2 [&_a]:focus-visible:outline-ring" data-slot="discover-card-credit">
                {credit}
              </span>
            )}
          </div>
        )}
        <div className="flex flex-1 flex-col gap-3 p-5">
          <div className="flex items-start gap-3">
            {!picture && !top && initial !== undefined && (
              <span
                aria-hidden="true"
                className="inline-flex size-12 shrink-0 items-center justify-center rounded-full bg-primary/15 font-serif text-h5 font-bold text-foreground"
                data-slot="discover-card-initial"
              >
                {initial}
              </span>
            )}
            {picture && !onTop && !atEnd && (
              <img
                src={image}
                alt={imageAlt}
                width="48"
                height="48"
                loading="lazy"
                decoding="async"
                className="size-12 shrink-0 rounded-full bg-muted object-cover"
                data-slot="discover-card-media"
              />
            )}
            <div className="min-w-0 flex-1">
              {eyebrow !== undefined && (
                <p className="mb-1 text-caption font-semibold uppercase tracking-wider text-muted-foreground empty:hidden">
                  {eyebrow}
                </p>
              )}
              <Heading className="font-sans text-h5 leading-snug font-semibold text-balance">
                <a
                  href={href}
                  rel={external ? "external noopener" : undefined}
                  className="text-foreground no-underline outline-none after:absolute after:inset-0 after:content-[''] hover:underline"
                  data-card-link=""
                >
                  {title}
                </a>
              </Heading>
              {dateLabel !== undefined && (
                <p className="mt-1 text-body-sm text-muted-foreground empty:hidden group-data-[variant=event]/card:font-semibold group-data-[variant=event]/card:text-foreground">
                  <time dateTime={datetime}>{dateLabel}</time>
                </p>
              )}
              {atEnd && factLines}
            </div>
            {figure !== undefined && (
              <p className="shrink-0 text-end" data-slot="discover-card-figure">
                <span className="block font-serif text-h3 leading-none font-bold text-foreground">{figure}</span>
                {figureLabel !== undefined && (
                  <span className="mt-1 block text-caption text-muted-foreground empty:hidden">{figureLabel}</span>
                )}
              </p>
            )}
            {badge !== undefined && (
              <span
                className={cn(
                  "inline-flex shrink-0 items-center rounded-full px-3.5 py-1 text-caption font-medium empty:hidden",
                  tones
                )}
                data-slot="discover-card-badge"
                data-tone={badgeTone}
              >
                {badge}
              </span>
            )}
            {atEnd && (
              <div
                className="size-24 shrink-0 overflow-hidden rounded-md bg-muted"
                data-slot={hasMedia ? "discover-card-media" : undefined}
              >
                {hasMedia ? (
                  media
                ) : (
                  <img
                    src={image}
                    alt={imageAlt}
                    width="96"
                    height="96"
                    loading="lazy"
                    decoding="async"
                    className="size-full object-cover"
                    data-slot="discover-card-media"
                  />
                )}
              </div>
            )}
          </div>
          {summary !== undefined && <p className="line-clamp-3 text-body-sm text-muted-foreground empty:hidden">{summary}</p>}
          {hasMeta && (
            <ul className="mt-auto flex flex-wrap gap-x-3 gap-y-control-between text-caption text-muted-foreground" data-slot="discover-card-meta">
              {place !== undefined && <li className="empty:hidden">{place}</li>}
              {meta.map((m, i) => (
                <li key={`${i}|${m}`} className="empty:hidden">
                  {m}
                </li>
              ))}
            </ul>
          )}
          {!atEnd && factLines}
          {hasActions && (
            <div className="relative z-10 flex flex-wrap items-center gap-control-between" data-slot="discover-card-actions">
              {appHref !== undefined && (
                <a href={appHref} className={buttonVariants({ variant: "outline", size: "sm" })} data-slot="discover-card-app">
                  {appLabel}
                  <span className="sr-only">: {title}</span>
                </a>
              )}
              {actions}
            </div>
          )}
        </div>
      </article>
    </Card>
  )
}
