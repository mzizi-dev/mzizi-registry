/**
 * AccountPanel (React) — who is signed in, the app's own account actions, and
 * sign-out, in a panel that the header's profile button opens: give that
 * button this panel's `id` as its `popovertarget`. A popover, so Escape and a
 * press outside close it and it needs no script. Sign-out is a POST form, not
 * a link, so no other page can trigger it.
 *
 * AccountMenu is the same content with a button of its own, for a top bar that
 * has no icon group.
 *
 * It carries no class: the look is in `styles/pattern/mzizi-shell.css`, which
 * an app loads once.
 *
 * Implements contract `app/account-panel` beside `app-account-panel.astro`,
 * with the same markup.
 */
import type { ReactNode } from "react"

import { Icon } from "@/components/ui/site-icon"

interface AccountPanelProps {
  /** The panel's id, for the `popoverTarget` of the button that opens it. */
  id?: string
  /** The panel's accessible name. */
  label?: string
  name?: string | null
  email?: string | null
  /** Where the sign-out form posts. Omit to leave sign-out to the children. */
  signOutAction?: string
  signOutLabel?: string
  children?: ReactNode
}

function AccountPanel({
  id = "account-panel",
  label = "Your account",
  name = null,
  email = null,
  signOutAction,
  signOutLabel = "Sign out",
  children,
}: AccountPanelProps) {
  const hasChildren =
    children !== undefined && children !== null && children !== false && children !== ""
  return (
    <div
      id={id}
      popover="auto"
      role="dialog"
      aria-label={label}
      data-slot="account-panel"
      data-look="shell"
    >
      <div data-slot="account-panel-person">
        <p data-slot="account-panel-name">{name ?? "Signed in"}</p>
        {email && <p data-slot="account-panel-email">{email}</p>}
      </div>
      {hasChildren && <div data-slot="account-panel-actions">{children}</div>}
      {signOutAction && (
        <form method="post" action={signOutAction} data-slot="account-panel-sign-out">
          <button type="submit" data-slot="account-panel-button">
            <Icon name="log-out" />
            {signOutLabel}
          </button>
        </form>
      )}
    </div>
  )
}

export { AccountPanel, type AccountPanelProps }
