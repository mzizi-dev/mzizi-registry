"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { useMziziHarness } from "@/lib/harness"
import { Check } from "@/lib/icons"
import { PageErrorBoundary, SectionErrorBoundary } from "@/components/ui/section-error-boundary"

type VerificationStep =
  "phone" | "otp" | "id-upload" | "selfie" | "biometric" | "review" | "complete"
interface VerificationTier {
  key: string
  label: string
  color: string
  unlocks: string[]
  completed: boolean
}
interface VerificationPageProps {
  currentStep?: VerificationStep
  tiers?: VerificationTier[]
  currentTier?: string
  children?: React.ReactNode
  loading?: boolean
  /** Draws the failed or the not found version: how far the person has come isn't known, so no step is shown as done. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}

export function VerificationPage({
  currentStep,
  tiers,
  currentTier,
  children,
  loading = false,
  state,
  onRetry,
  className,
}: VerificationPageProps) {
  const { motion } = useMziziHarness("verification-page")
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
        data-slot="verification-page"
        data-portal="https://mzizi.dev/components/verification-page"
        data-loading
        role="main"
        className={cn("mx-auto max-w-md animate-pulse space-y-4 p-4", className)}
      >
        <div className="h-8 w-1/2 rounded bg-muted" />
        {[1, 2, 3].map((i) => (
          <div key={i} className="h-20 rounded-[var(--radius-lg,14px)] bg-muted" />
        ))}
      </main>
    )
  return (
    <main
      data-slot="verification-page"
      role="main"
      aria-label="Verification"
      style={animStyle}
      className={cn("mx-auto flex max-w-md flex-col gap-6 p-4", className)}
    >
      <div>
        <h1 className="text-xl font-bold">Verify Your Identity</h1>
        <p className="mt-1 text-sm text-muted-foreground">
          Unlock more features with higher verification
        </p>
      </div>
      {state ? (
        <SectionErrorBoundary section="Your verification" state={state} onRetry={onRetry} />
      ) : (
        <>
          {tiers && (
            <section aria-label="Verification tiers" className="flex flex-col gap-2">
              <SectionErrorBoundary section="The levels" onRetry={onRetry} resetKey={tiers}>
                {() =>
                  tiers.map((t) => (
                    <div
                      key={t.key}
                      className={cn(
                        "rounded-[var(--radius-lg,14px)] p-4 ring-1 transition-colors",
                        t.key === currentTier
                          ? "bg-card ring-2"
                          : t.completed
                            ? "bg-card/50 ring-border"
                            : "bg-muted/50 ring-border"
                      )}
                      style={t.key === currentTier ? { borderColor: t.color } : undefined}
                    >
                      <div className="flex items-center justify-between">
                        <div className="flex items-center gap-2">
                          <div
                            className="size-2 rounded-full"
                            style={{ backgroundColor: t.color }}
                          />
                          <span className="text-sm font-medium">{t.label}</span>
                        </div>
                        {t.completed && (
                          <Check
                            size={16}
                            color="var(--status-success)"
                            role="img"
                            aria-label="Completed"
                          />
                        )}
                      </div>
                      <div className="mt-1 flex flex-wrap gap-2">
                        {t.unlocks.map((u, i) => (
                          <span
                            key={i}
                            className="rounded-full bg-foreground/5 px-2 py-0.5 text-xs text-muted-foreground"
                          >
                            {u}
                          </span>
                        ))}
                      </div>
                    </div>
                  ))
                }
              </SectionErrorBoundary>
            </section>
          )}
          <section aria-label="Current step">
            <PageErrorBoundary section="This step" onRetry={onRetry} resetKey={currentStep}>
              {children}
            </PageErrorBoundary>
          </section>
        </>
      )}
    </main>
  )
}
export type { VerificationStep, VerificationTier, VerificationPageProps }
