"use client"

import * as React from "react"

import { cn } from "@/lib/utils"
import { EmptyState } from "@/components/ui/app-empty-state"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

type MineralColor = "cobalt" | "tanzanite" | "malachite" | "gold" | "terracotta"

interface CategoryItem {
  name: string
  icon?: React.ReactNode
  count?: number
  href?: string
  mineral?: MineralColor
}

interface CategoryBrowserProps extends Omit<React.ComponentProps<"div">, "onSelect"> {
  categories: CategoryItem[]
  onSelect?: (name: string) => void
  /** The list is still on its way: it doesn't say yet that there is nothing in it. */
  loading?: boolean
  /** Draws the failed or the not found version: the list didn't come. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  /** What it says when there is nothing in it. */
  emptyTitle?: string
  emptyMessage?: string
}

const MINERAL_STYLES: Record<MineralColor, { bg: string; text: string; border: string }> = {
  cobalt: {
    bg: "bg-cobalt/10",
    text: "text-cobalt-text",
    border: "border-cobalt/20",
  },
  tanzanite: {
    bg: "bg-tanzanite/10",
    text: "text-tanzanite-text",
    border: "border-tanzanite/20",
  },
  malachite: {
    bg: "bg-malachite/10",
    text: "text-malachite-text",
    border: "border-malachite/20",
  },
  gold: {
    bg: "bg-gold/10",
    text: "text-gold-text",
    border: "border-gold/20",
  },
  terracotta: {
    bg: "bg-terracotta/10",
    text: "text-terracotta-text",
    border: "border-terracotta/20",
  },
}

function CategoryBrowser({
  className,
  categories,
  onSelect,
  loading = false,
  state,
  onRetry,
  emptyTitle = "No categories yet",
  emptyMessage,
  ...props
}: CategoryBrowserProps) {
  const failed = loading ? undefined : state
  if (failed || (!loading && categories.length === 0))
    return (
      <div data-slot="category-browser" className={className} {...props}>
        {failed ? (
          <SectionErrorBoundary
            section="The categories"
            look="plain"
            level={3}
            state={failed}
            onRetry={onRetry}
          />
        ) : (
          <EmptyState look="plain" level={3} title={emptyTitle} message={emptyMessage} />
        )}
      </div>
    )

  return (
    <div
      data-slot="category-browser"
      data-portal="https://mzizi.dev/components/category-browser"
      role="navigation"
      aria-label="Categories"
      className={cn("grid grid-cols-2 gap-3 sm:grid-cols-3 md:grid-cols-4", className)}
      {...props}
    >
      {categories.map((category) => {
        const mineral = category.mineral ?? "cobalt"
        const styles = MINERAL_STYLES[mineral]
        const Comp = category.href ? "a" : "button"

        return (
          <Comp
            key={category.name}
            data-slot="category-card"
            className={cn(
              "flex flex-col items-center gap-2 rounded-[var(--radius-xl,17px)] border p-4 text-center transition-all hover:border-border-control",
              styles.bg,
              styles.border
            )}
            {...(category.href
              ? { href: category.href }
              : { type: "button" as const, onClick: () => onSelect?.(category.name) })}
          >
            {category.icon && <div className={cn("text-2xl", styles.text)}>{category.icon}</div>}
            <span className="text-sm font-medium">{category.name}</span>
            {category.count !== undefined && (
              <span className={cn("text-xs font-medium", styles.text)}>{category.count}</span>
            )}
          </Comp>
        )
      })}
    </div>
  )
}

export { CategoryBrowser, type CategoryItem, type CategoryBrowserProps, type MineralColor }
