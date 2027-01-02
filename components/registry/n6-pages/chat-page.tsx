"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { PageErrorBoundary, SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { ArrowLeft } from "@/lib/icons"

interface ChatPageProps {
  variant?: "list" | "conversation"
  title?: string
  subtitle?: string
  showBack?: boolean
  onBack?: () => void
  inputArea?: React.ReactNode
  children?: React.ReactNode
  loading?: boolean
  /** Draws the failed or the not found version: the messages didn't come. */
  state?: "failed" | "missing"
  /** Asks for the messages again. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}

export function ChatPage({
  variant = "list",
  title,
  subtitle,
  showBack,
  onBack,
  inputArea,
  children,
  loading = false,
  state,
  onRetry,
  className,
}: ChatPageProps) {
  const { motion } = useMziziHarness("chat-page")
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
        data-slot="chat-page"
        data-portal="https://mzizi.dev/components/chat-page"
        data-loading
        role="main"
        className={cn("flex h-full animate-pulse flex-col", className)}
      >
        <div className="h-14 bg-muted" />
        <div className="flex-1 space-y-3 p-4">
          {[1, 2, 3].map((i) => (
            <div key={i} className="h-16 rounded-[var(--radius-lg,14px)] bg-muted" />
          ))}
        </div>
      </main>
    )
  return (
    <main
      data-slot="chat-page"
      data-variant={variant}
      role="main"
      aria-label={title || "Messages"}
      style={animStyle}
      className={cn("flex h-full flex-col", className)}
    >
      {(title || showBack) && (
        <header className="flex items-center gap-3 border-b border-border px-4 py-3">
          {showBack && (
            <button
              onClick={onBack}
              aria-label="Back"
              className="flex min-h-[48px] min-w-[48px] items-center justify-center rounded-full transition-colors hover:bg-foreground/6 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
            >
              <ArrowLeft size={20} />
            </button>
          )}
          <div className="min-w-0 flex-1">
            <p className="truncate font-semibold">{title}</p>
            {subtitle && <p className="truncate text-xs text-muted-foreground">{subtitle}</p>}
          </div>
        </header>
      )}
      <div className="flex-1 overflow-y-auto p-4">
        <SectionErrorBoundary section={title ?? "Messages"} state={state} onRetry={onRetry}>
          <PageErrorBoundary section={title ?? "Messages"} onRetry={onRetry}>{children}</PageErrorBoundary>
        </SectionErrorBoundary>
      </div>
      {variant === "conversation" && inputArea && (
        <footer className="border-t border-border p-3">
          <SectionErrorBoundary section="The message box" size="inline">
            {inputArea}
          </SectionErrorBoundary>
        </footer>
      )}
    </main>
  )
}
export type { ChatPageProps }
