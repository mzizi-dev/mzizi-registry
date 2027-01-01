"use client"

// ── INFRASTRUCTURE HARNESS (auto-wired) ──────────────────
// Layer 4: Observability — scoped logger, render timing, health
// Layer 2: Motion — entry animation, reduced-motion safe
// Layer 3: A11y — LiveRegion for dynamic announcements
import { useMziziHarness } from "@/lib/harness"

import * as React from "react"
import { usePathname } from "next/navigation"
import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { ChevronRight, Lock, X } from "@/lib/icons"
import { BrandMark, type BrandName } from "@/components/ui/app-brand-mark"
import { MineralStrip } from "@/components/ui/site-mineral-strip"
import { ThemeToggle } from "@/components/theme-toggle"
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupContent,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuBadge,
  SidebarMenuItem,
  SidebarMenuButton,
  SidebarMenuSub,
  SidebarMenuSubButton,
  SidebarMenuSubItem,
  SidebarRail,
  SidebarSeparator,
  useSidebar,
} from "@/components/ui/sidebar"

/* ═══════════════════════════════════════════════════════════════
   NYUCHI SIDEBAR — Brand Shell Component (Enterprise)
   
   FULLY WIRED into the Nyuchi 7-layer architecture:
   
   ✅ L1 TOKENS — CSS custom properties (--color-*, --radius-*)
   ✅ L2 MOTION — Stagger animation for nav items on mount
   ✅ L3 A11Y — ARIA navigation landmark, focus ring tokens
   ✅ L4 OBSERVABILITY — useMziziHarness, scoped logging
   ✅ L5 RESILIENCE — Graceful degradation for missing sections
   ✅ L6 I18N — No hardcoded strings, semantic labels
   ✅ L7 PLATFORM — data-slot for CSS targeting
   ═══════════════════════════════════════════════════════════════ */

export interface SidebarItem {
  label: string
  href: string
  icon?: React.ComponentType<{ className?: string }>
  badge?: string | number
  active?: boolean
  /**
   * Why the person can't open it, in a few words: "Super admins only". The row says so, is not a
   * link and carries no address, and its own `children` are not drawn. The server still has to
   * refuse the page.
   */
  locked?: string
  children?: SidebarItem[]
}

export interface SidebarSection {
  label?: string
  items: SidebarItem[]
}

interface MziziSidebarProps {
  sections: SidebarSection[]
  appName?: string
  /**
   * The word beside the mark, where the mark already says the rest: "Family" for Bundu Family.
   * `appName` stays the home link's name for screen readers.
   */
  shortName?: string
  /** Whose mark is drawn: Mukoko's apps pass "mukoko", and each other brand its own. */
  brand?: BrandName
  /** A mark of the product's own, 28px square, in place of the brand's. */
  logo?: React.ReactNode
  header?: React.ReactNode
  footer?: React.ReactNode
  /** The product's version, at the foot. */
  version?: string
  /** The mineral strip down the left edge. Leave off where the page draws it. Over the page it is always drawn. */
  mineralStrip?: boolean
  collapsible?: "offcanvas" | "icon" | "none"
  /**
   * How a place's own pages are shown: "open" always lists them, "fold" puts a button beside the place that
   * shows and hides them. The place that holds the page being shown starts open.
   */
  nested?: "open" | "fold"
  variant?: "sidebar" | "floating" | "inset"
  /** Draws the app's own links: Next.js's `Link`, so that a page change needs no full load. */
  linkAs?: React.ElementType
  className?: string
}

/** On a locked row, in place of a link's own look: readable, never faded, with no hover and no pointer. */
const LOCKED = cn(
  "h-auto min-h-[45px] cursor-default text-muted-foreground md:pointer-fine:min-h-[33px]",
  "hover:bg-transparent hover:text-muted-foreground active:bg-transparent active:text-muted-foreground",
  // A press does nothing, but the pointer still shows the collapsed rail's tooltip.
  "aria-disabled:pointer-events-auto aria-disabled:opacity-100",
  "focus-visible:outline-[length:var(--focusRing-width,2px)]",
  "focus-visible:outline-ring",
  "focus-visible:outline-offset-[var(--focusRing-offset,2px)]"
)

