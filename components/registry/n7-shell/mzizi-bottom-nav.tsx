"use client"

// ── INFRASTRUCTURE HARNESS (auto-wired) ──
// Every brand component participates in observability, motion, a11y,
// and health monitoring via the harness. Zero manual config.

import * as React from "react"
import { usePathname } from "next/navigation"
import { cn } from "@/lib/utils"
import { Plus } from "@/lib/icons"

/* ═══════════════════════════════════════════════════════════════
   MZIZI BOTTOM NAV — N7 shell

   An app's main menu on a phone: up to five items, with an optional
   raised centre button for the one thing people create.

   - `docked`: a full-width bar on the bottom edge, the current item
     under a short accent bar.
   - `floating` (default): up to five items in one pill, 68px tall, 18px
     in from the sides (8px under 360px) and 16px off the bottom, at most
     448px wide, on a solid strip in the page's own colour, so no row shows
     through or beside it. `middle` holds the page's own controls between
     the first item and the rest.

   Each item is one button that holds its icon and its name, and the items
   share the pill equally, however many there are; a long name takes a
   little from the others. The current item fills its share in the muted
   colour, with the pill's 5px inset the same on every side. An item with
   `aside` stands to the pill's right instead, as its own round button: it
   shows its icon only and keeps its name for a screen reader. With larger
   text, the other items show only their icon and the current item keeps its
   name; every name stays in its link. Beside a `middle`, every item stays
   in the pill at its own width.

   The names are 12px, under Mzizi's 14px minimum, so that five of them
   have even room (owner, 2026-12-25). It is the one exception:
   `CAPTION_EXCEPTIONS` in `lib/tokens/roles.source.ts`.

   The current item carries aria-current="page", so it is never told by
   colour alone. Every item keeps its label for assistive technology
   when `showLabels` is off.

   The bar is fixed over the page: put `BOTTOM_NAV_CLEARANCE` on the
   page's own scroll area, so its last row is never underneath. With
   `inFlow` it stands where it is placed instead, for a page such as a
   chat that fills the screen and has its own field at the foot.
   ═══════════════════════════════════════════════════════════════ */

export interface BottomNavItem {
  /** Unique identifier */
  id: string
  /** Display label */
  label: string
  /** Route path */
  href: string
  /** Default icon */
  icon: React.ComponentType<{ className?: string }>
  /** Active state icon (optional, falls back to icon) */
  activeIcon?: React.ComponentType<{ className?: string }>
  /**
   * `floating` only: sets this one item apart, to the pill's right, as a round button that shows its icon only.
   * For the one thing that is not like the others, such as search or create.
   */
  aside?: boolean
  /** Whether this item is the center FAB */
  isFab?: boolean
  /** FAB click handler (overrides href for FAB items) */
  onFabClick?: () => void
}

export interface MziziBottomNavProps {
  items: BottomNavItem[]
  /** Override active detection (useful for client-side routing) */
  activeId?: string
  /** The menu's accessible name. */
  label?: string
  variant?: "docked" | "floating"
  /** Print each item's label under its icon. */
  showLabels?: boolean
  /** `floating` only: the page's own controls, between the first item and the rest. */
  middle?: React.ReactNode
  /** The width from which the menu is hidden, because a sidebar takes over. */
  hideFrom?: "sm" | "md" | "never"
  /** Stands below the page, in the normal flow, in place of over it. No fade is drawn. */
  inFlow?: boolean
  /** Draws the app's own links: Next.js's `Link`, so that a page change needs no full load. */
  linkAs?: React.ElementType
  className?: string
}

/** Bottom padding that keeps a page's last row clear of the menu, on a phone. */
export const BOTTOM_NAV_CLEARANCE = "max-md:pb-[calc(6.5625rem+env(safe-area-inset-bottom,0px))]"

const HIDE = { sm: "sm:hidden", md: "md:hidden", never: "" }
const FOCUS = "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary"
/** The current item's name: the accent with a little of the text colour, 4.5:1 on its tint in every brand. */
const CURRENT_NAME =
  "text-[color-mix(in_oklab,var(--brand-accent,var(--color-primary,#00B0FF))_70%,var(--foreground))]"
/**
 * An item's own share of the pill: each starts as wide as one (the ::before) and all give way together when a
 * long name needs a little more, so the names stay evenly spaced and none runs past the pill.
 */
const SHARE: Record<number, string> = {
  1: "before:w-[100cqi]",
  2: "before:w-[50cqi]",
  3: "before:w-[33.33cqi]",
  4: "before:w-[25cqi]",
  5: "before:w-[20cqi]",
}
/**
 * Larger text (the pill under 13rem, or 16.25rem with five): the other places show only their icon, at most 32px,
 * each at least 45px wide, and the current place keeps its name. Each name stays in its link for a screen reader.
 */
