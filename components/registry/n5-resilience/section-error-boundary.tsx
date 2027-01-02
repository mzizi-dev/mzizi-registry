"use client"

import * as React from "react"
import { Button } from "@/components/ui/app-button"
import { EmptyState } from "@/components/ui/app-empty-state"
import { Item, ItemActions, ItemContent, ItemDescription } from "@/components/ui/item"
import { Icon } from "@/components/ui/site-icon"
import {
  PAGE_ERROR,
  SectionGuard,
  isControlFlow,
  reportSectionError,
  retrySection,
  sectionErrorState,
  sectionErrorWords,
  toError,
  type SectionErrorState,
} from "@/lib/section-error"

/* ═══════════════════════════════════════════════════════════════
   SECTION ERROR BOUNDARY — N5 resilience

   One part of a page can fail, and the page around it stays up. The
   failed part draws its own calm version in the room it had, with a
   way to try again, and whoever runs the app hears about it: every
   failure is logged, and `onSectionError` (`@/lib/section-error`)
   hands it to the app's monitoring.

   Mzizi's shells, layouts and pages wrap each of their parts in one
   already. Add your own around anything that reads data.

   - Give it a function when the part is worked out in place, such as
     `{() => renderItem(item)}`. A plain call runs in the page, where
     nothing can catch it.
   - React tells a boundary about drawing, not about a press or a
     request: show those with the part's own error version.
   - On the server React has no boundaries. Pass `pending` and a
     failure there leaves `pending` in its place, and the browser
     tries the part again.
   - Going to another page clears a failure by itself, and so does a
     new `resetKey`.
   - What a server component threw stays thrown until the server is asked
     again. Call Next.js's `router.refresh()` in `onSectionRetry`
     (`@/lib/section-error`), once for the whole app.

   `PageErrorBoundary` is the one for a shell or a layout: it holds each
   thing on the page by itself.

   The Astro build is `section-error-boundary.astro`.
   ═══════════════════════════════════════════════════════════════ */

export interface SectionErrorFallbackProps {
  error: unknown
  retry: () => void
}

export interface SectionErrorBoundaryProps {
  /** The part's name as a reader knows it, such as "Search" or "Latest events". */
  section: string
  /** The part, or a function that draws it. */
  children?: React.ReactNode | (() => React.ReactNode)
  /**
   * "inline" is one small button, for a part that stands in a bar. "row" is a row of a list: it
   * says what failed, beside the button.
   */
  size?: "section" | "inline" | "row"
  /** "plain" draws no edge or fill, for standing inside a card. */
  look?: "card" | "plain"
  /** Heading level of the title (default 2). */
  level?: 2 | 3 | 4
  /** Draws the failed or the not found version at once, for a request that the page knows went wrong. */
  state?: SectionErrorState
  /** The title, in place of "<section> couldn't load". */
  title?: string
  /** What to do next, in place of the usual words. */
  message?: string
  retryLabel?: string
  /** The part's own error version. `null` draws nothing: the failure is still reported. */
  fallback?: React.ReactNode | ((failure: SectionErrorFallbackProps) => React.ReactNode)
  /**
   * The box that the failed version stands in, as an element: the version goes after what is in
   * it already. For a part that draws its own frame, so that its class, its role and its name stay.
   */
  frame?: React.ReactElement<{ children?: React.ReactNode }>
  /** Drawn while the part waits for its data, and where it failed on the server. */
  pending?: React.ReactNode
  /**
   * A failure is cleared when this changes: the id of what the part shows, or all of its data.
   * An object counts as changed when what is in it is different, and not when it is only a new one.
   */
  resetKey?: unknown
  /** Runs before the part is drawn again. Ask for its data again here. */
  onRetry?: () => void
  onError?: (error: Error, section: string) => void
}

interface State {
  failed: boolean
  error: unknown
  tries: number
}

const CLEAR = { failed: false, error: undefined }

/** Runs a part that was given as a function, inside the boundary. */
function Drawn({ draw }: { draw: () => React.ReactNode }) {
  return <>{draw()}</>
}

/**
 * The same data, whichever object holds it. Functions and drawn parts are new ones on every
 * draw, so they say nothing about it.
 */
