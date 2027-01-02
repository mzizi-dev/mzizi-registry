/**
 * TabNav (React) — the views of one page as links, so each view has its own
 * address, the Back button works, and nothing needs a script. It draws the same
 * bar as the tabs of Profile and Settings. A view can carry a count. Where
 * the names don't fit, `setupTabRows` of `shell-parts` lets the bar scroll in
 * its own box, with the view shown in sight; without it the bar wraps.
 *
 * It carries no class: the look is in `styles/pattern/mzizi-shell.css`, which
 * an app loads once.
 *
 * Implements contract `app/tab-nav` beside `app-tab-nav.astro`, with the same
 * markup.
 */
import { currentView } from "@/lib/app-nav"

interface Tab {
  label: string
  /** The view's address, with its query when that is what sets it apart. */
  href: string
  /** How many things are in it. */
  count?: number
}
interface TabNavProps {
  tabs: Tab[]
  /** The bar's accessible name: what the views are of. */
  label: string
  /** Said in place of the bar when there are no views, in the reader's language. Without it nothing is drawn. */
  emptyMessage?: string
  /** The view shown, by its href. Read from `requestUrl` when left out. */
  current?: string
  /** The page's address. */
  requestUrl?: string | URL
}

function TabNav({ tabs, label, emptyMessage, current: currentProp, requestUrl }: TabNavProps) {
  if (tabs.length === 0)
    return emptyMessage ? (
      <p data-slot="tab-nav-empty" data-look="shell">
        {emptyMessage}
      </p>
    ) : null
  const url = requestUrl === undefined ? null : new URL(requestUrl, "http://localhost")
  const hrefs = tabs.map((t) => t.href)
  const current = currentProp ?? (url && currentView(url, hrefs))
  return (
    <nav aria-label={label} data-slot="tab-nav" data-look="shell">
      {tabs.map((t) => (
        <a
          key={t.href}
          href={t.href}
          aria-label={t.count === undefined ? undefined : `${t.label}, ${t.count}`}
          aria-current={t.href === current ? "page" : undefined}
          data-slot="tab-nav-item"
        >
          {t.label}
          {t.count !== undefined && <span data-slot="tab-nav-count">{t.count}</span>}
        </a>
      ))}
    </nav>
  )
}

export { TabNav, type Tab, type TabNavProps }
