"use client"

import * as React from "react"
import { usePathname } from "next/navigation"

import { BrandMark, type BrandName } from "@/components/ui/app-brand-mark"
import { ThemeToggle } from "@/components/theme-toggle"
import { SidebarTrigger } from "@/components/ui/sidebar"
import { MineralStrip } from "@/components/ui/site-mineral-strip"
import { ChevronLeft, ExternalLink, Search, User } from "@/lib/icons"
import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   MZIZI HEADER — N7 shell: the Bundu header

   The one header every Bundu product opens with, left to right:

   - the seven-mineral strip down the left edge (`mineralStrip`),
   - the button that opens and closes the sidebar, or a back button,
   - the product's mark and its name in the serif,
   - the product's own sections, centred, from the md breakpoint,
   - the icon group: one capsule of plain icons in the brand accent,
     always in the same order: search, the product's own action, profile.
     A product leaves out what it does not have, so a site with no
     sign-in has no profile there. Notifications and the app switcher
     live in the profile, so its button carries the unread mark.

   63px tall on a phone and 70px from the md breakpoint, plus the
   status bar's height where there is one. It is clear at the top of a
   page and takes the page's surface once the page has scrolled.

   Everything in it is a link or a button in reading order with a
   visible focus ring, so a keyboard or a TV remote can walk through it.
   ═══════════════════════════════════════════════════════════════ */

export interface NavItem {
  label: string
  href: string
  external?: boolean
}

/** Where one of the icon group's buttons leads. */
export interface HeaderAction {
  href?: string
  onClick?: () => void
  /** Its accessible name. "Search" and "Profile" when left out. */
  label?: string
  /** Marks the button for the page being shown. */
  active?: boolean
  /** Left out under 48rem: a phone has it as the round button beside its menu, and the name keeps its line. */
  wide?: boolean
}

/** The icon group, always in this order. Leave out what the product does not have. */
export interface HeaderIcons {
  search?: HeaderAction
  /** The product's own action: create in Events, Bytes in News, share in Weather. */
  action?: HeaderAction & {
    /** An icon from `@/lib/icons`. */
    icon: React.ComponentType<{ className?: string }>
    label: string
  }
  /** The person's profile, or sign-in. Left out on a site with no sign-in. */
  profile?: HeaderAction & {
    /** Their picture, in place of the icon. */
    avatarUrl?: string
    /** Draws the unread mark, and is read out with the button's name. */
    unread?: number
  }
}

export interface PillAction {
  /** An icon from `@/lib/icons`. */
  icon: React.ComponentType<{ className?: string }>
  /** What it does, for assistive technology. */
  label: string
  onClick?: () => void
  href?: string
  /** Marks the button for the page being shown. */
  active?: boolean
  /** Left out under 48rem, where a phone has it beside its menu. */
  wide?: boolean
  avatarUrl?: string
  unread?: number
}

export interface MziziHeaderProps {
  /** The product's name, in the serif beside the mark. */
  appName?: string
  /**
   * The word beside the mark, where the mark already says the rest: "Family" for Bundu Family.
   * `appName` stays the home link's name for screen readers. On a phone under 384px the mark stands alone.
   */
  shortName?: string
  /** Whose mark is drawn: Mukoko's apps pass "mukoko", and each other brand its own. */
  brand?: BrandName
  /** A mark of the product's own, an <img> or an <svg>, in place of the brand's. Drawn 33px tall. */
  logo?: React.ReactNode
  /** Where the mark and name lead. */
  homeHref?: string
  /** The product's sections. None are drawn when left out. */
  navItems?: NavItem[]
  /** The section shown, by its href. Read from the address when left out. */
  activeHref?: string
  /** The sections' accessible name. */
  navLabel?: string
  /** The icon group: search, the product's own action, profile. */
  icons?: HeaderIcons
  /** @deprecated A free list of buttons. Use `icons`. */
  pillActions?: PillAction[]
  /** Anything else at the end, before the icon group: a status, a second button. */
  actions?: React.ReactNode
  /** The light and dark button. Drawn when there is no icon group, unless set. */
  themeToggle?: boolean
  /** When to draw the sidebar's button. Every product has a sidebar; "never" is for a page outside the app, and only it works without a SidebarProvider. */
  sidebarTrigger?: "phone" | "always" | "never"
  /** Where the mark and name show: "phone" when a sidebar carries them from the md breakpoint. */
  showBrand?: "always" | "phone"
  /** Draw the seven-mineral strip down the left edge. Leave off where the page draws it already. */
  mineralStrip?: boolean
  /** Whether the page has scrolled under the header. The header watches the window when left out. */
  scrolled?: boolean
  /** Takes the name's place once the page has scrolled. */
  scrollTitle?: string
  /** A back button in place of the sidebar's. */
  showBack?: boolean
  onBack?: () => void
  /** Draws the app's own links: Next.js's `Link`, so that a page change needs no full load. */
  linkAs?: React.ElementType
  className?: string
}