const LARGE_TEXT =
  "@max-[13rem]/bottom-nav:[&>a]:before:hidden @max-[13rem]/bottom-nav:[&>a:not([aria-current=page])]:flex-[1_0_45px] @max-[13rem]/bottom-nav:[&>a:not([aria-current=page])>span:last-child]:sr-only"
const LARGE_TEXT_FIVE =
  "@max-[16.25rem]/bottom-nav:[&>a]:before:hidden @max-[16.25rem]/bottom-nav:[&>a:not([aria-current=page])]:flex-[1_0_45px] @max-[16.25rem]/bottom-nav:[&>a:not([aria-current=page])>span:last-child]:sr-only"
/** The pill: up to five places, a 5px inset round the current one; neither grows with text. */
// spacing-floor: exception the pill's inset, under its 5px floor at no size.
const PILL =
  "@container/bottom-nav flex min-w-0 flex-auto items-stretch rounded-full border border-border bg-card p-[min(0.3125rem,5px)] shadow-[0_8px_24px_-10px_rgb(0_0_0/0.25)]"
/** An item set apart: a round button to the pill's right, as wide as the pill is tall, its icon only. */
const ASIDE =
  // spacing-floor: exception the round button's icon is centred in it, which is the room round it.
  "w-[calc(max(min(3.5rem,56px),min(1.5rem,32px)+1rem+9px)+2*min(0.3125rem,5px)+2px)] max-[359.98px]:w-[calc(max(min(3.0625rem,49px),min(1.5rem,32px)+1rem+9px)+2*min(0.3125rem,5px)+2px)] flex-none !p-0 border border-border bg-card shadow-[0_8px_24px_-10px_rgb(0_0_0/0.25)]"
/** The solid strip in the page's own colour behind the floating bar, from 0.5rem above it to the foot of the screen. */
const STRIP =
  "before:absolute before:-top-2 before:bottom-[calc(-1rem-env(safe-area-inset-bottom,0px))] before:left-[calc(50%-var(--strip-room,0px)/2)] before:-z-10 before:w-screen before:-translate-x-1/2 before:border-t before:border-border before:bg-background before:content-['']"
const VARIANT = {
  docked:
    "h-20 items-center border-t bg-card/90 px-[var(--space-control-gap-dense,7px)] pb-[env(safe-area-inset-bottom)] backdrop-blur-xl",
  // The pill and an item set apart, 8px apart; the screen's edge does not grow with text.
  floating: "max-w-md items-stretch gap-[min(0.5rem,8px)] max-[359.98px]:gap-[min(0.375rem,6px)]",
}
const OVER = {
  docked: "fixed inset-x-0 bottom-0",
  floating:
    "fixed right-[min(var(--space-page-x,1.3125rem),21px)] left-[calc(min(var(--space-page-x,1.3125rem),21px)+var(--strip-room,0px))] max-[359.98px]:right-[min(0.5rem,8px)] max-[359.98px]:left-[calc(min(0.5rem,8px)+var(--strip-room,0px))] bottom-[calc(env(safe-area-inset-bottom,0px)+1rem)] mx-auto",
}
const IN_FLOW = {
  docked: "relative w-full shrink-0",
  floating:
    "relative mx-auto mt-[9px] mb-[calc(env(safe-area-inset-bottom,0px)+0.5625rem)] w-[calc(100%-2*min(var(--space-page-x,1.3125rem),21px))] shrink-0",
}

