"use client"

import * as React from "react"
import { cn } from "@/lib/utils"
import { PageErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   NYUCHI SETTINGS PAGE — Layer 6 Page Orchestrator
   
   Standard settings layout. The sections are a list beside the
   content from the md breakpoint, and one row that scrolls sideways
   above it on a phone.

   Inside a shell that draws the page's <main>, such as
   `mzizi-dashboard-layout`, pass `landmark={false}`: a page has one.
   ✅ HARNESS  ✅ TOKENS  ✅ RESPONSIVE  ✅ TOUCH 45px+
   ═══════════════════════════════════════════════════════════════ */

interface SettingSection {
  id: string
  label: string
  icon?: React.ReactNode
}
interface MziziSettingsPageProps {
  title?: string
  sections: SettingSection[]
  /** The section shown. The page follows it when it changes, and moves by itself on a press. */
  activeSection?: string
  onSectionChange?: (id: string) => void
  children: React.ReactNode
  /** The page's main landmark. Turn it off inside a shell that draws its own: a page has one. */
  landmark?: boolean
  className?: string
}

export function MziziSettingsPage({
  title = "Settings",
  sections,
  activeSection,
  onSectionChange,
  children,
  landmark = true,
  className,
}: MziziSettingsPageProps) {
  const [active, setActive] = React.useState(activeSection || sections[0]?.id)
  // The address or the app moved to another section: show that one.
  const [given, setGiven] = React.useState(activeSection)
  if (activeSection !== given) {
    setGiven(activeSection)
    if (activeSection) setActive(activeSection)
  }

  return (
    <div
      data-slot="mzizi-settings-page"
      data-portal="https://mzizi.dev/components/mzizi-settings-page"
      role={landmark ? "main" : undefined}
      aria-label={landmark ? title : undefined}
      className={cn("min-h-screen bg-background", className)}
    >
      <div className="mx-auto max-w-4xl px-4 py-6 sm:px-6">
        <h1 className="mb-6 text-xl font-bold text-foreground">{title}</h1>
        <div className="flex flex-col gap-6 md:flex-row">
          {/* Sidebar nav (desktop) / horizontal scroll (mobile) */}
          {sections.length > 0 && (
            <nav className="shrink-0 md:w-48">
              <div className="flex scrollbar-none gap-2 overflow-x-auto md:flex-col md:overflow-visible">
                {sections.map((s) => (
                  <button
                    key={s.id}
                    onClick={() => {
                      setActive(s.id)
                      onSectionChange?.(s.id)
                    }}
                    className={cn(
                      "flex min-h-touch-min shrink-0 items-center gap-2 rounded-[var(--radius-md,12px)] px-3 py-2.5 text-sm font-medium transition-colors",
                      active === s.id
                        ? "bg-secondary text-foreground"
                        : "text-muted-foreground hover:bg-foreground/6 hover:text-foreground"
                    )}
                  >
                    {s.icon && <span className="text-base">{s.icon}</span>}
                    {s.label}
                  </button>
                ))}
              </div>
            </nav>
          )}
          {/* Content */}
          <div className="min-w-0 flex-1">
            <PageErrorBoundary resetKey={active}>{children}</PageErrorBoundary>
          </div>
        </div>
      </div>
    </div>
  )
}
