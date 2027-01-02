"use client"

import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { EmptyState } from "@/components/ui/app-empty-state"

/* ═══════════════════════════════════════════════════════════════
   NYUCHI ACTION SHEET — Universal Brand Component (Pre-Wired)
   
   Contextual action sheet for any content in the ecosystem.
   Renders as a bottom sheet on mobile, dropdown on desktop.
   Dynamic mineral accent via --brand-accent.
   
   ✅ HARNESS  ✅ TOKENS  ✅ STRICT MINERAL RULES  ✅ TOUCH 45px+
   ═══════════════════════════════════════════════════════════════ */

interface ActionItem {
  /** Action identifier */
  id: string
  /** Display label */
  label: string
  /** Icon (emoji or component) */
  icon?: React.ReactNode
  /** Destructive actions show in red */
  destructive?: boolean
  /** Handler */
  onSelect: () => void
}

interface MziziActionSheetProps {
  /** Whether the sheet is open */
  open: boolean
  /** Close handler */
  onClose: () => void
  /** Title shown at the top */
  title?: string
  /** Action items */
  actions: ActionItem[]
  /** What it says where there is nothing to do. */
  emptyTitle?: string
  emptyMessage?: string
  className?: string
}

export function MziziActionSheet({
  open,
  onClose,
  title,
  actions,
  emptyTitle = "Nothing to do here",
  emptyMessage,
  className,
}: MziziActionSheetProps) {
  const { motion } = useMziziHarness("action-sheet")
  const animStyle = React.useMemo(
    () =>
      motion.prefersReduced
        ? {}
        : {
            animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both`,
          },
    [motion]
  )

  if (!open) return null

  return (
    <>
      {/* Scrim */}
      <div className="fixed inset-0 z-50 bg-scrim" onClick={onClose} />

      {/* Sheet */}
      <div
        data-slot="mzizi-action-sheet"
        style={animStyle}
        data-portal="https://mzizi.dev/components/mzizi-action-sheet"
        role="dialog"
        aria-label="Actions"
        aria-modal="true"
        className={cn(
          "fixed inset-x-0 bottom-0 z-50 rounded-t-[var(--radius-xl,17px)] border-t border-border bg-background dark:bg-overlay",
          "animate-in pb-[env(safe-area-inset-bottom)] slide-in-from-bottom",
          className
        )}
      >
        {/* Handle bar */}
        <div className="flex justify-center py-3">
          <div className="h-1 w-10 rounded-full bg-muted-foreground/20" />
        </div>

        {title && (
          <p className="px-5 pb-2 text-xs font-semibold tracking-wider text-muted-foreground uppercase">
            {title}
          </p>
        )}

        <div className="px-2 pb-2">
          {actions.length === 0 && (
            <EmptyState look="plain" title={emptyTitle} message={emptyMessage} />
          )}
          {actions.map((action) => (
            <button
              key={action.id}
              onClick={() => {
                action.onSelect()
                onClose()
              }}
              className={cn(
                "flex w-full items-center gap-3 rounded-[var(--radius-md,12px)] px-4 py-3.5 text-sm font-medium transition-colors",
                "min-h-[48px] hover:bg-foreground/6",
                action.destructive ? "text-destructive-text" : "text-foreground"
              )}
            >
              {action.icon && <span className="text-base">{action.icon}</span>}
              {action.label}
            </button>
          ))}
        </div>

        {/* Cancel button — always present */}
        <div className="px-2 pb-3">
          <button
            onClick={onClose}
            className="flex h-12 w-full items-center justify-center rounded-[var(--radius-md,12px)] bg-secondary text-sm font-medium text-foreground transition-colors hover:bg-secondary/80 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
          >
            Cancel
          </button>
        </div>
      </div>
    </>
  )
}
