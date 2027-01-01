import * as React from "react"

import { PageErrorBoundary, SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { ChevronLeft } from "@/lib/icons"

/* ═══════════════════════════════════════════════════════════════
   MZIZI READING PAGE: the page behind everything that is read or filled
   in from top to bottom, such as a guide, support, privacy, installing
   or a form. One title, one way back, one width.

   - `MziziReadingPage` holds the page: the app's header, the content, and
     the app's menu. `MziziPageBody` is the content alone, for a page
     inside a shell that already has them.
   - `screen="tv"` sets the text for a sofa's distance.
   - The bottom of the page stays clear of the floating menu.
   - The look is in `styles/pattern/mzizi-reading-page.css`.
   ═══════════════════════════════════════════════════════════════ */

/** The way up from a page that belongs to another one: a link or an action. */
export type ReadingPageBack = { label: string } & (
  { href: string; onSelect?: never } | { onSelect: () => void; href?: never }
)

export interface MziziPageBodyProps extends Omit<React.ComponentProps<"div">, "title"> {
  title: React.ReactNode
  /** One or two lines under the title. */
  intro?: React.ReactNode
  back?: ReadingPageBack
  /** `tv` for a page that is opened on a television. */
  screen?: "tv"
  /** Closer together, for a page of cards rather than text. */
  spacing?: "sections" | "cards"
}

export function MziziPageBody({
  title,
  intro,
  back,
  screen,
  spacing = "sections",
  children,
  ...props
}: MziziPageBodyProps) {
  const way = back && (
    <>
      <ChevronLeft aria-hidden="true" />
      {back.label}
    </>
  )
  return (
    <div data-slot="mzizi-page-body" data-screen={screen} data-spacing={spacing} {...props}>
      <header data-slot="page-body-header">
        {back &&
          (back.href !== undefined ? (
            <a href={back.href} data-slot="page-body-back" data-remote-row="">
              {way}
            </a>
          ) : (
            <button
              type="button"
              onClick={back.onSelect}
              data-slot="page-body-back"
              data-remote-row=""
            >
              {way}
            </button>
          ))}
        <h1>{title}</h1>
        {intro && <div data-slot="page-body-intro">{intro}</div>}
      </header>
      <PageErrorBoundary>{children}</PageErrorBoundary>
    </div>
  )
}

export interface MziziReadingPageProps extends MziziPageBodyProps {
  /** The app's own header, such as `mzizi-header`. */
  header?: React.ReactNode
  /** The app's own menu, such as `mzizi-bottom-nav`. Leave it out for a signed-out visitor. */
  nav?: React.ReactNode
}

export function MziziReadingPage({ header, nav, ...body }: MziziReadingPageProps) {
  return (
    <div data-slot="mzizi-reading-page" data-nav={nav ? "" : undefined}>
      <SectionErrorBoundary section="Header" size="inline">{header}</SectionErrorBoundary>
      <main id="main-content" tabIndex={-1}>
        <MziziPageBody {...body} />
      </main>
      <SectionErrorBoundary section="Menu" size="inline">{nav}</SectionErrorBoundary>
    </div>
  )
}

/** A titled part of the page. */
export function MziziPageSection({
  title,
  children,
  ...props
}: Omit<React.ComponentProps<"section">, "title"> & { title: React.ReactNode }) {
  const id = React.useId()
  return (
    <section data-slot="page-body-section" aria-labelledby={id} {...props}>
      <h2 id={id}>{title}</h2>
      {children}
    </section>
  )
}
