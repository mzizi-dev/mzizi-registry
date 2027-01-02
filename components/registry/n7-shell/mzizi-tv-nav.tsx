"use client"

import * as React from "react"

import { PageErrorBoundary, SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { landingIn, moveFocus } from "@/hooks/use-remote-navigation"
import { PanelLeft } from "@/lib/icons"

/* ═══════════════════════════════════════════════════════════════
   MZIZI TV NAV: an app's way around on a television, for a remote.

   A floating bar with the main sections, and past its left end a sidebar
   with everything. Put the screen inside it as children.

   - Left past the start of the bar opens the sidebar. Right or Back
     closes it.
   - The bar fades after ten seconds, so a TV left alone shows only the
     picture. The first key then only brings the bar back, OK included, so
     nobody opens something they could not see.
   - Focus always has a place to be, and goes back to the current section
     when the bar fades.
   - The screen's own controls join in with `data-remote-row`, as
     `use-remote-navigation` describes, columns included. Down past its last
     row leads to the bar, and up from the bar leads back.
   - It fills the television, and the screen scrolls inside it. A screen that
     scrolls leaves room at its foot for the bar.
   - The look is in `styles/pattern/mzizi-tv-nav.css`.
   ═══════════════════════════════════════════════════════════════ */

export interface TvNavItem {
  id: string
  label: string
  icon: React.ComponentType<{ "aria-hidden"?: "true" }>
  /** Give a link or an action. */
  href?: string
  onSelect?: () => void
}

export interface MziziTvNavProps extends React.ComponentProps<"div"> {
  /** The bar: five sections at most, the same as on the phone. */
  items: TvNavItem[]
  /** The sidebar: everything, including what the bar leaves out. */
  sidebarItems: TvNavItem[]
  /** The section on screen. Focus starts here. */
  activeId?: string
  /** Who is signed in, or the product's mark, above the sidebar's items. */
  sidebarHeader?: React.ReactNode
  /** How long the bar stays after the last key, in milliseconds. 0 keeps it. */
  hideAfter?: number
  /** While something else has the remote, such as a dialog: the keys pass through and the bar goes. */
  paused?: boolean
  /** Called when the sidebar opens or closes. A TV app needs it to keep its own Back key from leaving the app. */
  onSidebarChange?: (open: boolean) => void
  /** Called when the bar fades or comes back, such as to start a screen saver. */
  onIdleChange?: (idle: boolean) => void
}

/** Back on a remote: Escape in a browser, and the names that TV browsers send. */
const BACK = new Set(["Escape", "GoBack", "BrowserBack", "XF86Back"])

const TYPED = [
  "textarea",
  "select",
  '[contenteditable]:not([contenteditable="false"])',
  "input" +
    ["checkbox", "radio", "button", "submit", "reset", "image", "file", "range"]
      .map((type) => `:not([type="${type}"])`)
      .join(""),
].join(",")

/** Someone in the middle of typing keeps the bar and the place they are in. */
const isTyping = () => !!document.activeElement?.matches(TYPED)

function Item({ item, current }: { item: TvNavItem; current: boolean }) {
  const { icon: Icon } = item
  const shared = {
    "data-slot": "tv-nav-item",
    "aria-current": current ? ("page" as const) : undefined,
    onClick: item.onSelect,
  }
  const content = (
    <>
      <Icon aria-hidden="true" />
      <span>{item.label}</span>
    </>
  )
  return item.href !== undefined ? (
    <a href={item.href} {...shared}>
      {content}
    </a>
  ) : (
    <button type="button" {...shared}>
      {content}
    </button>
  )
}

export function MziziTvNav({
  items,
  sidebarItems,
  activeId,
  sidebarHeader,
  hideAfter = 10_000,
  paused = false,
  onSidebarChange,
  onIdleChange,
  className,
  children,
  ...props
}: MziziTvNavProps) {
  const root = React.useRef<HTMLDivElement>(null)
  const screen = React.useRef<HTMLDivElement>(null)
  const bar = React.useRef<HTMLElement>(null)
  const sidebar = React.useRef<HTMLElement>(null)
  const [idle, setIdle] = React.useState(false)
  const [open, setOpen] = React.useState(false)
  const latest = React.useRef({ onSidebarChange, onIdleChange })
  React.useEffect(() => {
    latest.current = { onSidebarChange, onIdleChange }
  })

  const focusCurrent = React.useCallback(() => {
    const at = bar.current?.querySelector<HTMLElement>('[aria-current="page"]')
    const first = (part: HTMLElement | null) =>
      part?.querySelector<HTMLElement>('[data-slot="tv-nav-item"]')
    const inBar = at ?? first(bar.current)
    if (inBar) return inBar.focus()
    // With no bar the screen is where the remote stays, and the sidebar only where the screen has nothing.
    if (screen.current?.contains(document.activeElement)) return
    ;((screen.current && landingIn(screen.current)) ?? first(sidebar.current))?.focus()
  }, [])

  /** One arrow press. The sidebar, the screen and the bar each keep to themselves, and meet only here. */
  const move = React.useCallback(
    (key: string): boolean => {
      const from = document.activeElement
      const place = [sidebar, screen, bar].find((part) => part.current?.contains(from))
      if (!place?.current) return false
      const rtl = getComputedStyle(place.current).direction === "rtl"
      if (place === sidebar && key === (rtl ? "ArrowLeft" : "ArrowRight")) {
        focusCurrent()
        return true
      }
      if (!moveFocus(place.current, key)) return false
      if (document.activeElement !== from) return true
      // Nothing further that way in this part.
      if (place === screen && key === "ArrowDown") focusCurrent()
      if (place === bar && key === (rtl ? "ArrowRight" : "ArrowLeft") && sidebar.current)
        landingIn(sidebar.current)?.focus()
      if (place === bar && key === "ArrowUp") {
        const rows = screen.current?.querySelectorAll<HTMLElement>("[data-remote-row]") ?? []
        Array.from(rows)
          .filter((row) => !row.closest('[data-remote-column="alone"]'))
          .map(landingIn)
          .filter(Boolean)
          .pop()
          ?.focus()
      }
      return true
    },
    [focusCurrent]
  )

  // The remote always has a place to start from, also once a dialog has closed.
  React.useEffect(() => {
    if (!paused && !root.current?.contains(document.activeElement)) focusCurrent()
  }, [paused, focusCurrent])

  React.useEffect(() => {
    if (paused) return
    let timer: ReturnType<typeof setTimeout> | undefined
    let resting = false
    /** The key that woke the bar. Its release is held back as well: Space presses on release. */
    let woke: string | undefined

    const rest = (next: boolean) => {
      if (resting === next) return
      resting = next
      setIdle(next)
      latest.current.onIdleChange?.(next)
    }
    const countDown = () => {
      clearTimeout(timer)
      if (hideAfter <= 0) return
      timer = setTimeout(() => {
        if (isTyping()) return countDown()
        rest(true)
        focusCurrent()
      }, hideAfter)
    }
    const hold = (event: Event) => {
      event.preventDefault()
      event.stopImmediatePropagation()
    }

    const onKeyDown = (event: KeyboardEvent) => {
      const { key } = event
      // Held down, the key that woke the bar goes on doing nothing.
      if (resting || (event.repeat && woke === key)) {
        woke = key
        hold(event)
        rest(false)
        countDown()
        return
      }
      woke = undefined
      countDown()
    }
    // On the way back up, so that a control's own use of the arrows, such as tabs, comes first.
    const onUnclaimedKey = (event: KeyboardEvent) => {
      const { key } = event
      if (event.defaultPrevented || event.altKey || event.ctrlKey || event.metaKey) return
      if (BACK.has(key)) {
        if (!sidebar.current?.contains(document.activeElement)) return
        event.preventDefault()
        focusCurrent()
      } else if (key === "Enter" || key.startsWith("Arrow")) {
        const active = document.activeElement
        if (!active || active === document.body) {
          event.preventDefault()
          focusCurrent()
        } else if (move(key)) event.preventDefault()
      }
    }
    const onKeyUp = (event: KeyboardEvent) => {
      if (woke !== event.key) return
      woke = undefined
      hold(event)
    }
    const onPointer = () => {
      rest(false)
      countDown()
    }

    countDown()
    // In the capture phase, so that nothing on the screen sees the key that only wakes the bar.
    window.addEventListener("keydown", onKeyDown, true)
    window.addEventListener("keydown", onUnclaimedKey)
    window.addEventListener("keyup", onKeyUp, true)
    window.addEventListener("pointermove", onPointer, true)
    window.addEventListener("pointerdown", onPointer, true)
    return () => {
      clearTimeout(timer)
      rest(false)
      window.removeEventListener("keydown", onKeyDown, true)
      window.removeEventListener("keydown", onUnclaimedKey)
      window.removeEventListener("keyup", onKeyUp, true)
      window.removeEventListener("pointermove", onPointer, true)
      window.removeEventListener("pointerdown", onPointer, true)
    }
  }, [paused, hideAfter, focusCurrent, move])

  const changeSidebar = (next: boolean) => {
    if (next === open) return
    setOpen(next)
    onSidebarChange?.(next)
  }

  return (
    <div
      ref={root}
      data-slot="mzizi-tv-nav"
      data-idle={idle || undefined}
      data-paused={paused || undefined}
      className={className}
      {...props}
    >
      <nav
        ref={sidebar}
        aria-label="Everything in the app"
        data-slot="tv-nav-sidebar"
        data-state={open ? "open" : "closed"}
        onFocus={() => changeSidebar(true)}
        onBlur={(event) => {
          if (!event.currentTarget.contains(event.relatedTarget)) changeSidebar(false)
        }}
      >
        {sidebarHeader && (
          <div data-slot="tv-nav-sidebar-header">
            <SectionErrorBoundary section="Sidebar header" fallback={null}>
              {sidebarHeader}
            </SectionErrorBoundary>
          </div>
        )}
        {sidebarItems.length > 0 && (
          <ul>
            {sidebarItems.map((item) => (
              <li key={item.id} data-remote-row="">
                <Item item={item} current={item.id === activeId} />
              </li>
            ))}
          </ul>
        )}
      </nav>
      <div ref={screen} data-slot="tv-nav-screen">
        <PageErrorBoundary resetKey={activeId}>{children}</PageErrorBoundary>
      </div>
      {items.length > 0 && (
        <nav ref={bar} aria-label="Main" data-slot="tv-nav-bar">
          {/* Shows that there is more to the left. */}
          <PanelLeft aria-hidden="true" />
          <ul data-remote-row="">
            {items.map((item) => (
              <li key={item.id}>
                <Item item={item} current={item.id === activeId} />
              </li>
            ))}
          </ul>
        </nav>
      )}
    </div>
  )
}