function sameData(a: unknown, b: unknown, depth = 5): boolean {
  if (Object.is(a, b)) return true
  if (typeof a !== "object" || typeof b !== "object" || a === null || b === null) return false
  if (React.isValidElement(a)) return React.isValidElement(b)
  if (a instanceof Date) return b instanceof Date && a.getTime() === b.getTime()
  const kind = Object.getPrototypeOf(a) as unknown
  if (kind !== Object.getPrototypeOf(b) || depth === 0) return false
  if (kind !== Array.prototype && kind !== Object.prototype && kind !== null) return false
  const before = a as Record<string, unknown>
  const after = b as Record<string, unknown>
  return [...new Set([...Object.keys(before), ...Object.keys(after)])].every(
    (name) =>
      typeof (before[name] ?? after[name]) === "function" ||
      sameData(before[name], after[name], depth - 1)
  )
}

/** The browser's own record of page changes. Not in every TypeScript `lib` yet. */
const pageChanges = (): EventTarget | undefined =>
  (window as unknown as { navigation?: EventTarget }).navigation

/** The page's address. A hash counts where it names a page (`#/events`), and not a place on one. */
const address = () => {
  const { pathname, search, hash } = window.location
  return pathname + search + (/^#!?\//.test(hash) ? hash : "")
}

/** How often the address is read where the browser doesn't say that it changed. */
const LOOK_EVERY = 250

export class SectionErrorBoundary extends React.Component<SectionErrorBoundaryProps, State> {
  state: State = { ...CLEAR, tries: 0 }

  private root = React.createRef<HTMLDivElement>()
  private stopWatching?: () => void
  private failedAt?: string
  /** The shared rules for when the part may be drawn again. */
  private guard = new SectionGuard()

  static getDerivedStateFromError(error: unknown): Partial<State> {
    // Thrown for the framework to act on: let it through.
    if (isControlFlow(error)) throw error
    return { failed: true, error }
  }

  componentDidCatch(error: unknown, info: React.ErrorInfo) {
    const { section, onError } = this.props
    reportSectionError({
      section,
      error,
      where: "browser",
      componentStack: info.componentStack ?? undefined,
    })
    onError?.(toError(error), section)
    this.failedAt = address()
    this.watchAddress()
  }

  componentDidMount() {
    // React takes a part that stands still off and on again: in development, and where it was hidden.
    if (this.state.failed && this.failedAt !== undefined) this.watchAddress()
  }

  componentDidUpdate(before: SectionErrorBoundaryProps) {
    if (!this.state.failed) {
      this.stopWatching?.()
      this.guard.worked()
      return
    }
    const { resetKey, children } = this.props
    // A router can change the address first and the page after it.
    const now = Date.now()
    if (
      sameData(before.resetKey, resetKey)
        ? before.children !== children && this.guard.arrived(now)
        : this.guard.changed(now)
    )
      this.clear()
  }

  componentWillUnmount() {
    this.stopWatching?.()
  }

  private clear = () => this.setState({ ...CLEAR, tries: this.guard.tries })

  /** A shell outlives its pages, so a page that failed must not stay failed on the next one. */
  private watchAddress() {
    this.stopWatching?.()
    const check = () => {
      if (address() === this.failedAt) return
      this.failedAt = address()
      if (!this.guard.moved(Date.now())) return
      // After the router has asked for the new page, and in the same pass as it.
      setTimeout(() => {
        if (this.stopWatching) React.startTransition(this.clear)
      })
    }
    const pages = pageChanges()
    pages?.addEventListener("currententrychange", check)
    window.addEventListener("popstate", check)
    // Older browsers say nothing when a link changes the page without a full load.
    const looking = pages ? undefined : setInterval(check, LOOK_EVERY)
    this.stopWatching = () => {
      clearInterval(looking)
      pages?.removeEventListener("currententrychange", check)
      window.removeEventListener("popstate", check)
      this.stopWatching = undefined
    }
  }

  /** Try again was pressed, and not the card or the link that the part stands in. */
  private pressed = (event: React.MouseEvent) => {
    event.preventDefault()
    event.stopPropagation()
    this.retry()
  }

  private retry = () => {
    // The button that was pressed goes away. Remember its place, so that the keyboard stays there.
    const box = this.root.current
    const held = !!box?.contains(document.activeElement)
    // Its frame can go away with it, so remember the place at every level.
    const places: [parent: Node, before: ChildNode | null][] = []
    for (let at: ChildNode | null = box; at?.parentElement; at = at.parentElement)
      places.push([at.parentElement, at.previousSibling])
    this.props.onRetry?.()
    this.guard.retry(retrySection(this.props.section) || !!this.props.onRetry)
    this.setState(
      { ...CLEAR, tries: this.guard.tries },
      () => {
        if (!held) return
        const [parent, before] = places.find(([place]) => place.isConnected) ?? []
        const next = this.state.failed
          ? this.root.current?.querySelector("button")
          : before
            ? before.nextSibling
            : parent?.firstChild
        if (!(next instanceof HTMLElement)) return
        if (next.tabIndex < 0 && !next.hasAttribute("tabindex")) next.tabIndex = -1
        next.focus({ preventScroll: true })
      }
    )
  }

  render() {
    const { children, pending, fallback, state } = this.props
    const { failed, error } = this.state

    if (!failed && !state) {
      const part = typeof children === "function" ? <Drawn draw={children} /> : children
      return pending === undefined ? (
        part
      ) : (
        <React.Suspense fallback={pending}>{part}</React.Suspense>
      )
    }
    if (fallback !== undefined)
      return typeof fallback === "function" ? fallback({ error, retry: this.retry }) : fallback

    const { section, size = "section", look, level, title, message, onRetry, frame } = this.props
    const kind = state ?? sectionErrorState(error)
    const words = sectionErrorWords(section, kind, this.state.tries)
    const heading = title ?? words.title
    const retryLabel = this.props.retryLabel ?? "Try again"
    // A state that the page set is the page's to clear: with no `onRetry` there is nothing to try.
    const canRetry = kind === "failed" && (failed || !!onRetry)

    const again = canRetry ? (
      <Button variant="ghost" size="sm" label={`${heading}. ${retryLabel}`} onClick={this.pressed}>
        <Icon name="refresh" />
        {retryLabel}
      </Button>
    ) : null

    const version = (
      <div
        ref={this.root}
        data-slot="section-error-boundary"
        data-portal="https://mzizi.dev/components/section-error-boundary"
        data-state={kind}
        data-size={size}
        // One step for a television's remote, so that it reaches the button and leaves it again.
        data-remote-row=""
        role={size === "section" ? "alert" : "status"}
      >
        {size === "inline" ? (
          (again ?? heading)
        ) : size === "row" ? (
          <Item size="sm">
            <ItemContent>
              {/* The button says it too. */}
              <ItemDescription aria-hidden={again ? true : undefined}>{heading}</ItemDescription>
            </ItemContent>
            {again && <ItemActions>{again}</ItemActions>}
          </Item>
        ) : (
          <EmptyState
            title={heading}
            message={message ?? words.message}
            icon={words.icon}
            level={level}
            look={look}
          >
            {canRetry && (
              <Button variant="outline" size="sm" onClick={this.pressed}>
                {retryLabel}
              </Button>
            )}
          </EmptyState>
        )}
      </div>
    )
    return frame ? React.cloneElement(frame, undefined, frame.props.children, version) : version
  }
}

/** Holds each thing by itself. A server component can arrive here unread, so nothing looks inside one. */
function holdEach(
  parts: readonly React.ReactNode[],
  resetKey: unknown,
  onRetry?: () => void
): React.ReactNode[] {
  return parts.map((part, i) => {
    if (Array.isArray(part)) return holdEach(part, resetKey, onRetry)
    // Words and gaps can't fail.
    if (typeof part !== "object" || part === null) return part
    const key = (part as { key?: React.Key | null }).key
    return (
      <SectionErrorBoundary
        key={key == null ? i : `.${String(key)}`}
        section="This part"
        resetKey={resetKey}
        onRetry={onRetry}
      >
        {part}
      </SectionErrorBoundary>
    )
  })
}

/**
 * The page inside a shell. Each thing that the page puts side by side is held by
 * itself, so one that fails leaves the others. A page that is one thing is held
 * whole, and says that the menu still works. Where the page changes and its
 * address doesn't, as with tabs, pass what it shows as `resetKey`.
 *
 * A page that draws its own title or figures above `children` passes `section`:
 * then only that part couldn't load, and the page doesn't say that it all did.
 */
export function PageErrorBoundary({
  children,
  resetKey,
  section,
  onRetry,
}: {
  children?: React.ReactNode
  resetKey?: unknown
  /** What `children` is, when it is one thing: "The jobs". Without it, the whole page. */
  section?: string
  /** Asks for it again, as on `SectionErrorBoundary`. */
  onRetry?: () => void
}) {
  // By the shape and not the count: a part that comes and goes must not draw the others again.
  if (Array.isArray(children)) return holdEach(children, resetKey, onRetry)
  return (
    <SectionErrorBoundary
      {...(section ? { section } : PAGE_ERROR)}
      onRetry={onRetry}
      resetKey={resetKey}
    >
      {children}
    </SectionErrorBoundary>
  )
}