export function MziziBottomNav({
  items,
  activeId,
  label = "Main menu",
  variant = "floating",
  showLabels = true,
  middle,
  hideFrom = "md",
  inFlow = false,
  linkAs: AppLink = "a",
  className,
}: MziziBottomNavProps) {
  const pathname = usePathname()
  const floating = variant === "floating"
  const hasMiddle = floating && middle != null

  function isActive(item: BottomNavItem): boolean {
    if (activeId) return activeId === item.id
    // There is no address yet while an app starts, or in one without a router.
    if (!pathname) return false
    if (item.href === "/") return pathname === "/"
    return pathname === item.href || pathname.startsWith(item.href + "/")
  }

  function slot(item: BottomNavItem, aside = false, share = "") {
    /* ── Centre button ──────────────────────────────────── */
    if (item.isFab) {
      return (
        <button
          key={item.id}
          type="button"
          onClick={item.onFabClick}
          aria-label={item.label}
          className={cn(
            "flex size-[53px] shrink-0 cursor-pointer items-center justify-center self-center rounded-full",
            !floating && "-translate-y-6",
            "bg-[var(--brand-accent,var(--color-primary,#00B0FF))] shadow-[0_4px_20px_var(--brand-accent-glow,rgba(100,255,218,0.3))]",
            "transition-transform active:scale-95",
            FOCUS
          )}
        >
          <Plus className="size-[27px] text-background" strokeWidth={2.5} />
        </button>
      )
    }

    /* ── Item ───────────────────────────────────────────── */
    const active = isActive(item)
    const Icon = active && item.activeIcon ? item.activeIcon : item.icon
    return (
      <AppLink
        key={item.id}
        href={item.href}
        aria-current={active ? "page" : undefined}
        aria-label={showLabels ? undefined : item.label}
        data-aside={aside || undefined}
        className={cn(
          // spacing-floor: exception an icon over its own name.
          "relative flex min-h-[min(3.5rem,56px)] flex-col items-center justify-center py-[3px] max-[359.98px]:min-h-[min(3.0625rem,49px)]",
          "text-[0.75rem] leading-4 font-medium transition-colors",
          hasMiddle && "min-w-[45px] px-1.5 min-[390px]:min-w-[56px] min-[390px]:px-3",
          share && ["min-w-0 flex-auto before:content-['']", share],
          // spacing-floor: exception the room round a name inside its slot, less on smaller phones.
          !floating &&
            "min-w-fit flex-1 px-[min(0.375rem,6px)] max-[389.98px]:px-[min(0.3125rem,5px)] max-[359.98px]:px-[min(0.25rem,4px)]",
          floating ? "rounded-full" : "rounded-[var(--radius-md,12px)]",
          // Before the current place's own colours, which replace the round button's.
          aside && ASIDE,
          // The current place fills its share, edge to edge and top to bottom.
          floating && active && (aside ? "bg-muted shadow-[inset_0_0_0_min(0.3125rem,5px)_var(--card),0_8px_24px_-10px_rgb(0_0_0/0.25)]" : "bg-muted"),
          active
            ? "text-[var(--brand-accent,var(--color-primary,#00B0FF))]"
            : "text-muted-foreground",
          FOCUS
        )}
      >
        {/* Docked: a short accent bar over the current item */}
        {active && !floating && (
          <span
            aria-hidden="true"
            className="absolute -top-[9px] h-[3px] w-7 rounded-full bg-[var(--brand-accent,var(--color-primary,#00B0FF))]"
          />
        )}
        <Icon className="size-[min(1.5rem,32px)] shrink-0 stroke-[1.75]" />
        {showLabels && (
          // spacing-floor: exception an icon over its own name, and the room round a name in its share.
          <span
            className={cn(
              "mt-[3px] w-max max-w-full truncate",
              share && "mx-[min(0.4375rem,7px)]",
              active && CURRENT_NAME,
              aside && "sr-only"
            )}
          >
            {item.label}
          </span>
        )}
      </AppLink>
    )
  }

  // An item set apart stands outside the pill, to its right.
  const apart = floating && !hasMiddle ? items.find((item) => item.aside && !item.isFab) : undefined
  const inside = items.filter((item) => item !== apart)
  const share = floating && !hasMiddle ? (SHARE[inside.length] ?? SHARE[5]) : ""
  const slots = inside.map((item) => slot(item, false, share))

  const bar = (
    <nav
      data-slot="mzizi-bottom-nav"
      data-portal="https://mzizi.dev/components/mzizi-bottom-nav"
      data-variant={variant}
      aria-label={label}
      className={cn(
        "z-50 flex border-border",
        VARIANT[variant],
        !floating && "gap-[var(--space-pill-gap-dense,3px)]",
        (inFlow ? IN_FLOW : OVER)[variant],
        floating && !inFlow && STRIP,
        HIDE[hideFrom],
        className
      )}
    >
      {!floating ? (
        slots
      ) : hasMiddle ? (
        <div data-slot="mzizi-bottom-nav-group" className={cn(PILL, "gap-2")}>
          {slots[0]}
          <div
            data-slot="mzizi-bottom-nav-middle"
            className="flex min-w-0 flex-1 items-center justify-center gap-2"
          >
            {middle}
          </div>
          {slots.slice(1)}
        </div>
      ) : (
        <>
          <div
            data-slot="mzizi-bottom-nav-group"
            className={cn(PILL, inside.length > 4 ? LARGE_TEXT_FIVE : LARGE_TEXT)}
          >
            {slots}
          </div>
          {apart && slot(apart, true)}
        </>
      )}
    </nav>
  )
  return bar
}
