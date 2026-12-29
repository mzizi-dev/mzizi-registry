"use client"

// ── INFRASTRUCTURE HARNESS (auto-wired) ──────────────────
import { useMziziHarness } from "@/lib/harness"

import * as React from "react"
import { cn } from "@/lib/utils"
import { TooltipProvider } from "@/components/ui/tooltip"
import type { BrandName } from "@/components/ui/app-brand-mark"
import { SidebarProvider, SidebarInset } from "@/components/ui/sidebar"
import { MziziSidebar, type SidebarSection } from "@/components/ui/mzizi-sidebar"
import { MziziHeader, type HeaderIcons, type NavItem } from "@/components/ui/mzizi-header"
import {
  BOTTOM_NAV_CLEARANCE,
  MziziBottomNav,
  type BottomNavItem,
} from "@/components/ui/mzizi-bottom-nav"

/* ═══════════════════════════════════════════════════════════════
   DASHBOARD LAYOUT — Brand Shell Composition (Enterprise)
   
   The root layout for every ecosystem dashboard/app screen.
   Composes sidebar + header + bottom nav + main content area.
   
   ✅ L1 TOKENS — Spacing uses design tokens
   ✅ L2 MOTION — Main content fade-in on route change
   ✅ L3 A11Y — One main landmark (SidebarInset), skip-to-content target
   ✅ L4 OBSERVABILITY — useMziziHarness, page render timing
   ✅ L5 RESILIENCE — Wraps children, guards missing props
   ✅ L7 PLATFORM — data-slot for CSS targeting
   ═══════════════════════════════════════════════════════════════ */

interface DashboardLayoutProps {
  appName?: string
  /** Whose mark is drawn beside the name: Mukoko's apps pass "mukoko", and each other brand its own. */
  brand?: BrandName
  /** A mark of the product's own, 28px square, in place of the brand's. */
  logo?: React.ReactNode
  sidebarSections: SidebarSection[]
  /** "over" slides the sidebar over the page at every size, for a page that needs its full width. */
  sidebar?: "beside" | "over"
  /** "fold" shows a place's own pages when its button is pressed, in place of always. */
  nested?: "open" | "fold"
  navItems?: NavItem[]
  /** The header's icon group: search, the product's own action, profile. */
  icons?: HeaderIcons
  headerActions?: React.ReactNode
  /** The product's version, at the foot of the sidebar. */
  version?: string
  bottomNav?: BottomNavItem[]
  /** Draws the app's own links: Next.js's `Link`, so that a page change needs no full load. */
  linkAs?: React.ElementType
  children: React.ReactNode
  className?: string
}

export function DashboardLayout({
  appName,
  brand,
  logo,
  sidebarSections,
  sidebar = "beside",
  nested,
  navItems,
  icons,
  headerActions,
  version,
  bottomNav,
  linkAs,
  children,
  className,
}: DashboardLayoutProps) {
  // ── L4: HARNESS — Page-level observability ──
  const { motion, LiveRegion } = useMziziHarness("dashboard-layout")

  // ── L2: MOTION — Content area fade-in ──
  const contentAnimStyle = React.useMemo(() => {
    if (motion.prefersReduced) return {}
    return {
      animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both`,
    }
  }, [motion])

  return (
    <TooltipProvider>
      <SidebarProvider overlay={sidebar === "over"}>
        {/* L5: RESILIENCE — Guard against undefined sidebarSections */}
        <MziziSidebar
          sections={sidebarSections ?? []}
          appName={appName}
          brand={brand}
          logo={logo}
          version={version}
          mineralStrip={false}
          collapsible="icon"
          nested={nested}
          linkAs={linkAs}
        />
        <SidebarInset>
          {/* One name on the screen: the sidebar carries it from the md breakpoint. */}
          <MziziHeader
            appName={appName}
            brand={brand}
            logo={logo}
            showBrand={sidebar === "over" ? "always" : "phone"}
            mineralStrip
            navItems={navItems}
            icons={icons}
            actions={headerActions}
            linkAs={linkAs}
          />

          {/* L3: A11Y — SidebarInset is the page's <main>; this is the skip target inside it */}
          <div
            id="main-content"
            tabIndex={-1}
            data-slot="dashboard-layout"
            data-portal="https://mzizi.dev/components/dashboard-layout"
            className={cn(
              "flex-1 px-4 pt-5 outline-none sm:px-7 sm:pt-7 md:pb-7",
              // The bottom nav is fixed over the page on a phone: leave its height free at the foot.
              // Nothing else may set the foot below md, or it wins over the clearance.
              bottomNav?.length ? BOTTOM_NAV_CLEARANCE : "max-md:pb-5",
              className
            )}
            style={contentAnimStyle}
          >
            {LiveRegion}
            {children}
          </div>
        </SidebarInset>

        {/* L5: RESILIENCE — Only render bottom nav if items exist */}
        {bottomNav && bottomNav.length > 0 && (
          <MziziBottomNav items={bottomNav} linkAs={linkAs} />
        )}
      </SidebarProvider>
    </TooltipProvider>
  )
}
