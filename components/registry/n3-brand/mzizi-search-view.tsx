"use client"

import * as React from "react"
import { cn } from "@/lib/utils"
import { BadgeCheck, Clock, ImageIcon, Search } from "@/lib/icons"
import { useMziziHarness } from "@/lib/harness"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   NYUCHI SEARCH VIEW — Universal Brand Component (Pre-Wired)
   
   Cross-app search results. Unified results from all domains:
   people, places, events, products, articles, groups.
   Each result type renders with its own brand card.
   
   Dynamic mineral accent per result category.
   ✅ HARNESS  ✅ TOKENS  ✅ STRICT MINERAL RULES  ✅ TOUCH 45px+
   ═══════════════════════════════════════════════════════════════ */

type ResultCategory =
  "all" | "people" | "places" | "events" | "products" | "articles" | "groups" | "jobs"

interface SearchResult {
  id: string
  type: ResultCategory
  title: string
  subtitle?: string
  imageUrl?: string
  verified?: boolean
  mineral?: "cobalt" | "tanzanite" | "malachite" | "gold" | "terracotta"
}

interface MziziSearchViewProps {
  /** Current search query */
  query?: string
  /** Search handler */
  onSearch?: (query: string) => void
  /** Active category filter */
  activeCategory?: ResultCategory
  /** Category change handler */
  onCategoryChange?: (cat: ResultCategory) => void
  /** Search results */
  results?: SearchResult[]
  /** Loading state */
  loading?: boolean
  /** Draws the failed or the not found version: the search went wrong. */
  state?: "failed" | "missing"
  /** Searches again. Without it the failed version has no button. */
  onRetry?: () => void
  /** Result click handler */
  onResultClick?: (result: SearchResult) => void
  /** Recent searches */
  recentSearches?: string[]
  /** Trending topics */
  trending?: string[]
  className?: string
}

const categoryMinerals: Record<ResultCategory, string> = {
  all: "var(--primary)",
  people: "var(--color-tanzanite)",
  places: "var(--color-gold)",
  events: "var(--color-malachite)",
  products: "var(--color-gold)",
  articles: "var(--color-cobalt)",
  groups: "var(--color-terracotta)",
  jobs: "var(--color-gold)",
}

const categories: { key: ResultCategory; label: string }[] = [
  { key: "all", label: "All" },
  { key: "people", label: "People" },
  { key: "places", label: "Places" },
  { key: "events", label: "Events" },
  { key: "products", label: "Products" },
  { key: "articles", label: "Articles" },
  { key: "groups", label: "Groups" },
  { key: "jobs", label: "Jobs" },
]

