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
   - `floating` (default): up to four items in a pill, 62px tall, and a
     fifth as its own round button to the pill's right, 18px in from the
     sides (12px under 360px) and 16px off the bottom, at most 448px wide,
     on a solid strip in the page's own colour. The current item fills its
     slot in the muted colour, and
     `middle` holds the page's own controls between the first item and
     the rest. No row shows through, beside or between them.

   Up to four items take equal slots of the pill, and its 5px inset is the
   same on every side; a fifth shows its icon only and keeps its name for a
   screen reader. With larger text, the other items in the pill show only
   their icon and the current item keeps its name; every name stays in its
   link. Beside a `middle`, or with a centre button, every item stays in
   the pill at its own width.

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
  className?: string
}

/** Bottom padding that keeps a page's last row clear of the menu, on a phone. */
export const BOTTOM_NAV_CLEARANCE = "max-md:pb-[calc(6rem+env(safe-area-inset-bottom,0px))]"

const HIDE = { sm: "sm:hidden", md: "md:hidden", never: "" }
const FOCUS = "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary"
/** The current item's name: the accent with a little of the text colour, 4.5:1 on its tint in every brand. */
const CURRENT_NAME =
  "text-[color-mix(in_oklab,var(--brand-accent,var(--color-primary,#00B0FF))_70%,var(--foreground))]"
/**
 * Larger text (the pill under 13rem, 208px at the normal size): the other places show only their icon,
 * at most 32px, in a slot as wide as it, and the current place keeps its name in the rest. Each
 * name stays in its link for a screen reader.
 */
const LARGE_TEXT =
  "@max-[13rem]/bottom-nav:[&>a]:flex-none @max-[13rem]/bottom-nav:[&>a]:min-w-0 @max-[13rem]/bottom-nav:[&>a]:px-[0.125em] @max-[13rem]/bottom-nav:[&>a[aria-current=page]]:flex-auto @max-[13rem]/bottom-nav:[&>a[aria-current=page]]:px-[0.25em] @max-[13rem]/bottom-nav:[&>a:not([aria-current=page])>span:last-child]:sr-only"
/** The pill: up to four places, a 5px inset round the current one; neither grows with text. */
// spacing-floor: exception the pill's inset, under its 5px floor at no size.
const PILL =
  "@container/bottom-nav flex min-w-0 flex-auto items-stretch rounded-full border border-border bg-card p-[min(0.3125rem,5px)] shadow-[0_8px_24px_-10px_rgb(0_0_0/0.25)]"
/** The fifth place: a round button to the pill's right, as wide as the pill is tall, its icon only. */
const ASIDE =
  // spacing-floor: exception the round button's icon is centred in it, which is the room round it.
  "w-[calc(max(min(3.125rem,50px),min(1.5rem,32px)+1.25rem+6px)+2*min(0.3125rem,5px)+2px)] flex-none !p-0 border border-border bg-card shadow-[0_8px_24px_-10px_rgb(0_0_0/0.25)]"
/** The solid strip in the page's own colour behind the floating bar, from 0.5rem above it to the foot of the screen. */
const STRIP =
  "before:absolute before:-top-2 before:bottom-[calc(-1rem-env(safe-area-inset-bottom,0px))] before:left-1/2 before:-z-10 before:w-screen before:-translate-x-1/2 before:border-t before:border-border before:bg-background before:content-['']"
const VARIANT = {
  docked:
    "h-20 items-center border-t bg-card/90 px-[var(--space-control-gap-dense,7px)] pb-[env(safe-area-inset-bottom)] backdrop-blur-xl",
  // Four places in a pill and a fifth as a round button beside it, 8px apart; the screen's edge does not grow with text.
  floating: "max-w-md items-stretch gap-[min(0.5rem,8px)] max-[359.98px]:gap-[min(0.375rem,6px)]",
}
const OVER = {
  docked: "fixed inset-x-0 bottom-0",
  floating:
    "fixed inset-x-[min(1.125rem,18px)] max-[359.98px]:inset-x-[min(0.5rem,8px)] bottom-[calc(env(safe-area-inset-bottom,0px)+1rem)] mx-auto",
}
const IN_FLOW = {
  docked: "relative w-full shrink-0",
  floating:
    "relative mx-auto mt-[9px] mb-[calc(env(safe-area-inset-bottom,0px)+0.5625rem)] w-[calc(100%-2.25rem)] shrink-0",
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

  function slot(item: BottomNavItem, aside = false) {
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
      <a
        key={item.id}
        href={item.href}
        aria-current={active ? "page" : undefined}
        aria-label={showLabels ? undefined : item.label}
        data-aside={aside || undefined}
        className={cn(
          // spacing-floor: exception an icon over its own name.
          "relative flex min-h-[min(3.125rem,50px)] flex-col items-center justify-center gap-1 py-[3px]",
          "text-[0.75rem] leading-4 font-medium transition-colors",
          hasMiddle
            ? "min-w-[45px] px-1.5 min-[390px]:min-w-[56px] min-[390px]:px-3"
            : // Equal slots, up to four; a long name widens its own slot a little and the others give way.
              // spacing-floor: exception the room round a name inside its slot, less on smaller phones.
              "min-w-fit flex-1 px-[min(0.375rem,6px)] max-[389.98px]:px-[min(0.3125rem,5px)] max-[359.98px]:px-[min(0.25rem,4px)]",
          floating ? "rounded-full" : "rounded-[var(--radius-md,12px)]",
          // Before the current place's own colours, which replace the round button's.
          aside && ASIDE,
          // The current place fills its slot, edge to edge and top to bottom.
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
          <span className={cn("max-w-full truncate", active && CURRENT_NAME, aside && "sr-only")}>{item.label}</span>
        )}
      </a>
    )
  }

  // Four in the pill; a fifth stands outside it, to its right, as its own round button.
  const plain = floating && !hasMiddle && !items.some((item) => item.isFab)
  const slots = items.map((item, i) => slot(item, plain && i === 4))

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
          <div data-slot="mzizi-bottom-nav-group" className={cn(PILL, LARGE_TEXT)}>
            {plain ? slots.slice(0, 4) : slots}
          </div>
          {plain && slots[4]}
        </>
      )}
    </nav>
  )
  return bar
}