const FOCUS = "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"

/** On the capsule the ring takes the colour of its icons: the page's ring disappears on it. */
const CAPSULE_FOCUS =
  "focus-visible:outline-2 focus-visible:-outline-offset-4 focus-visible:outline-background"

/** True once the window has scrolled. Follows `given` instead when there is one. */
function useScrolled(given?: boolean) {
  const [scrolled, setScrolled] = React.useState(false)
  React.useEffect(() => {
    if (given !== undefined) return
    const read = () => setScrolled(window.scrollY > 7)
    read()
    window.addEventListener("scroll", read, { passive: true })
    return () => window.removeEventListener("scroll", read)
  }, [given])
  return given ?? scrolled
}

function IconGroup({
  actions,
  linkAs: AppLink,
}: {
  actions: PillAction[]
  linkAs: React.ElementType
}) {
  return (
    <div
      data-slot="mzizi-header-icons"
      className="flex shrink-0 items-center gap-[3px] rounded-full bg-primary p-[3px]"
    >
      {actions.map((action) => {
        const Icon = action.icon
        const shared = {
          "aria-label": action.unread ? `${action.label}, ${action.unread} unread` : action.label,
          title: action.label,
          "aria-current": action.active ? ("page" as const) : undefined,
          className: cn(
            "relative flex size-[45px] cursor-pointer items-center justify-center rounded-full text-background transition-colors",
            // Plain icons on one capsule: only the current one, or the one under a pointer, is filled.
            action.active ? "bg-background/25" : "hover:bg-background/20",
            action.wide && "max-md:hidden",
            CAPSULE_FOCUS
          ),
        }
        const glyph = (
          <>
            {action.avatarUrl ? (
              <img
                src={action.avatarUrl}
                alt=""
                className="size-[35px] rounded-full object-cover"
              />
            ) : (
              <Icon className="size-[23px]" />
            )}
            {!!action.unread && (
              <span
                aria-hidden="true"
                data-slot="mzizi-header-unread"
                className="absolute top-[7px] right-[7px] size-[11px] rounded-full border-2 border-primary bg-background"
              />
            )}
          </>
        )
        return action.href ? (
          <AppLink key={action.label} href={action.href} onClick={action.onClick} {...shared}>
            {glyph}
          </AppLink>
        ) : (
          <button key={action.label} type="button" onClick={action.onClick} {...shared}>
            {glyph}
          </button>
        )
      })}
    </div>
  )
}

