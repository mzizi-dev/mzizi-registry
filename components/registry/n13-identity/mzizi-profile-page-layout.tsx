"use client"

import * as React from "react"
import {
  MziziProfileTabs,
  type ProfileOpenSection,
  type ProfileTab,
} from "@/components/ui/mzizi-profile-tabs"
import { MziziVerifiedBadge } from "@/components/ui/mzizi-verified-badge"
import { PageErrorBoundary, SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { ArrowLeft } from "@/lib/icons"
import { cn } from "@/lib/utils"

/* ═══════════════════════════════════════════════════════════════
   MZIZI PROFILE PAGE LAYOUT: the page around a profile.

   Two uses:

   - A person's own Profile and Settings. Pass `card` (`mzizi-profile-card`):
     the card, the tab bar and the tab's sections, for both pages. It sits
     inside `mzizi-dashboard-layout`, which draws the header, the sidebar and
     the floating bar.
   - Somebody else's page, a business or a group: cover, picture, numbers and
     buttons, on a page of its own.
   ═══════════════════════════════════════════════════════════════ */

interface ProfileStat {
  label: string
  value: string | number
}

interface TabsProps {
  tabs: ProfileTab[]
  /** The tab shown. Keep it in the address, so that Back works. */
  activeTab?: string
  onTabChange?: (id: string) => void
  /** The tab bar's name, for screen readers. */
  tabsLabel?: string
  /** The section a row opened, in place of the tab's page. */
  section?: ProfileOpenSection
  /** Set the tab's sections in two columns on a wide screen. */
  columns?: boolean
  /** Tab content */
  children: React.ReactNode
  className?: string
}

interface OwnProfileProps extends TabsProps {
  /** The top card of a person's own page: `mzizi-profile-card`. */
  card: Exclude<React.ReactNode, undefined>
}

interface PublicProfileProps extends TabsProps {
  card?: undefined
  coverUrl?: string
  avatarUrl?: string
  name: string
  subtitle?: string
  verified?: boolean
  verificationTier?: 0 | 1 | 2 | 3 | 4
  stats?: ProfileStat[]
  /** Primary action (Follow, Edit, Contact) */
  primaryAction?: { label: string; onClick: () => void }
  /** Secondary action (Message, Share) */
  secondaryAction?: { label: string; onClick: () => void }
  /** Back navigation */
  onBack?: () => void
}

export type MziziProfilePageLayoutProps = OwnProfileProps | PublicProfileProps

const TIERS = ["unverified", "community", "otp", "government", "licensed"] as const

export function MziziProfilePageLayout(props: MziziProfilePageLayoutProps) {
  // Without `activeTab` the page keeps the tab itself, as it always has.
  const [own, setOwn] = React.useState<string>()
  const tabs = {
    tabs: props.tabs,
    activeTab: props.activeTab ?? own ?? props.tabs[0]?.id ?? "",
    onTabChange: (id: string) => {
      setOwn(id)
      props.onTabChange?.(id)
    },
    label: props.tabsLabel,
    section: props.section,
    columns: props.columns,
  }
  // A tab can change without the address: what failed in the last one is not this one's.
  const page = (
    <PageErrorBoundary resetKey={`${tabs.activeTab}/${props.section?.id ?? ""}`}>
      {props.children}
    </PageErrorBoundary>
  )
  if (props.card !== undefined)
    return (
      <div
        data-slot="mzizi-profile-page-layout"
        data-portal="https://mzizi.dev/components/mzizi-profile-page-layout"
        className={cn(
          "mx-auto flex w-full max-w-5xl min-w-0 flex-col gap-2 text-foreground",
          props.className
        )}
      >
        <SectionErrorBoundary section="Profile">{props.card}</SectionErrorBoundary>
        <MziziProfileTabs {...tabs}>{page}</MziziProfileTabs>
      </div>
    )
  return (
    <PublicProfile {...props} tabBar={tabs}>
      {page}
    </PublicProfile>
  )
}

function PublicProfile({
  coverUrl,
  avatarUrl,
  name,
  subtitle,
  verified,
  verificationTier = 0,
  stats,
  primaryAction,
  secondaryAction,
  onBack,
  tabBar,
  children,
  className,
}: PublicProfileProps & {
  tabBar: Omit<React.ComponentProps<typeof MziziProfileTabs>, "children">
}) {
  return (
    <div
      data-slot="mzizi-profile-page-layout"
      data-portal="https://mzizi.dev/components/mzizi-profile-page-layout"
      className={cn("min-h-screen bg-background", className)}
    >
      {/* Cover */}
      <div
        className="relative h-40 bg-gradient-to-br from-[var(--brand-accent,var(--status-success,var(--color-malachite,#64FFDA)))]/20 to-muted sm:h-52"
        style={
          coverUrl
            ? {
                backgroundImage: `url(${coverUrl})`,
                backgroundSize: "cover",
                backgroundPosition: "center",
              }
            : undefined
        }
      >
        {onBack && (
          <button
            type="button"
            onClick={onBack}
            className="absolute top-3.5 left-3.5 flex size-[45px] items-center justify-center rounded-full bg-background/80 text-foreground backdrop-blur-sm"
            aria-label="Go back"
          >
            <ArrowLeft aria-hidden="true" className="size-[21px]" />
          </button>
        )}
      </div>

      {/* Avatar + name block — overlapping cover */}
      <div className="relative -mt-12 px-4 sm:px-6">
        <div className="mx-auto max-w-2xl">
          <div className="flex items-end gap-4">
            <div className="flex size-20 shrink-0 items-center justify-center overflow-hidden rounded-full border-4 border-background bg-muted text-2xl font-bold text-muted-foreground sm:size-24">
              {avatarUrl ? (
                <img src={avatarUrl} alt={name} className="size-full object-cover" />
              ) : (
                name.charAt(0).toUpperCase()
              )}
            </div>
            <div className="min-w-0 flex-1 pb-1">
              <div className="flex items-center gap-2">
                <h1 className="truncate text-lg font-bold text-foreground">{name}</h1>
                {verified && verificationTier > 0 && (
                  <MziziVerifiedBadge tier={TIERS[verificationTier]} />
                )}
              </div>
              {subtitle && <p className="truncate text-sm text-muted-foreground">{subtitle}</p>}
            </div>
          </div>

          {/* Stats */}
          {stats && stats.length > 0 && (
            <div className="mt-4 flex gap-6">
              {stats.map((s) => (
                <div key={s.label} className="text-center">
                  <p className="text-base font-bold text-foreground">
                    {typeof s.value === "number" ? s.value.toLocaleString() : s.value}
                  </p>
                  <p className="text-sm text-muted-foreground">{s.label}</p>
                </div>
              ))}
            </div>
          )}

          {/* Action buttons */}
          {(primaryAction || secondaryAction) && (
            <div className="mt-4 flex gap-2">
              {primaryAction && (
                <button
                  type="button"
                  onClick={primaryAction.onClick}
                  className="h-12 flex-1 rounded-full bg-[var(--brand-accent,var(--status-success,var(--color-malachite,#64FFDA)))] text-sm font-medium text-[var(--brand-accent-foreground,#0A0A0A)] transition-opacity hover:opacity-80"
                >
                  {primaryAction.label}
                </button>
              )}
              {secondaryAction && (
                <button
                  type="button"
                  onClick={secondaryAction.onClick}
                  className="h-12 flex-1 rounded-full border border-border bg-secondary text-sm font-medium text-foreground transition-opacity hover:opacity-80"
                >
                  {secondaryAction.label}
                </button>
              )}
            </div>
          )}

          <MziziProfileTabs {...tabBar} className="mt-6 pb-6">
            {children}
          </MziziProfileTabs>
        </div>
      </div>
    </div>
  )
}