/**
 * A place the person can't open: its name, the reason in words and a padlock. As in `app-side-nav`,
 * it is no link and has no address, and Tab still reaches it, so a screen reader reads the reason.
 */
function LockedRow({ item, nested = false }: { item: SidebarItem; nested?: boolean }) {
  const id = React.useId()
  const Icon = nested ? undefined : item.icon
  const row = (
    <a
      role="link"
      aria-disabled="true"
      tabIndex={0}
      aria-labelledby={`${id}-label`}
      aria-describedby={`${id}-reason`}
    >
      {Icon && <Icon className="size-4" />}
      {/* The collapsed rail has room for one picture: the words stay for a screen reader. */}
      <span className="min-w-0 flex-1 group-data-[collapsible=icon]:sr-only">
        <span id={`${id}-label`} className="block truncate">
          {item.label}
        </span>
        <span
          id={`${id}-reason`}
          data-slot="mzizi-sidebar-reason"
          className="block text-sm [overflow-wrap:anywhere]"
        >
          {item.locked}
        </span>
      </span>
      <Lock
        aria-hidden="true"
        data-slot="mzizi-sidebar-lock"
        className={cn("size-4", Icon && "group-data-[collapsible=icon]:hidden")}
      />
    </a>
  )
  if (nested)
    return (
      <SidebarMenuSubButton asChild className={LOCKED}>
        {row}
      </SidebarMenuSubButton>
    )
  return (
    <SidebarMenuButton
      asChild
      tooltip={{
        children: (
          <span>
            <span className="block font-medium">{item.label}</span>
            <span className="block">{item.locked}</span>
          </span>
        ),
      }}
      className={LOCKED}
    >
      {row}
    </SidebarMenuButton>
  )
}

/** A place's own pages. With `fold`, a button at the end of the place's row shows and hides them. */
function Pages({
  fold,
  label,
  holdsPage,
  children,
}: {
  fold: boolean
  label: string
  /** The page being shown is the place or one of these, so they start open, and open when it becomes so. */
  holdsPage: boolean
  children: React.ReactNode
}) {
  const id = React.useId()
  const [open, setOpen] = React.useState(holdsPage)
  const [held, setHeld] = React.useState(holdsPage)
  if (held !== holdsPage) {
    setHeld(holdsPage)
    if (holdsPage) setOpen(true)
  }
  if (!fold) return children
  return (
    <>
      <button
        type="button"
        data-slot="mzizi-sidebar-fold"
        aria-expanded={open}
        aria-controls={id}
        aria-label={`Pages in ${label}`}
        onClick={() => setOpen(!open)}
        className={cn(
          "absolute top-0 right-0 flex size-[45px] cursor-pointer items-center justify-center rounded-full md:pointer-fine:size-[33px]",
          "text-muted-foreground hover:bg-sidebar-accent hover:text-sidebar-accent-foreground",
          "focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring",
          "group-data-[collapsible=icon]:hidden"
        )}
      >
        <ChevronRight
          aria-hidden="true"
          className={cn("size-4 transition-transform motion-reduce:transition-none", open && "rotate-90")}
        />
      </button>
      <div id={id} hidden={!open}>
        {children}
      </div>
    </>
  )
}

