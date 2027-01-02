"use client"

import * as React from "react"
import { requireCurrency } from "@/lib/money"
import { cn } from "@/lib/utils"
import { BadgeCheck, MapPin } from "@/lib/icons"
import { useMziziHarness } from "@/lib/harness"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   NYUCHI JOB CARD — Brand Component (Pre-Wired)
   Mineral: Gold (employment, commerce, economics).
   Job listing with employer verification and skill matching.
   ✅ HARNESS  ✅ TOKENS  ✅ STRICT MINERAL RULES  ✅ TOUCH 45px+
   ═══════════════════════════════════════════════════════════════ */

interface MziziJobCardProps {
  /** Renders the skeleton branch this component already implements. */
  loading?: boolean
  /** Draws the failed or the not found version: the job didn't come, or is closed. */
  state?: "failed" | "missing"
  /** Asks for the job again. Without it the failed version has no button. */
  onRetry?: () => void
  title: string
  company: string
  companyLogo?: string
  companyVerified?: boolean
  location?: string
  remote?: boolean
  salary?: string
  /** The currency's code. With `salary`, pass this or `country`: there is no default. */
  currency?: string
  /** The country the amount is priced in, as two letters ("ZW"), where it has no currency of its own. Not the reader's. */
  country?: string
  type?: "full-time" | "part-time" | "contract" | "gig" | "internship"
  skills?: string[]
  postedAt?: string
  matchScore?: number
  onApply?: () => void
  onSave?: () => void
  onClick?: () => void
  className?: string
}

/** Drawn inside the boundary, so a job with something missing takes only the card's own room. */
function Job({
  title,
  company,
  companyLogo,
  companyVerified,
  location,
  remote,
  salary,
  currency,
  country,
  type,
  skills = [],
  postedAt,
  matchScore,
  onApply,
  onSave,
}: Omit<MziziJobCardProps, "loading" | "state" | "onRetry" | "onClick" | "className">) {
  return (
    <>
      <div className="flex items-start gap-3">
        <div className="flex size-10 shrink-0 items-center justify-center overflow-hidden rounded-[var(--radius-sm,7px)] bg-muted text-sm">
          {companyLogo ? (
            <img src={companyLogo} alt={company} className="size-full object-cover" />
          ) : (
            company.charAt(0)
          )}
        </div>
        <div className="min-w-0 flex-1">
          <h3
            className="text-sm font-semibold text-foreground"
          >
            {title}
          </h3>
          <div className="flex items-center gap-2 text-sm text-muted-foreground">
            <span>{company}</span>
            {companyVerified && (
              <span className="text-status-warning-text">
                <BadgeCheck className="size-4" aria-hidden="true" />
                <span className="sr-only">Verified</span>
              </span>
            )}
          </div>
        </div>
        {matchScore != null && (
          <div className="shrink-0 rounded-full bg-status-warning-container px-2 py-0.5 text-sm font-bold text-status-warning-on-container">
            {matchScore}% match
          </div>
        )}
      </div>
      <div className="flex flex-wrap items-center gap-2 text-sm text-muted-foreground">
        {location && (
          <span className="inline-flex items-center gap-2">
            <MapPin className="size-4 shrink-0" aria-hidden="true" />
            {location}
          </span>
        )}
        {remote && (
          <span className="rounded-full bg-status-info-container px-1.5 py-0.5 text-status-info-on-container">
            Remote
          </span>
        )}
        {type && <span className="capitalize">{type.replace("-", " ")}</span>}
        {salary && (
          <span className="font-medium text-foreground">
            {new Intl.NumberFormat(undefined, {
              style: "currency",
              currency: requireCurrency(currency, "mzizi-job-card", "currency", country),
            }).format(Number(salary) || 0)}
          </span>
        )}
      </div>
      {skills.length > 0 && (
        <div className="flex flex-wrap gap-2">
          {skills.slice(0, 4).map((s) => (
            <span
              key={s}
              className="rounded-full bg-muted px-2 py-0.5 text-sm text-muted-foreground"
            >
              {s}
            </span>
          ))}
        </div>
      )}
      <div className="flex items-center justify-between pt-1">
        {postedAt && <span className="text-sm text-muted-foreground">{postedAt}</span>}
        <div className="ml-auto flex gap-2">
          {onSave && (
            <button
              onClick={(e) => {
                e.stopPropagation()
                onSave()
              }}
              className="h-control-lg pointer-coarse:h-touch-min rounded-full border border-border bg-secondary px-4 text-sm font-medium text-foreground hover:opacity-80"
            >
              Save
            </button>
          )}
          {onApply && (
            <button
              onClick={(e) => {
                e.stopPropagation()
                onApply()
              }}
              className="h-control-lg pointer-coarse:h-touch-min rounded-full bg-primary px-4 text-sm font-medium text-primary-foreground hover:opacity-80"
            >
              Apply
            </button>
          )}
        </div>
      </div>
    </>
  )
}

export function MziziJobCard({
  loading = false,
  state,
  onRetry,
  title,
  company,
  companyLogo,
  companyVerified,
  location,
  remote,
  salary,
  currency,
  country,
  type,
  skills,
  postedAt,
  matchScore,
  onApply,
  onSave,
  onClick,
  className,
}: MziziJobCardProps) {
  const { motion } = useMziziHarness("job-card")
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
        data-slot="mzizi-job-card"
        data-portal="https://mzizi.dev/components/mzizi-job-card"
        data-loading
        role="article"
        className={cn("animate-pulse space-y-3 rounded-[var(--radius-lg,14px)] bg-card p-4 shadow-soft", className)}
      >
        <div className="flex gap-3">
          <div className="size-10 shrink-0 rounded-[var(--radius-sm,7px)] bg-muted" />
          <div className="flex-1 space-y-2">
            <div className="h-3.5 w-2/3 rounded bg-muted" />
            <div className="h-2.5 w-1/3 rounded bg-muted" />
          </div>
        </div>
        <div className="flex gap-2">
          <div className="h-2.5 w-16 rounded bg-muted" />
          <div className="h-2.5 w-12 rounded bg-muted" />
        </div>
      </div>
    )
  return (
    <div
      data-slot="mzizi-job-card"
      style={animStyle}
      role="article"
      onClick={onClick}
      className={cn(
        "min-h-[48px] space-y-3 rounded-[var(--radius-lg,14px)] shadow-soft bg-card p-4 transition-colors hover:ring-1 hover:ring-border focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
        onClick && "cursor-pointer",
        className
      )}
    >
      <SectionErrorBoundary
        section={title || "This job"}
        look="plain"
        level={3}
        state={state}
        onRetry={onRetry}
      >
        <Job
          title={title}
          company={company}
          companyLogo={companyLogo}
          companyVerified={companyVerified}
          location={location}
          remote={remote}
          salary={salary}
          currency={currency}
          country={country}
          type={type}
          skills={skills}
          postedAt={postedAt}
          matchScore={matchScore}
          onApply={onApply}
          onSave={onSave}
        />
      </SectionErrorBoundary>
    </div>
  )
}
