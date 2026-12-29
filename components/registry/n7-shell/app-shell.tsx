"use client"

/**
 * AppShell (React) — the signed-in frame of an app or console, laid out like
 * a product dashboard and using the whole viewport: a fixed left sidebar
 * (16.25rem; a 3.5rem icon rail when collapsed) and a main column that fills
 * the rest of the width. No centred page container.
 *
 * Sidebar, top to bottom: `workspace` (a WorkspaceSwitcher), `search` (a
 * QuickSearch), `nav` (a SideNav), and a footer with the collapse toggle and
 * `sidebarFooter`. Main column: a thin top bar (`brand` on phones, then
 * `actions`, e.g. TopBarAction, and `account`, e.g. AccountMenu), the page
 * (children) in <main id="main">, and a quiet footer (`footerLinks`,
 * `footer`). Put a CommandPalette in `overlay`. A `header` takes the top
 * bar's place and carries the menu button and the collapse toggle itself, and
 * `styles/pattern/mzizi-shell.css` gives the sidebar the look beside it.
 *
 * Below 64rem the sidebar is an off-canvas drawer (a Popover API popover
 * opened by the top bar's menu button, no script). The close control stays
 * at the bottom-left, outside the independently scrolling nav. Collapse is a real
 * checkbox; `collapsed` sets it from the server. Hydrated, the shell writes
 * the collapse choice to the `persist` cookie and lets Escape hide a
 * tooltip (WCAG 1.4.13), as the Astro build's script does; the
 * server-rendered markup already works without it.
 *
 * Implements contract `app/app-shell` beside `app-shell.astro`.
 */
import { useEffect, useRef, type ReactNode } from "react"

import { Icon } from "@/components/ui/site-icon"

interface FooterLink {
  label: string
  href: string
}

type Accent = "cobalt" | "tanzanite" | "malachite" | "gold" | "terracotta" | "sodalite" | "copper"

interface AppShellProps {
  /** Accessible name of the drawer button and the collapse toggle's noun. */
  navLabel?: string
  /** Render with the sidebar collapsed (from the app's preference cookie). With a `header`, give it to the header instead. */
  collapsed?: boolean
  /** Cookie the collapse choice is saved to ("collapsed" or "expanded"). */
  persist?: string
  footerLinks?: FooterLink[]
  /** Accessible name of the sidebar landmark. */
  sidebarLabel?: string
  /** A mineral whose brand fill colours primary actions and the current item's indicator. */
  accent?: Accent
  /**
   * On a phone: "over" lays the sidebar over the page, "slide" moves the page
   * aside, so that its edge stays in view.
   */
  drawer?: "over" | "slide"
  /** Prefix for the shell's ids; unique per page. */
  id?: string
  /** The page. */
  children?: ReactNode
  workspace?: ReactNode
  search?: ReactNode
  nav?: ReactNode
  sidebarFooter?: ReactNode
  brand?: ReactNode
  actions?: ReactNode
  account?: ReactNode
  footer?: ReactNode
  /**
   * In place of the top bar. It draws two controls itself: a button with
   * `popoverTarget={`${id}-sidebar`}`, and a checkbox with `data-shell-collapse`.
   * The React MziziHeader draws neither: it goes with MziziSidebar, not here.
   */
  header?: ReactNode
  overlay?: ReactNode
}

const has = (node: ReactNode) => node !== undefined && node !== null && node !== false && node !== ""

const ACCENTS: Accent[] = ["cobalt", "tanzanite", "malachite", "gold", "terracotta", "sodalite", "copper"]

