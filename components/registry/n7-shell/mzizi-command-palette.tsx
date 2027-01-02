"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { Search } from "@/lib/icons"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   NYUCHI COMMAND PALETTE — Layer 7 App Shell
   Global search + actions. Cmd+K / Ctrl+K.
   ═══════════════════════════════════════════════════════════════ */

interface CommandItem {
  id: string
  label: string
  description?: string
  icon?: React.ReactNode
  category?: string
  shortcut?: string
  /** Architecture node (1–10) — renders as a mineral-coloured N-chip. */
  node?: number
  onSelect: () => void
}

/**
 * Node → mineral colour. Full static class strings (never constructed) so
 * Tailwind keeps them, per the design-system styling rule. Colours resolve
 * from the globals.css `--color-<mineral>` tokens.
 */
const NODE_MINERAL: Record<number, string> = {
  1: "text-terracotta-text",
  2: "text-cobalt-text",
  3: "text-tanzanite-text",
  4: "text-gold-text",
  5: "text-malachite-text",
  6: "text-cobalt-text",
  7: "text-gold-text",
  8: "text-sodalite-text",
  9: "text-copper-text",
  10: "text-sodalite-text",
}

interface MziziCommandPaletteProps {
  open: boolean
  onOpenChange: (open: boolean) => void
  items?: CommandItem[]
  recentItems?: CommandItem[]
  placeholder?: string
  onSearch?: (query: string) => void
  loading?: boolean
  /** Draws the failed or the not found version: the search went wrong. What was used lately still shows. */
  state?: "failed" | "missing"
  /** Searches again. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}

export function MziziCommandPalette({
  open,
  onOpenChange,
  items = [],
  recentItems = [],
  placeholder = "Search or type a command...",
  onSearch,
  loading = false,
  state,
  onRetry,
  className,
}: MziziCommandPaletteProps) {
  useMziziHarness("command-palette")
  const [query, setQuery] = React.useState("")
  const inputRef = React.useRef<HTMLInputElement>(null)

  // Keyboard shortcut
  React.useEffect(() => {
    function handleKey(e: KeyboardEvent) {
      if ((e.metaKey || e.ctrlKey) && e.key === "k") {
        e.preventDefault()
        onOpenChange(!open)
      }
      if (e.key === "Escape" && open) onOpenChange(false)
    }
    document.addEventListener("keydown", handleKey)
    return () => document.removeEventListener("keydown", handleKey)
  }, [open, onOpenChange])

  React.useEffect(() => {
    if (open) {
      setQuery("")
      inputRef.current?.focus()
    }
  }, [open])
  React.useEffect(() => {
    onSearch?.(query)
  }, [query, onSearch])

  if (!open) return null

  const pick = (item: CommandItem) => {
    item.onSelect()
    onOpenChange(false)
  }

  return (
    <>
      <div
        className="fixed inset-0 z-50 bg-scrim"
        onClick={() => onOpenChange(false)}
        aria-hidden="true"
      />
      <div
        data-slot="mzizi-command-palette"
        data-portal="https://mzizi.dev/components/mzizi-command-palette"
        role="dialog"
        aria-label="Command palette"
        aria-modal="true"
        className={cn(
          "fixed inset-x-4 top-[15%] z-50 mx-auto max-w-lg overflow-hidden rounded-xl border border-border bg-popover shadow-2xl",
          className
        )}
      >
        {/* Search input */}
        <div className="flex items-center border-b border-border px-4">
          <Search className="shrink-0 text-muted-foreground" size={16} />
          <input
            ref={inputRef}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder={placeholder}
            className="flex-1 bg-transparent px-3 py-4 text-sm outline-none placeholder:text-muted-foreground"
            aria-label="Search commands"
          />
          {loading && (
            <div className="size-4 animate-spin rounded-full border-2 border-muted border-t-primary" />
          )}
        </div>

        {/* Results */}
        <div className="max-h-[60vh] overflow-y-auto p-2" role="listbox">
          {query.length === 0 && recentItems.length > 0 && (
            <SectionErrorBoundary
              section="Recent"
              look="plain"
              level={3}
              resetKey={recentItems}
              onRetry={onRetry}
            >
              <Recent items={recentItems} onPick={pick} />
            </SectionErrorBoundary>
          )}
          {!(state && loading) && (
            <SectionErrorBoundary
              section="Search"
              look="plain"
              level={3}
              state={state}
              resetKey={items}
              onRetry={onRetry}
            >
              <Results items={items} onPick={pick} />
            </SectionErrorBoundary>
          )}
          {query.length > 0 && items.length === 0 && !loading && !state && (
            <p className="py-8 text-center text-sm text-muted-foreground">No results found</p>
          )}
        </div>

        {/* Keyboard hint bar */}
        <div className="flex items-center gap-4 border-t border-border px-4 py-2 text-sm text-muted-foreground">
          <span className="flex items-center gap-2">
            <kbd className="rounded border border-border bg-muted px-1.5 py-0.5 font-mono text-sm">
              ↑
            </kbd>
            <kbd className="rounded border border-border bg-muted px-1.5 py-0.5 font-mono text-sm">
              ↓
            </kbd>
            navigate
          </span>
          <span className="flex items-center gap-2">
            <kbd className="rounded border border-border bg-muted px-1.5 py-0.5 font-mono text-sm">
              ↵
            </kbd>
            select
          </span>
          <span className="ml-auto flex items-center gap-2">
            <kbd className="rounded border border-border bg-muted px-1.5 py-0.5 font-mono text-sm">
              esc
            </kbd>
            close
          </span>
        </div>
      </div>
    </>
  )
}