export function MziziHeader({
  appName,
  shortName,
  logo,
  homeHref = "/",
  navItems = [],
  activeHref,
  navLabel = "Sections",
  icons,
  pillActions = [],
  actions,
  themeToggle,
  sidebarTrigger = "always",
  brand = "nyuchi",
  showBrand = "always",
  mineralStrip = false,
  scrolled: scrolledProp,
  scrollTitle,
  showBack = false,
  onBack,
  linkAs: AppLink = "a",
  className,
}: MziziHeaderProps) {
  const pathname = usePathname()
  const scrolled = useScrolled(scrolledProp)
  const group: PillAction[] = icons ? [] : pillActions
  if (icons?.search) group.push({ ...icons.search, icon: Search, label: icons.search.label ?? "Search" })
  if (icons?.action) group.push(icons.action)
  if (icons?.profile) group.push({ ...icons.profile, icon: User, label: icons.profile.label ?? "Profile" })
  const title = scrolled ? scrollTitle : undefined
  const name = title || shortName || appName
  const isShort = !title && !!shortName

  function isActive(item: NavItem) {
    if (activeHref !== undefined) return item.href === activeHref
    if (item.external || !pathname) return false
    if (item.href === "/") return pathname === "/"
    return pathname === item.href || pathname.startsWith(item.href + "/")
  }

  return (
    <>
      {mineralStrip && <MineralStrip />}
      <header
        data-slot="mzizi-header"
        data-portal="https://mzizi.dev/components/mzizi-header"
        data-scrolled={scrolled || undefined}
        className={cn(
          "sticky top-0 z-40 border-b pt-[env(safe-area-inset-top,0px)] transition-colors duration-300 motion-reduce:transition-none",
          scrolled ? "border-border bg-background/95 backdrop-blur-xl" : "border-transparent",
          className
        )}
      >
        <div className="flex min-h-[63px] items-center gap-3 px-[min(var(--space-page-x,1.3125rem),21px)] md:min-h-[70px] md:px-7">
          <div className="flex min-w-0 flex-1 items-center">
            {showBack ? (
              <button
                type="button"
                onClick={onBack}
                aria-label="Go back"
                className={cn(
                  // spacing-floor: exception a round button with no text; the margin lines its icon up with the page's edge.
                  "-ml-2 flex size-[45px] shrink-0 cursor-pointer items-center justify-center rounded-full text-muted-foreground hover:bg-foreground/6 hover:text-foreground",
                  FOCUS
                )}
              >
                <ChevronLeft className="size-6" />
              </button>
            ) : (
              sidebarTrigger !== "never" && (
                <SidebarTrigger
                  className={cn(
                    // spacing-floor: exception a round button with no text; the margin lines its icon up with the page's edge.
                    "-ml-[8px] text-muted-foreground md:pointer-fine:size-[45px] [&_svg]:size-[24px]",
                    sidebarTrigger === "phone" && "md:hidden"
                  )}
                />
              )
            )}
            <AppLink
              href={homeHref}
              aria-label={isShort ? `${appName ?? shortName} home` : undefined}
              className={cn(
                "flex min-h-[45px] min-w-0 items-center gap-[9px] rounded-full",
                showBrand === "phone" && "md:hidden",
                FOCUS
              )}
            >
              <span
                data-slot="mzizi-header-logo"
                className="flex shrink-0 items-center [&>img]:h-[33px] [&>img]:w-auto [&>svg]:h-[33px] [&>svg]:w-auto"
              >
                <SectionErrorBoundary section="Mark" fallback={null}>
                  {logo ?? <BrandMark brand={brand} size={33} loading="eager" decorative={!!name} />}
                </SectionErrorBoundary>
              </span>
              {name && (
                <span
                  className={cn(
                    "min-w-0 font-serif font-semibold text-foreground",
                    // A long name takes a second line before it is cut. A page's title stays on one.
                    title ? "truncate text-base leading-normal md:text-xl" : "line-clamp-2 text-[min(1.0625rem,21px)] leading-[1.2] [overflow-wrap:anywhere] min-[420px]:text-[min(1.25rem,27px)]",
                    // On the smallest phones a long name is only a few letters: the mark stands for it.
                    isShort ? "max-[383.98px]:hidden" : !title && "max-[359.98px]:sr-only"
                  )}
                >
                  {name}
                </span>
              )}
            </AppLink>
          </div>

          {navItems.length > 0 && (
            <nav aria-label={navLabel} className="hidden shrink-0 items-center gap-2 md:flex">
              {navItems.map((item) => {
                const active = isActive(item)
                // Another site is no page of the app's own.
                const Link = item.external ? "a" : AppLink
                return (
                  <Link
                    key={item.href}
                    href={item.href}
                    target={item.external ? "_blank" : undefined}
                    rel={item.external ? "noopener noreferrer" : undefined}
                    aria-current={active ? "page" : undefined}
                    className={cn(
                      "inline-flex min-h-[45px] items-center gap-2 rounded-full px-3.5 text-sm font-medium transition-colors md:pointer-fine:min-h-[33px]",
                      active
                        ? "bg-muted text-foreground"
                        : "text-muted-foreground hover:bg-foreground/6 hover:text-foreground",
                      FOCUS
                    )}
                  >
                    {item.label}
                    {item.external && (
                      <>
                        <ExternalLink aria-hidden="true" className="size-3" />
                        <span className="sr-only">(opens in a new tab)</span>
                      </>
                    )}
                  </Link>
                )
              })}
            </nav>
          )}

          <div className="flex shrink-0 items-center justify-end gap-2 md:flex-1">
            <SectionErrorBoundary section="Actions" size="inline">{actions}</SectionErrorBoundary>
            {(themeToggle ?? group.length === 0) && <ThemeToggle />}
            {group.length > 0 && <IconGroup actions={group} linkAs={AppLink} />}
          </div>
        </div>
      </header>
    </>
  )
}
