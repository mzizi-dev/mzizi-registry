/**
 * SettingsRow (React) — one setting: what it is called, what it is set to or
 * does, and why it is as it is. With `href` the whole row is a link that opens
 * it, with an arrow. Without, its control or a status is the children.
 *
 * It carries no class: the look is in `styles/pattern/mzizi-profile.css`,
 * which an app loads once.
 *
 * Implements contract `app/settings-row` beside `mzizi-settings-row.astro`,
 * with the same markup.
 */
import type { ReactNode } from "react"

import { Icon } from "@/components/ui/site-icon"
import type { IconName } from "@/lib/site-icons"

interface SettingsRowProps {
  label: string
  /** What it is set to now, or what it does. */
  description?: string | null
  /** Why it is as it is, such as "Set by your school". */
  note?: string | null
  icon?: IconName
  /** Makes the whole row a link. The children are then not drawn. */
  href?: string
  /** "danger" for deleting or leaving something. */
  tone?: "default" | "danger"
  children?: ReactNode
}

function SettingsRow({
  label,
  description = null,
  note = null,
  icon,
  href,
  tone = "default",
  children,
}: SettingsRowProps) {
  const text = (
    <>
      {icon && (
        <span data-slot="settings-row-icon">
          <Icon name={icon} />
        </span>
      )}
      <span data-slot="settings-row-text">
        <span data-slot="settings-row-label">{label}</span>
        {description && <span data-slot="settings-row-description">{description}</span>}
        {note && <span data-slot="settings-row-note">{note}</span>}
      </span>
    </>
  )
  if (href !== undefined)
    return (
      <a href={href} data-slot="mzizi-settings-row" data-tone={tone}>
        {text}
        <Icon name="chevron-right" />
      </a>
    )
  return (
    <div role="group" aria-label={label} data-slot="mzizi-settings-row" data-tone={tone}>
      {text}
      {children != null && <span data-slot="settings-row-control">{children}</span>}
    </div>
  )
}

export { SettingsRow, type SettingsRowProps }