const CSS = `
[data-slot="app-shell"] {
  --app-sidebar-w: 16.25rem;
  min-height: 100dvh;
  background: var(--background);
  color: var(--foreground);
}
${ACCENTS.map(
  (m) => `[data-slot="app-shell"][data-accent="${m}"] {
  --app-accent: var(--color-${m}-brand);
  --app-accent-foreground: var(--color-${m}-on-brand);
}`
).join("\n")}
[data-slot="app-shell"] :is(h1, h2, h3, h4, h5, h6) {
  font-family: inherit;
}
[data-slot="app-sidebar"] {
  position: fixed;
  inset: 0 auto 0 0;
  width: min(18rem, 86vw);
  height: 100dvh;
  max-height: none;
  margin: 0;
  padding: 0;
  border: 0;
  border-right: 1px solid var(--border);
  background: var(--background);
  color: var(--foreground);
  flex-direction: column;
  overflow: hidden;
}
[data-slot="app-sidebar"]:popover-open {
  display: flex;
}
[data-slot="app-sidebar"]::backdrop {
  background: color-mix(in oklab, var(--foreground) 30%, transparent);
}

[data-slot="sidebar-mobile-foot"] {
  display: flex;
  justify-content: flex-start;
  flex-shrink: 0;
  padding: 0.5rem 0.875rem calc(0.5rem + env(safe-area-inset-bottom, 0px)) max(1.25rem, env(safe-area-inset-left, 0px));
  border-top: 1px solid var(--border);
}
/* drawer="slide": on a phone the page moves aside instead of being covered,
   and its edge stays in view beside the drawer. */
@media (max-width: 63.99rem) {
  [data-slot="app-shell"][data-drawer="slide"] {
    --app-drawer-w: min(20rem, 85vw);
    overflow-x: clip;
  }
  [data-slot="app-shell"][data-drawer="slide"] > [data-slot="app-sidebar"] {
    width: var(--app-drawer-w);
  }
  /* An offset, not a transform: a bar the app pins to the screen stays pinned. */
  [data-slot="app-shell"][data-drawer="slide"] > [data-slot="app-main"] {
    position: relative;
    left: 0;
  }
  [data-slot="app-shell"][data-drawer="slide"]:has(> [data-slot="app-sidebar"]:popover-open) > [data-slot="app-main"] {
    left: var(--app-drawer-w);
  }
  @media (prefers-reduced-motion: no-preference) {
    [data-slot="app-shell"][data-drawer="slide"] > [data-slot="app-main"] {
      transition: left 200ms ease;
    }
    [data-slot="app-shell"][data-drawer="slide"] > [data-slot="app-sidebar"] {
      translate: -100% 0;
      transition:
        translate 200ms ease,
        display 200ms allow-discrete,
        overlay 200ms allow-discrete;
    }
    [data-slot="app-shell"][data-drawer="slide"] > [data-slot="app-sidebar"]:popover-open {
      translate: 0 0;
    }
    @starting-style {
      [data-slot="app-shell"][data-drawer="slide"] > [data-slot="app-sidebar"]:popover-open {
        translate: -100% 0;
      }
    }
  }
}
@media (min-width: 64rem) {
  [data-slot="sidebar-mobile-foot"] {
    display: none;
  }
  [data-slot="app-shell"] {
    display: grid;
    grid-template-columns: var(--app-sidebar-w) minmax(0, 1fr);
  }
  [data-slot="app-sidebar"] {
    display: flex;
    position: sticky;
    top: 0;
    inset: 0 auto auto 0;
    width: auto;
    height: 100dvh;
    z-index: 20;
  }
  [data-slot="app-sidebar"]::backdrop {
    display: none;
  }
  [data-slot="app-shell"]:has([data-shell-collapse]:checked) {
    --app-sidebar-w: 3.5rem;
  }
  [data-slot="app-shell"]:has([data-shell-collapse]:checked) :is(
      [data-slot="sidebar-foot"] [data-nav-text],
      [data-slot="nav-group-label"],
      [data-slot="nav-branch"],
      [data-ws-name],
      [data-qs-kbd],
      [data-slot="workspace-switcher"] [data-icon="chevrons-up-down"]
    ) {
    display: none !important;
  }
  /* These are a control's name, so they leave the eye only. */
  [data-slot="app-shell"]:has([data-shell-collapse]:checked) :is([data-nav-row] [data-nav-text], [data-qs-text], [data-slot="brand-wordmark"]) {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
  [data-slot="app-shell"]:has([data-shell-collapse]:checked) [data-slot="nav-rail-link"] {
    display: flex;
  }
  [data-slot="app-shell"]:has([data-shell-collapse]:checked) :is([data-nav-row], [data-slot="quick-search"], [data-slot="workspace-switcher"] > summary, a[data-slot="workspace-switcher"]) {
    justify-content: center;
    padding-inline: 0;
  }
  [data-slot="app-shell"]:has([data-shell-collapse]:checked) [data-slot="nav-group"] + [data-slot="nav-group"] {
    border-top: 1px solid var(--border);
    padding-top: 0.5rem;
  }
  [data-slot="app-shell"]:has([data-shell-collapse]:checked) [data-slot="nav-tip"] [data-tip-label] {
    display: block;
  }
  [data-slot="app-shell"]:has([data-shell-collapse]:checked)
    [data-slot="nav-item"]:has(> [data-nav-row]:hover, > [data-nav-row]:focus-visible)
    > [data-slot="nav-tip"] {
    display: block;
  }
  [data-slot="app-shell"]:has([data-shell-collapse]:checked) [data-slot="sidebar-head"] {
    padding-inline: 0.25rem;
  }
  [data-slot="app-shell"]:has([data-shell-collapse]:checked) [data-slot="sidebar-foot"] {
    justify-content: center;
  }
  [data-slot="app-shell"]:has([data-shell-collapse]:checked) [data-slot="sidebar-foot"] [data-icon="panel-left"] {
    transform: scaleX(-1);
  }
}
`