interface ListProps {
  items: CommandItem[]
  onPick: (item: CommandItem) => void
}

/** What was used lately. Drawn inside a boundary, so that a broken one leaves the search. */
function Recent({ items, onPick }: ListProps) {
  return (
    <div>
      <p className="px-2 py-1.5 text-xs font-medium text-muted-foreground">Recent</p>
      {items.map((item) => (
        <button
          key={item.id}
          onClick={() => onPick(item)}
          role="option"
          className="flex min-h-control-sm pointer-coarse:min-h-touch-min w-full items-center gap-3 rounded-sm px-3 py-2 text-left text-sm transition-colors hover:bg-foreground/6 focus-visible:bg-foreground/6 focus-visible:outline-none"
        >
          {item.icon}
          <span>{item.label}</span>
        </button>
      ))}
    </div>
  )
}

/** What was found, by its kind. Drawn inside a boundary too. */
function Results({ items, onPick }: ListProps) {
  const grouped = items.reduce<Record<string, CommandItem[]>>((acc, item) => {
    const cat = item.category || "Results"
    ;(acc[cat] ||= []).push(item)
    return acc
  }, {})

  return (
    <>
      {Object.entries(grouped).map(([cat, catItems]) => (
        <div key={cat}>
          <p className="px-2 py-1.5 text-xs font-medium text-muted-foreground">{cat}</p>
          {catItems.map((item) => (
            <button
              key={item.id}
              onClick={() => onPick(item)}
              role="option"
              className="flex min-h-control-sm pointer-coarse:min-h-touch-min w-full items-center justify-between gap-3 rounded-sm px-3 py-2 text-left text-sm transition-colors hover:bg-foreground/6 focus-visible:bg-foreground/6 focus-visible:outline-none"
            >
              <div className="flex min-w-0 items-center gap-3">
                {item.icon}
                <div className="min-w-0">
                  <p className="truncate">{item.label}</p>
                  {item.description && (
                    <p className="truncate text-xs text-muted-foreground">{item.description}</p>
                  )}
                </div>
              </div>
              {item.node ? (
                <span
                  className={cn(
                    "shrink-0 rounded-full border border-current px-1.5 py-0.5 font-mono text-sm font-semibold",
                    NODE_MINERAL[item.node] ?? "text-muted-foreground"
                  )}
                >
                  N{item.node}
                </span>
              ) : (
                item.shortcut && (
                  <kbd className="shrink-0 rounded bg-muted px-1.5 py-0.5 font-mono text-sm text-muted-foreground">
                    {item.shortcut}
                  </kbd>
                )
              )}
            </button>
          ))}
        </div>
      ))}
    </>
  )
}

export type { CommandItem, MziziCommandPaletteProps }