export function MziziSidebar({
  sections,
  appName,
  shortName,
  brand = "nyuchi",
  logo,
  header,
  footer,
  version,
  mineralStrip = false,
  collapsible = "icon",
  nested = "open",
  variant = "sidebar",
  linkAs: AppLink = "a",
  className,
}: MziziSidebarProps) {
  const name = shortName || appName
  const pathname = usePathname()
  const { isMobile, setOpenMobile } = useSidebar()

  // Over the page, choosing a place closes it: the page behind is the one just asked for.
  // Not on the first render: an app may load this only when the menu is first opened.
  const shown = React.useRef(pathname)
  React.useEffect(() => {
    if (shown.current === pathname) return
    shown.current = pathname
    setOpenMobile(false)
  }, [pathname, setOpenMobile])
  // A link to the page already shown, or to another part of it, leaves the pathname as it was.
  const closeOnLink = (event: React.MouseEvent) => {
    // A locked place leads nowhere, so pressing it leaves the menu open.
    if ((event.target as Element).closest("a:not([aria-disabled=true])")) setOpenMobile(false)
  }

  // ── L4: HARNESS — Connect to observability + motion + a11y ──
  const { motion, LiveRegion } = useMziziHarness("sidebar")

  function isActive(href: string): boolean {
    if (!pathname) return false
    if (href === "/") return pathname === "/"
    return pathname === href || pathname.startsWith(href + "/")
  }

  // ── L2: MOTION — Stagger delay for nav items ──
  const itemAnimStyle = React.useCallback(
    (index: number) => {
      if (motion.prefersReduced) return {}
      return {
        animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both`,
        animationDelay: `${motion.staggerDelay(index)}ms`,
      }
    },
    [motion]
  )

  return (
    <Sidebar
      data-slot="mzizi-sidebar"
      data-portal="https://mzizi.dev/components/mzizi-sidebar"
      collapsible={collapsible}
      variant={variant}
      className={cn(className)}
    >
      {/* L3: A11y — LiveRegion for dynamic announcements */}
      {LiveRegion}

      {/* Over the page the sidebar covers the page's strip, so it draws its own at the same edge. */}
      {(mineralStrip || isMobile) && <MineralStrip />}

      {/* The strip lies 6px over the left edge, so an open sidebar starts its rows after it. */}
      <SidebarHeader onClick={closeOnLink} className="pl-[15px] group-data-[collapsible=icon]:pl-2">
        {header != null ? (
          <SectionErrorBoundary section="Sidebar header" size="inline">{header}</SectionErrorBoundary>
        ) : (
          <AppLink
            href="/"
            className={cn(
              "flex min-h-[45px] min-w-0 items-center gap-2 px-2",
              // spacing-floor: exception the collapsed rail shows only the mark, centred, with no text.
              "group-data-[collapsible=icon]:justify-center group-data-[collapsible=icon]:px-0",
              /* L3: A11y — Focus ring using design tokens */
              "focus-visible:outline-[length:var(--focusRing-width,2px)]",
              "focus-visible:outline-ring",
              "focus-visible:outline-offset-[var(--focusRing-offset,2px)]",
              "rounded-sm"
            )}
            aria-label={appName || shortName ? `${appName ?? shortName} home` : "Home"}
          >
            <span data-slot="mzizi-sidebar-logo" className="flex shrink-0 items-center">
              <SectionErrorBoundary section="Mark" fallback={null}>
                {logo ?? <BrandMark brand={brand} loading="eager" decorative={!!name} />}
              </SectionErrorBoundary>
            </span>
            {name && (
              <span className="truncate font-serif text-lg font-semibold group-data-[collapsible=icon]:hidden">
                {name}
              </span>
            )}
          </AppLink>
        )}
        {isMobile && (
          <button
            type="button"
            aria-label="Close menu"
            onClick={() => setOpenMobile(false)}
            className="absolute top-2 right-2 flex size-[45px] cursor-pointer items-center justify-center rounded-full bg-sidebar hover:bg-sidebar-accent focus-visible:outline-2 focus-visible:outline-ring"
          >
            <X aria-hidden="true" className="size-[21px]" />
          </button>
        )}
      </SidebarHeader>

      {/* The strip takes 6px of the panel's left edge, so the line starts after it. */}
      <SidebarSeparator
        className={cn((mineralStrip || isMobile) && "ml-[14px] group-data-[collapsible=icon]:ml-2")}
      />

      {/* spacing-floor: exception the collapsed rail centres its icons, so it takes no edge padding. */}
      <SidebarContent onClick={closeOnLink} className="pl-[6px] group-data-[collapsible=icon]:pl-0">
        {/* L5: RESILIENCE — Guard against empty/undefined sections */}
        {(sections ?? []).map((section, sectionIdx) => (
          <SidebarGroup key={section.label ?? sectionIdx}>
            {section.label && <SidebarGroupLabel>{section.label}</SidebarGroupLabel>}
            <SidebarGroupContent>
              <nav aria-label={section.label || "Navigation"}>
                <SidebarMenu>
                  {(section.items ?? []).map((item, itemIdx) => {
                    const active = item.active ?? isActive(item.href)
                    const Icon = item.icon
                    const folds = nested === "fold" && !!item.children?.length

                    if (item.locked)
                      return (
                        <SidebarMenuItem
                          key={item.href}
                          style={itemAnimStyle(sectionIdx * 10 + itemIdx)}
                        >
                          <LockedRow item={item} />
                        </SidebarMenuItem>
                      )

                    return (
                      <SidebarMenuItem
                        key={item.href}
                        /* L2: MOTION — Stagger animation per item */
                        style={itemAnimStyle(sectionIdx * 10 + itemIdx)}
                      >
                        <SidebarMenuButton
                          asChild
                          isActive={active}
                          tooltip={item.label}
                          className={cn(
                            /* L1: TOKENS — Active state uses brand accent */
                            active &&
                              "bg-primary/10 text-foreground",
                            /* L3: A11y — Focus ring tokens + min touch target */
                            "min-h-[45px] md:pointer-fine:min-h-[33px]",
                            folds && "pr-[45px] group-data-[collapsible=icon]:pr-2",
                            "focus-visible:outline-[length:var(--focusRing-width,2px)]",
                            "focus-visible:outline-ring",
                            "focus-visible:outline-offset-[var(--focusRing-offset,2px)]"
                          )}
                        >
                          <AppLink href={item.href} aria-current={active ? "page" : undefined}>
                            {Icon && <Icon className={cn("size-4", active && "text-primary")} />}
                            <span>{item.label}</span>
                          </AppLink>
                        </SidebarMenuButton>

                        {/* L1: TOKENS — Badge uses mineral accent */}
                        {item.badge != null && (
                          <SidebarMenuBadge className={cn(
                              folds && "right-[45px]",
                              // In the middle of a row of 45px, and of 36px under a mouse.
                              "bg-primary/15 font-semibold text-foreground peer-data-[size=default]/menu-button:top-[11px] md:pointer-fine:peer-data-[size=default]/menu-button:top-1.5"
                            )}>
                            {item.badge}
                          </SidebarMenuBadge>
                        )}

                        {/* L5: RESILIENCE — Guard against undefined children */}
                        {item.children && item.children.length > 0 && (
                          <Pages
                            fold={nested === "fold"}
                            label={item.label}
                            holdsPage={active || item.children.some((c) => c.active ?? isActive(c.href))}
                          >
                            <SidebarMenuSub>
                              {item.children.map((child) => {
                                if (child.locked)
                                  return (
                                    <SidebarMenuSubItem key={child.href}>
                                      <LockedRow item={child} nested />
                                    </SidebarMenuSubItem>
                                  )
                                const childActive = child.active ?? isActive(child.href)
                                return (
                                  <SidebarMenuSubItem key={child.href}>
                                    <SidebarMenuSubButton
                                      asChild
                                      isActive={childActive}
                                      className={cn(
                                        childActive &&
                                          "text-primary",
                                        "min-h-[45px] md:pointer-fine:min-h-[33px]",
                                        "focus-visible:outline-[length:var(--focusRing-width,2px)]",
                                        "focus-visible:outline-ring"
                                      )}
                                    >
                                      <AppLink
                                        href={child.href}
                                        aria-current={childActive ? "page" : undefined}
                                      >
                                        <span>{child.label}</span>
                                      </AppLink>
                                    </SidebarMenuSubButton>
                                  </SidebarMenuSubItem>
                                )
                              })}
                            </SidebarMenuSub>
                          </Pages>
                        )}
                      </SidebarMenuItem>
                    )
                  })}
                </SidebarMenu>
              </nav>
            </SidebarGroupContent>
          </SidebarGroup>
        ))}
      </SidebarContent>

      <SidebarFooter>
        {footer != null ? (
          <SectionErrorBoundary section="Sidebar footer" size="inline">
            {footer}
          </SectionErrorBoundary>
        ) : (
          <div className="flex items-center justify-between px-2 py-1">
            <ThemeToggle />
            {version && (
              <span className="font-mono text-sm text-muted-foreground group-data-[collapsible=icon]:hidden">
                {version}
              </span>
            )}
          </div>
        )}
      </SidebarFooter>

      <SidebarRail />
    </Sidebar>
  )
}
