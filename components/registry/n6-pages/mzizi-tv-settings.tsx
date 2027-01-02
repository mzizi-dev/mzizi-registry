"use client"

import * as React from "react"

import { PageErrorBoundary } from "@/components/ui/section-error-boundary"
import { Button } from "@/components/ui/button"
import { landingIn, moveFocus } from "@/hooks/use-remote-navigation"
import { X } from "@/lib/icons"

/* ═══════════════════════════════════════════════════════════════
   MZIZI TV SETTINGS: a person's Settings on a television, for a remote.

   The sections stand down the side and the open one is beside them. A
   television has no tabs to point at, so this takes the place of
   `mzizi-profile-tabs` there. The parts inside are the same ones.

   - Up and down show each section on the way past it. Right goes into
     it, left comes back, and Back closes the page.
   - It covers the screen as a dialog. Inside `mzizi-tv-nav`, set `paused`
     there while this is open.
   - Mark each row of a section with `data-remote-row`, as
     `use-remote-navigation` describes. The parts in `mzizi-profile-parts`
     are marked already. A remote scrolls by moving focus, so give each
     part of a long text `data-remote-row` and `tabIndex={0}`.
   - A television has no files and no easy typing: send people to a phone
     for those, in `description`.
   - The look is in `styles/pattern/mzizi-tv-settings.css`.
   ═══════════════════════════════════════════════════════════════ */

export interface TvSettingsSection {
  id: string
  label: string
  icon: React.ComponentType<{ "aria-hidden"?: "true" }>
  /** One or two lines under the section's title. */
  description?: React.ReactNode
}

export interface MziziTvSettingsProps extends Omit<React.ComponentProps<"div">, "title"> {
  sections: TvSettingsSection[]
  /** The section shown. Focus starts on it. */
  activeSection: string
  onSectionChange: (id: string) => void
  onClose: () => void
  title?: string
  closeLabel?: string
}

/** What the Back button of a remote sends, on the televisions we know. */
const BACK = new Set(["Escape", "GoBack", "BrowserBack", "XF86Back"])

export function MziziTvSettings({
  sections,
  activeSection,
  onSectionChange,
  onClose,
  title = "Settings",
  closeLabel = "Close",
  children,
  ...props
}: MziziTvSettingsProps) {
  const id = React.useId()
  const page = React.useRef<HTMLDivElement>(null)
  const list = React.useRef<HTMLUListElement>(null)
  const content = React.useRef<HTMLDivElement>(null)
  // With no sections, Close is where focus lands, so that a remote always has somewhere to start.
  const landing = () =>
    list.current ? landingIn(list.current) : page.current?.querySelector<HTMLElement>("button")
  // An address can name a section that is not there.
  const active = sections.find((section) => section.id === activeSection) ?? sections[0]
  const latest = React.useRef(onClose)
  React.useEffect(() => {
    latest.current = onClose
  })

  // The remote starts on the section shown, and goes back to where it was when the page closes.
  React.useEffect(() => {
    const before = document.activeElement
    landing()?.focus()
    return () => {
      if (before instanceof HTMLElement && before.isConnected) before.focus()
    }
  }, [])

  React.useEffect(() => {
    if (content.current) content.current.scrollTop = 0
  }, [active?.id])

  React.useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const { key } = event
      if (!page.current || event.defaultPrevented) return
      if (event.altKey || event.ctrlKey || event.metaKey) return
      const at = document.activeElement
      const inside = page.current.contains(at)
      // Another dialog may be open over this one: its keys are its own.
      if (!inside && at && at !== document.body) return
      if (BACK.has(key)) {
        event.preventDefault()
        latest.current()
      } else if (!inside && key.startsWith("Arrow")) {
        event.preventDefault()
        landing()?.focus()
      } else if (key === "Enter" && at?.matches('input:is([type="radio"], [type="checkbox"])')) {
        // OK is Enter, which a browser gives to buttons and links but not to these.
        event.preventDefault()
        ;(at as HTMLInputElement).click()
      } else if (moveFocus(page.current, key)) event.preventDefault()
    }
    window.addEventListener("keydown", onKeyDown)
    return () => window.removeEventListener("keydown", onKeyDown)
  }, [])

  return (
    <div
      ref={page}
      role="dialog"
      aria-modal="true"
      aria-labelledby={`${id}-title`}
      data-slot="mzizi-tv-settings"
      {...props}
    >
      <div data-slot="tv-settings-side">
        <header data-slot="tv-settings-header">
          <h1 id={`${id}-title`}>{title}</h1>
          <Button type="button" variant="outline" data-remote-row="" onClick={onClose}>
            <X aria-hidden="true" />
            {closeLabel}
          </Button>
        </header>
        {sections.length > 0 && (
          <nav aria-label={`${title} sections`} data-remote-column="">
            <ul ref={list}>
              {sections.map(({ id: section, label, icon: Icon }) => {
                const show = () => section !== active?.id && onSectionChange(section)
                return (
                  <li key={section}>
                    <button
                      type="button"
                      data-slot="tv-settings-section"
                      data-remote-row=""
                      aria-current={section === active?.id ? "page" : undefined}
                      onFocus={show}
                      onClick={show}
                    >
                      <Icon aria-hidden="true" />
                      {label}
                    </button>
                  </li>
                )
              })}
            </ul>
          </nav>
        )}
      </div>
      <div ref={content} data-slot="tv-settings-content">
        <section aria-labelledby={active ? `${id}-section` : `${id}-title`} data-remote-column="">
          {active && (
            <header>
              <h2 id={`${id}-section`}>{active.label}</h2>
              {active.description && (
                <div data-slot="tv-settings-description">{active.description}</div>
              )}
            </header>
          )}
          <PageErrorBoundary resetKey={active?.id}>{children}</PageErrorBoundary>
        </section>
      </div>
    </div>
  )
}
