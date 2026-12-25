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
   - `floating` (default): a pill 17px in from the sides and 21px off the
     bottom, 70px tall and at most 448px wide, as Mukoko Weather and
     Mukoko News draw it. The current item sits on a tint, and
     `middle` holds the page's own controls between the first item and
     the rest. The page fades out behind it, so rows never show
     through or past the bar.

   Every item takes an equal share of the bar, whether there are two or
   five, and the bar's padding is the same on every side. Five names do not
   fit five equal shares on a phone under 360px: there each item is as wide
   as its name, with the room left over shared equally. Beside a `middle`,
   the items keep to their own width.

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
export const BOTTOM_NAV_CLEARANCE = "max-md:pb-[calc(6.5625rem+env(safe-area-inset-bottom,0px))]"

const HIDE = { sm: "sm:hidden", md: "md:hidden", never: "" }
const FOCUS = "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary"
/** The current item's name: the accent with a little of the text colour, 4.5:1 on its tint in every brand. */
const CURRENT_NAME =
  "text-[color-mix(in_oklab,var(--brand-accent,var(--color-primary,#00B0FF))_70%,var(--foreground))]"
/**
 * Larger text (the bar under 16.5rem, 264px at the normal size): the other places show only their icon,
 * at most 32px, in a slot as wide as it, and the current place keeps its name in the rest. Each
 * name stays in its link for a screen reader.
 */
const LARGE_TEXT =
  "@max-[16.5rem]/bottom-nav:[&>a]:flex-none @max-[16.5rem]/bottom-nav:[&>a]:px-[0.25em] @max-[16.5rem]/bottom-nav:[&>a[aria-current=page]]:flex-auto @max-[16.5rem]/bottom-nav:[&>a>svg]:size-[min(1.5rem,32px)] @max-[16.5rem]/bottom-nav:[&>a:not([aria-current=page])>span:last-child]:sr-only"
const VARIANT = {
  docked:
    "h-20 items-center border-t bg-card/90 px-[var(--space-control-gap-dense,7px)] pb-[env(safe-area-inset-bottom)] backdrop-blur-xl",
  // As tall as a 62pt phone tab bar, a 5px inset round the current place; neither the inset nor
  // the screen's edge grows with text. spacing-floor: exception the bar's inset, under its 5px floor at no size.
  floating:
    "@container/bottom-nav h-[3.875rem] max-w-md items-stretch rounded-full border bg-card p-[min(0.3125rem,5px)] shadow-[0_8px_24px_-10px_rgb(0_0_0/0.25)]",
}
const OVER = {
  docked: "fixed inset-x-0 bottom-0",
  floating: "fixed inset-x-[min(1.125rem,18px)] bottom-[calc(env(safe-area-inset-bottom,0px)+1rem)] mx-auto",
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

  function slot(item: BottomNavItem) {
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
        className={cn(
          // spacing-floor: exception an icon over its own name.
          "relative flex min-h-[3rem] flex-col items-center justify-center gap-1",
          "text-[0.75rem] leading-4 font-medium transition-colors",
          hasMiddle
            ? "min-w-[45px] px-1.5 min-[390px]:min-w-[56px] min-[390px]:px-3"
            : cn(
                // Equal slots, two to five, never wider than their share.
                "min-w-0 flex-1 px-[min(0.3125rem,5px)]",
                // spacing-floor: exception a small phone: the name is centred in its slot, which is the room round it.
                "max-[359.98px]:px-0"
              ),
          floating ? "rounded-full" : "rounded-[var(--radius-md,12px)]",
          // The current place fills its slot, edge to edge and top to bottom.
          floating && active && "bg-muted",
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
        <Icon className="size-6 shrink-0 stroke-[1.75]" />
        {showLabels && (
          <span className={cn("max-w-full truncate", active && CURRENT_NAME)}>{item.label}</span>
        )}
      </a>
    )
  }

  const slots = items.map(slot)

  const bar = (
    <nav
      data-slot="mzizi-bottom-nav"
      data-portal="https://mzizi.dev/components/mzizi-bottom-nav"
      data-variant={variant}
      aria-label={label}
      className={cn(
        "z-50 flex border-border",
        VARIANT[variant],
        // spacing-floor: exception the least room between two names, so they never touch.
        hasMiddle ? "gap-2" : "gap-[var(--space-pill-gap-dense,3px)]",
        floating && !hasMiddle && LARGE_TEXT,
        (inFlow ? IN_FLOW : OVER)[variant],
        HIDE[hideFrom],
        className
      )}
    >
      {hasMiddle ? (
        <>
          {slots[0]}
          <div
            data-slot="mzizi-bottom-nav-middle"
            className="flex min-w-0 flex-1 items-center justify-center gap-2"
          >
            {middle}
          </div>
          {slots.slice(1)}
        </>
      ) : (
        slots
      )}
    </nav>
  )
  if (!floating || inFlow) return bar
  return (
    <>
      <div
        aria-hidden="true"
        data-slot="mzizi-bottom-nav-fade"
        className={cn(
          // Solid up to 0.5rem above the bar's top (1rem below it, 3.875rem tall), beside its round ends too, then fading out.
          "pointer-events-none fixed inset-x-0 bottom-0 z-40 h-[calc(env(safe-area-inset-bottom,0px)+6.5rem)] bg-[linear-gradient(to_top,var(--background)_calc(env(safe-area-inset-bottom,0px)+5.375rem),transparent)]",
          HIDE[hideFrom]
        )}
      />
      {bar}
    </>
  )
}