export function MziziSearchView({
  query = "",
  onSearch,
  activeCategory = "all",
  onCategoryChange,
  results = [],
  loading = false,
  state,
  onRetry,
  onResultClick,
  recentSearches = [],
  trending = [],
  className,
}: MziziSearchViewProps) {
  const { motion } = useMziziHarness("search-view")
  const animStyle = React.useMemo(
    () =>
      motion.prefersReduced
        ? {}
        : {
            animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both`,
          },
    [motion]
  )
  const [localQuery, setLocalQuery] = React.useState(query)

  return (
    <div
      data-slot="mzizi-search-view"
      style={animStyle}
      data-portal="https://mzizi.dev/components/mzizi-search-view"
      className={cn("space-y-4", className)}
    >
      {/* Search input */}
      <div className="relative">
        <span className="absolute top-1/2 left-4 -translate-y-1/2 text-muted-foreground">
          <Search className="size-4" aria-hidden="true" />
        </span>
        <input
          type="text"
          value={localQuery}
          onChange={(e) => {
            setLocalQuery(e.target.value)
            onSearch?.(e.target.value)
          }}
          aria-label="Search the ecosystem"
          placeholder="Search everything…"
          className="h-12 w-full rounded-full border border-border bg-muted pr-4 pl-11 text-sm text-foreground transition-colors outline-none placeholder:text-muted-foreground focus:border-primary"
        />
      </div>

      {/* Category filters */}
      <div className="flex scrollbar-none gap-2 overflow-x-auto pb-1">
        {categories.map((cat) => (
          <button
            key={cat.key}
            onClick={() => onCategoryChange?.(cat.key)}
            className={cn(
              "shrink-0 rounded-full px-3.5 py-1.5 text-xs font-medium transition-colors",
              activeCategory === cat.key
                ? "text-primary-foreground"
                : "bg-secondary text-muted-foreground hover:text-foreground"
            )}
            style={
              activeCategory === cat.key
                ? { backgroundColor: categoryMinerals[cat.key] }
                : undefined
            }
          >
            {cat.label}
          </button>
        ))}
      </div>

      {/* Results or empty/recent */}
      {loading ? (
        <div className="space-y-2">
          {Array.from({ length: 5 }).map((_, i) => (
            <div key={i} className="h-16 animate-pulse rounded-[var(--radius-lg,14px)] bg-muted" />
          ))}
        </div>
      ) : state ? (
        // The box and the filters stay, so that a reader can look for something else.
        <SectionErrorBoundary section="Results" state={state} onRetry={onRetry} />
      ) : results.length > 0 ? (
        <div className="space-y-2">
          {results.map((r) => (
            <button
              key={r.id}
              onClick={() => onResultClick?.(r)}
              className="flex min-h-[56px] w-full items-center gap-3 rounded-[var(--radius-lg,14px)] p-3.5 text-left transition-colors hover:bg-foreground/6 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
            >
              <div className="flex size-10 shrink-0 items-center justify-center overflow-hidden rounded-[var(--radius-sm,7px)] bg-muted">
                {r.imageUrl ? (
                  <img src={r.imageUrl} alt="" className="size-full object-cover" />
                ) : (
                  <ImageIcon className="size-5 text-muted-foreground" aria-hidden="true" />
                )}
              </div>
              <div className="min-w-0 flex-1">
                <p className="flex items-center gap-2 text-sm font-medium text-foreground">
                  <span className="truncate">{r.title}</span>
                  {r.verified && (
                    <span className="shrink-0 text-status-warning-text">
                      <BadgeCheck className="size-4" aria-hidden="true" />
                      <span className="sr-only">Verified</span>
                    </span>
                  )}
                </p>
                {r.subtitle && (
                  <p className="truncate text-sm text-muted-foreground">{r.subtitle}</p>
                )}
              </div>
              <span
                className="shrink-0 rounded-full px-2 py-0.5 text-sm font-medium capitalize"
                style={{
                  backgroundColor: `color-mix(in srgb, ${categoryMinerals[r.type]} 15%, transparent)`,
                  color: categoryMinerals[r.type],
                }}
              >
                {r.type}
              </span>
            </button>
          ))}
        </div>
      ) : localQuery ? (
        <div className="py-12 text-center">
          <p className="text-sm text-muted-foreground">No results for &quot;{localQuery}&quot;</p>
        </div>
      ) : (
        <div className="space-y-4">
          {recentSearches.length > 0 && (
            <div>
              <p className="mb-2 text-sm font-semibold text-muted-foreground">Recent</p>
              <div className="space-y-2">
                {recentSearches.map((s) => (
                  <button
                    key={s}
                    onClick={() => {
                      setLocalQuery(s)
                      onSearch?.(s)
                    }}
                    className="flex w-full items-center gap-2 rounded-[var(--radius-sm,7px)] px-3 py-2 text-sm text-muted-foreground transition-colors hover:bg-foreground/6 hover:text-foreground"
                  >
                    <Clock className="size-4 shrink-0" aria-hidden="true" />
                    {s}
                  </button>
                ))}
              </div>
            </div>
          )}
          {trending.length > 0 && (
            <div>
              <p className="mb-2 text-sm font-semibold text-muted-foreground">Trending</p>
              <div className="flex flex-wrap gap-2">
                {trending.map((t) => (
                  <button
                    key={t}
                    onClick={() => {
                      setLocalQuery(t)
                      onSearch?.(t)
                    }}
                    className="rounded-full bg-secondary px-3 py-1.5 text-xs text-muted-foreground transition-colors hover:text-foreground"
                  >
                    {t}
                  </button>
                ))}
              </div>
            </div>
          )}
        </div>
      )}
    </div>
  )
}
