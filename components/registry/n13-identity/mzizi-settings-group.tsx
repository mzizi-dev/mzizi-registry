/**
 * SettingsGroup (React) — one group on a Profile or Settings page: a small
 * title, a line about it, and a card. With `rows` the card holds SettingsRow
 * parts edge to edge, with a line between them; without, it has room for a
 * form. `settings-layout` has the parts for a page with a menu of sections.
 *
 * It carries no class: the look is in `styles/pattern/mzizi-profile.css`,
 * which an app loads once.
 *
 * Implements contract `app/settings-group` beside `mzizi-settings-group.astro`,
 * with the same markup.
 */
import type { ReactNode } from "react"

interface SettingsGroupProps {
  title: string
  description?: string
  /** Keep the title for screen readers only, when the tab already says it. */
  hideTitle?: boolean
  /** The children are SettingsRow parts. */
  rows?: boolean
  children?: ReactNode
}

function SettingsGroup({
  title,
  description,
  hideTitle = false,
  rows = false,
  children,
}: SettingsGroupProps) {
  return (
    <section aria-label={title} data-slot="mzizi-settings-group">
      <h2 data-slot={hideTitle ? "profile-spoken" : "settings-group-title"}>{title}</h2>
      {description && <p data-slot="settings-group-description">{description}</p>}
      <div data-slot="settings-group-card" data-rows={rows ? "" : undefined}>
        {children}
      </div>
    </section>
  )
}

export { SettingsGroup, type SettingsGroupProps }
