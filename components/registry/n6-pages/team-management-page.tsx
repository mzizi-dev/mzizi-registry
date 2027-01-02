"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { EmptyState } from "@/components/ui/app-empty-state"
import { PageErrorBoundary, SectionErrorBoundary } from "@/components/ui/section-error-boundary"
interface TeamMember {
  name: string
  email: string
  role: string
  avatar?: string
  status?: "active" | "invited" | "suspended"
}
interface TeamManagementPageProps {
  teamName?: string
  members?: TeamMember[]
  /** What it says when there is nothing in it. */
  emptyTitle?: string
  emptyMessage?: string
  inviteAction?: () => void
  tabs?: { key: string; label: string }[]
  activeTab?: string
  onTabChange?: (key: string) => void
  children?: React.ReactNode
  loading?: boolean
  /** Draws the failed or the not found version: the request for the members went wrong. */
  state?: "failed" | "missing"
  /** Asks for the members again. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}
export function TeamManagementPage({
  teamName,
  members,
  emptyTitle = "No members yet",
  emptyMessage,
  inviteAction,
  tabs,
  activeTab,
  onTabChange,
  children,
  loading = false,
  state,
  onRetry,
  className,
}: TeamManagementPageProps) {
  const { motion } = useMziziHarness("team-management-page")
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
      <main
        data-slot="team-management-page"
        data-portal="https://mzizi.dev/components/team-management-page"
        data-loading
        role="main"
        className={cn("animate-pulse space-y-4 p-6", className)}
      >
        <div className="h-8 w-1/3 rounded bg-muted" />
        {[1, 2, 3].map((i) => (
          <div key={i} className="h-16 rounded-[var(--radius-lg,14px)] bg-muted" />
        ))}
      </main>
    )
  return (
    <main
      data-slot="team-management-page"
      role="main"
      aria-label={teamName ? `${teamName} Team` : "Team"}
      style={animStyle}
      className={cn("flex flex-col gap-6 p-6", className)}
    >
      <header className="flex items-center justify-between">
        <div>
          <h1 className="text-xl font-bold">{teamName || "Team"}</h1>
          {members && !state && (
            <p className="text-sm text-muted-foreground">
              {members.length} member{members.length !== 1 ? "s" : ""}
            </p>
          )}
        </div>
        {inviteAction && (
          <button
            onClick={inviteAction}
            className="min-h-[48px] rounded-full bg-primary px-4 text-sm font-medium text-primary-foreground transition-colors hover:opacity-90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
          >
            Invite Member
          </button>
        )}
      </header>
      {tabs && (
        <nav aria-label="Team sections" className="flex border-b border-border">
          {tabs.map((t) => (
            <button
              key={t.key}
              onClick={() => onTabChange?.(t.key)}
              className={cn(
                "min-h-[48px] border-b-2 px-4 text-sm font-medium transition-colors",
                activeTab === t.key
                  ? "border-primary text-foreground"
                  : "border-transparent text-muted-foreground hover:text-foreground"
              )}
            >
              {t.label}
            </button>
          ))}
        </nav>
      )}
      {(state || members) && (
        <section
          aria-label="Members"
          className="divide-y divide-border rounded-[var(--radius-lg,14px)] shadow-soft bg-card"
        >
          <SectionErrorBoundary section="The members" state={state} onRetry={onRetry}>
            {() =>
              members?.length === 0 ? (
                <EmptyState look="plain" title={emptyTitle} message={emptyMessage} />
              ) : (
                members?.map((m, i) => (
                  <div key={i} className="flex items-center justify-between px-4 py-3">
                    <div className="flex items-center gap-3">
                      <div className="size-9 overflow-hidden rounded-full bg-muted">
                        {m.avatar && <img src={m.avatar} alt="" className="size-full object-cover" />}
                      </div>
                      <div>
                        <p className="text-sm font-medium">{m.name}</p>
                        <p className="text-xs text-muted-foreground">{m.email}</p>
                      </div>
                    </div>
                    <div className="flex items-center gap-2">
                      <span className="rounded-full bg-muted px-2 py-0.5 text-xs">{m.role}</span>
                      {m.status === "invited" && (
                        <span
                          className="text-xs"
                          style={{ color: "var(--status-warning)" }}
                        >
                          Pending
                        </span>
                      )}
                    </div>
                  </div>
                ))
              )
            }
          </SectionErrorBoundary>
        </section>
      )}
      <PageErrorBoundary section="This part" onRetry={onRetry} resetKey={activeTab}>
        {children}
      </PageErrorBoundary>
    </main>
  )
}
export type { TeamMember, TeamManagementPageProps }
