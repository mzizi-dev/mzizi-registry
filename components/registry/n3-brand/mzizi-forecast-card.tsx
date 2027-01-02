"use client"

import * as React from "react"
import { cn } from "@/lib/utils"
import { CloudDrizzle, MapPin, Sun, Waves, Wheat } from "@/lib/icons"
import { useMziziHarness } from "@/lib/harness"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   NYUCHI FORECAST CARD — Brand Component (Pre-Wired)
   Mineral: Cobalt (environment, information).
   Weather forecast with farming advisory for African contexts.
   ✅ HARNESS  ✅ TOKENS  ✅ STRICT MINERAL RULES  ✅ TOUCH 45px+
   ═══════════════════════════════════════════════════════════════ */

interface DayForecast {
  day: string
  high: number
  low: number
  icon: string
  condition: string
}
interface MziziForecastCardProps {
  /** Renders the skeleton branch this component already implements. */
  loading?: boolean
  /** Draws the failed or the not found version: the request for the weather went wrong. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  location: string
  temperature: number
  unit?: "C" | "F"
  condition: string
  icon?: string
  humidity?: number
  windSpeed?: string
  feelsLike?: number
  forecast?: DayForecast[]
  farmingAdvice?: string
  lastUpdated?: string
  onClick?: () => void
  className?: string
}

export function MziziForecastCard({ state: asked, onRetry, ...card }: MziziForecastCardProps) {
  // While it is asked for again it is loading, whatever the last answer was.
  const state = card.loading ? undefined : asked
  const held = (
    <SectionErrorBoundary
      section={card.location ? `The weather in ${card.location}` : "The weather"}
      level={3}
      state={state}
      onRetry={onRetry}
      resetKey={card.forecast}
    >
      <Forecast {...card} />
    </SectionErrorBoundary>
  )
  // The app's own class places it in its list, so the failed version keeps it.
  return state ? (
    <div data-slot="mzizi-forecast-card" role="article" className={card.className}>
      {held}
    </div>
  ) : (
    held
  )
}

/** Drawn inside the boundary. */
function Forecast({
  loading = false,
  location,
  temperature,
  unit = "C",
  condition,
  icon,
  humidity,
  windSpeed,
  feelsLike,
  forecast = [],
  farmingAdvice,
  lastUpdated,
  onClick,
  className,
}: Omit<MziziForecastCardProps, "state" | "onRetry">) {
  const { motion } = useMziziHarness("forecast-card")
  const animStyle = React.useMemo(
    () =>
      motion.prefersReduced
        ? {}
        : {
            animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both`,
          },
    [motion]
  )
  if (loading)
    return (
      <div
        data-slot="mzizi-forecast-card"
        data-portal="https://mzizi.dev/components/mzizi-forecast-card"
        data-loading
        role="article"
        className="animate-pulse overflow-hidden rounded-[var(--radius-lg,14px)] bg-card shadow-soft"
      >
        <div className="space-y-3 p-4">
          <div className="flex justify-between">
            <div className="space-y-2">
              <div className="h-2.5 w-20 rounded bg-muted" />
              <div className="h-8 w-16 rounded bg-muted" />
            </div>
            <div className="size-10 rounded bg-muted" />
          </div>
        </div>
        <div className="flex justify-between border-t border-border px-2 py-3">
          {Array.from({ length: 5 }).map((_, i) => (
            <div key={i} className="flex flex-1 flex-col items-center gap-2">
              <div className="h-2 w-6 rounded bg-muted" />
              <div className="size-6 rounded bg-muted" />
              <div className="h-2 w-4 rounded bg-muted" />
            </div>
          ))}
        </div>
      </div>
    )
  return (
    <div
      data-slot="mzizi-forecast-card"
      style={animStyle}
      role="article"
      tabIndex={0}
      onClick={onClick}
      className={cn(
        "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
        "overflow-hidden rounded-[var(--radius-lg,14px)] shadow-soft bg-card",
        onClick && "cursor-pointer",
        className
      )}
    >
      <div className="space-y-2 bg-gradient-to-br from-status-info/10 to-transparent p-4">
        <div className="flex items-start justify-between">
          <div>
            <p className="flex items-center gap-2 text-sm text-muted-foreground">
              <MapPin className="size-4 shrink-0" aria-hidden="true" />
              {location}
            </p>
            <p className="mt-1 text-4xl font-bold text-foreground">
              {temperature}°{unit}
            </p>
            {feelsLike != null && (
              <p className="text-sm text-muted-foreground">
                Feels like {feelsLike}°{unit}
              </p>
            )}
          </div>
          <div className="text-right">
            <span className="flex justify-end text-3xl">
              {icon || <Sun className="size-8" aria-hidden="true" />}
            </span>
            <p className="mt-1 text-xs text-foreground">{condition}</p>
          </div>
        </div>
        <div className="flex items-center gap-3 text-sm text-muted-foreground">
          {humidity != null && (
            <span className="inline-flex items-center gap-2">
              <CloudDrizzle className="size-4" aria-hidden="true" />
              <span className="sr-only">Humidity</span>
              {humidity}%
            </span>
          )}
          {windSpeed && (
            <span className="inline-flex items-center gap-2">
              <Waves className="size-4" aria-hidden="true" />
              <span className="sr-only">Wind</span>
              {windSpeed}
            </span>
          )}
        </div>
      </div>
      {forecast.length > 0 && (
        <div className="flex justify-between border-t border-border px-2 py-3">
          {forecast.slice(0, 5).map((d, i) => (
            <div key={i} className="flex-1 space-y-2 text-center">
              <p className="text-sm text-muted-foreground">{d.day}</p>
              <p className="text-sm">{d.icon}</p>
              <p className="text-sm font-medium text-foreground">{d.high}°</p>
              <p className="text-sm text-muted-foreground">{d.low}°</p>
            </div>
          ))}
        </div>
      )}
      {farmingAdvice && (
        <div className="border-t border-border px-4 py-3">
          <p className="mb-1 flex items-center gap-2 text-sm font-semibold text-status-success-text">
            <Wheat className="size-4" aria-hidden="true" />
            Farming Advisory
          </p>
          <p className="text-xs leading-relaxed text-muted-foreground">{farmingAdvice}</p>
        </div>
      )}
      {lastUpdated && (
        <div className="px-4 pb-3">
          <p className="text-sm text-muted-foreground/60">Updated {lastUpdated}</p>
        </div>
      )}
    </div>
  )
}