function AppShell({
  navLabel = "Navigation",
  sidebarLabel = "Sidebar",
  collapsed = false,
  persist,
  footerLinks = [],
  accent,
  drawer = "over",
  id = "app",
  children,
  workspace,
  search,
  nav,
  sidebarFooter,
  brand,
  actions,
  account,
  footer,
  header,
  overlay,
}: AppShellProps) {
  const ref = useRef<HTMLDivElement>(null)
  const drawerId = `${id}-sidebar`
  const collapseId = `${id}-collapse`
  const noun = navLabel.toLowerCase()
  const hasHeader = has(header)
  const hasSidebarFooter = has(sidebarFooter)
  const hasFooter = footerLinks.length > 0 || has(footer)

  useEffect(() => {
    const shell = ref.current
    if (!shell) return
    const toggle = shell.querySelector<HTMLInputElement>("[data-shell-collapse]")
    const onChange = () => {
      if (!toggle || !persist || !/^[\w-]+$/.test(persist)) return
      const secure = window.location.protocol === "https:" ? "; Secure" : ""
      document.cookie = `${persist}=${toggle.checked ? "collapsed" : "expanded"}; Path=/; Max-Age=31536000; SameSite=Lax${secure}`
    }
    // A place chosen in the drawer closes it, also where the app changes the page itself.
    const side = shell.querySelector<HTMLElement>('[data-slot="app-sidebar"]')
    const onChoose = (e: MouseEvent) => {
      if (e.metaKey || e.ctrlKey || e.shiftKey || e.altKey || !(e.target as Element).closest('a[href]:not([target="_blank"])')) return
      if (side?.matches(":popover-open")) side.hidePopover()
    }
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") shell.setAttribute("data-tips-hidden", "")
    }
    const reset = () => shell.removeAttribute("data-tips-hidden")
    toggle?.addEventListener("change", onChange)
    side?.addEventListener("click", onChoose)
    document.addEventListener("keydown", onKey)
    document.addEventListener("pointerover", reset)
    document.addEventListener("focusin", reset)
    return () => {
      toggle?.removeEventListener("change", onChange)
      side?.removeEventListener("click", onChoose)
      document.removeEventListener("keydown", onKey)
      document.removeEventListener("pointerover", reset)
      document.removeEventListener("focusin", reset)
    }
  }, [persist])

  return (
    <div ref={ref} data-slot="app-shell" data-persist={persist} data-accent={accent} data-drawer={drawer === "slide" ? "slide" : undefined} data-look={hasHeader ? "shell" : undefined}>
      <style href="mzizi-app-shell" precedence="default">
        {CSS}
      </style>
      <aside id={drawerId} popover="" aria-label={sidebarLabel} data-slot="app-sidebar">
        <div className="flex items-center gap-control-between px-2 pt-1.5" data-slot="sidebar-head">
          <div className="min-w-0 flex-1">{workspace}</div>
        </div>
        {has(search) && (
          <div className="px-2 pt-1 pb-2" data-slot="sidebar-search">
            {search}
          </div>
        )}
        <div className="min-h-0 flex-1 overflow-y-auto overscroll-contain px-2 pt-1 pb-4" data-slot="sidebar-body">
          {nav}
        </div>
        {(!hasHeader || hasSidebarFooter) && (
          <div className={`${hasSidebarFooter ? "flex" : "hidden lg:flex"} shrink-0 items-center gap-control-between border-t border-border px-2 py-1.5`} data-slot="sidebar-foot" data-wide={hasSidebarFooter ? undefined : ""}>
            {!hasHeader && (
              <>
                <input type="checkbox" id={collapseId} data-shell-collapse defaultChecked={collapsed} className="peer sr-only max-lg:hidden" />
                <label
                  data-slot="sidebar-collapse"
                  htmlFor={collapseId}
                  title={`Collapse ${noun}`}
                  className="hidden size-control-sm pointer-coarse:size-touch-min cursor-pointer lg:inline-flex items-center justify-center rounded-sm text-muted-foreground hover:bg-muted hover:text-foreground peer-focus-visible:ring-2 peer-focus-visible:ring-ring"
                >
                  <Icon name="panel-left" className="h-4 w-4" />
                  <span className="sr-only">{`Collapse ${noun}`}</span>
                </label>
              </>
            )}
            <div className="min-w-0 flex-1" data-nav-text>
              {sidebarFooter}
            </div>
          </div>
        )}
        <div data-slot="sidebar-mobile-foot">
          <button
            type="button"
            popoverTarget={drawerId}
            popoverTargetAction="hide"
            className="inline-flex size-control-sm pointer-coarse:size-touch-min shrink-0 items-center justify-center rounded-sm text-muted-foreground hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring"
            aria-label={`Close ${noun}`}
          >
            <Icon name="close" className="h-5 w-5" />
          </button>
        </div>
      </aside>

      <div className="flex min-h-dvh min-w-0 flex-col" data-slot="app-main">
        {hasHeader ? (
          header
        ) : (
          <header
            className="sticky top-0 z-30 flex h-12 shrink-0 items-center gap-control-between border-b border-border bg-background/95 px-2 backdrop-blur supports-[backdrop-filter]:bg-background/80 sm:px-4 lg:px-6"
            data-slot="app-topbar"
          >
            <button
              type="button"
              popoverTarget={drawerId}
              className="inline-flex size-control-sm pointer-coarse:size-touch-min shrink-0 items-center justify-center rounded-sm hover:bg-muted lg:hidden"
              data-slot="topbar-menu"
              aria-label={`Open ${noun}`}
            >
              <Icon name="menu" className="h-5 w-5" />
            </button>
            <div className="min-w-0 lg:hidden" data-slot="topbar-brand">{brand}</div>
            <div className="ml-auto flex min-w-0 items-center gap-control-between" data-slot="topbar-end">
              {actions}
              {account}
            </div>
          </header>
        )}

        <main id="main" tabIndex={-1} className="min-w-0 flex-1 px-4 py-5 focus:outline-none sm:px-6 lg:px-8 lg:py-6" data-slot="app-page">
          <div className="grid min-w-0 gap-5" data-slot="app-page-body">{children}</div>
        </main>

        {hasFooter && (
          <footer className="border-t border-border px-4 py-3 text-caption text-muted-foreground sm:px-6 lg:px-8" data-slot="app-footer">
            <div className="flex flex-wrap items-center justify-center gap-x-4 gap-y-control-between">
              {footerLinks.length > 0 && (
                <ul role="list" className="flex flex-wrap items-center justify-center gap-x-4 gap-y-control-between">
                  {footerLinks.map((l) => (
                    <li key={l.href}>
                      <a
                        href={l.href}
                        className="inline-flex min-h-control-sm items-center hover:text-foreground hover:underline underline-offset-4 pointer-coarse:min-h-touch-min"
                      >
                        {l.label}
                      </a>
                    </li>
                  ))}
                </ul>
              )}
              {footer}
            </div>
          </footer>
        )}
      </div>
      {overlay}
    </div>
  )
}

export { AppShell, type AppShellProps, type FooterLink }
