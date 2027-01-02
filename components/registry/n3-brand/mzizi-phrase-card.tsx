"use client"

import * as React from "react"
import { cn } from "@/lib/utils"
import { Check, Volume2 } from "@/lib/icons"
import { useMziziHarness } from "@/lib/harness"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   NYUCHI PHRASE CARD — Brand Component (Pre-Wired)
   Mineral: Cobalt (education, language).
   Word/phrase flashcard with pronunciation and usage examples.
   "Never treat African languages as an afterthought" — Covenant 6
   ✅ HARNESS  ✅ TOKENS  ✅ STRICT MINERAL RULES  ✅ TOUCH 45px+
   ═══════════════════════════════════════════════════════════════ */

interface MziziPhraseCardProps {
  /** Renders the skeleton branch this component already implements. */
  loading?: boolean
  /** Draws the failed or the not found version: the phrase didn't come, or isn't there. */
  state?: "failed" | "missing"
  /** Asks for the phrase again. Without it the failed version has no button. */
  onRetry?: () => void
  phrase: string
  translation: string
  language: string
  targetLanguage?: string
  pronunciation?: string
  example?: string
  exampleTranslation?: string
  category?: string
  mastered?: boolean
  onPlayAudio?: () => void
  onPractice?: () => void
  onClick?: () => void
  className?: string
}

/** Drawn inside the boundary, so a phrase with something missing takes only the card's own room. */
function Phrase({
  phrase,
  translation,
  language,
  targetLanguage,
  pronunciation,
  example,
  exampleTranslation,
  category,
  mastered,
  onPlayAudio,
  onPractice,
}: Omit<MziziPhraseCardProps, "loading" | "state" | "onRetry" | "onClick" | "className">) {
  return (
    <>
      <div className="space-y-3 p-4">
        <div className="flex items-start justify-between gap-2">
          <div className="space-y-2">
            <p
              className="text-lg font-bold text-foreground"
              style={{ fontFamily: "var(--font-serif)" }}
            >
              {phrase}
            </p>
            {pronunciation && (
              <p className="text-xs text-primary italic">/{pronunciation}/</p>
            )}
          </div>
          {onPlayAudio && (
            <button
              onClick={(e) => {
                e.stopPropagation()
                onPlayAudio()
              }}
              className="flex size-10 shrink-0 items-center justify-center rounded-full bg-primary/10 text-primary transition-colors hover:bg-primary/20"
              aria-label="Play audio"
            >
              <Volume2 className="size-5" aria-hidden="true" />
            </button>
          )}
        </div>
        <p className="text-sm text-muted-foreground">{translation}</p>
        {example && (
          <div className="space-y-2 rounded-[var(--radius-sm,7px)] bg-muted p-3">
            <p className="text-xs text-foreground italic">&quot;{example}&quot;</p>
            {exampleTranslation && (
              <p className="text-sm text-muted-foreground">&quot;{exampleTranslation}&quot;</p>
            )}
          </div>
        )}
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2 text-sm text-muted-foreground">
            {category && (
              <span className="rounded-full bg-primary/10 px-1.5 py-0.5 text-foreground">
                {category}
              </span>
            )}
            <span>
              {language}
              {targetLanguage ? ` → ${targetLanguage}` : ""}
            </span>
            {mastered && (
              <span className="inline-flex items-center gap-2 text-status-success-text">
                <Check className="size-4" aria-hidden="true" />
                Mastered
              </span>
            )}
          </div>
          {onPractice && (
            <button
              onClick={(e) => {
                e.stopPropagation()
                onPractice()
              }}
              className="h-control-lg pointer-coarse:h-touch-min rounded-full bg-primary px-4 text-sm font-medium text-primary-foreground hover:opacity-80"
            >
              Practice
            </button>
          )}
        </div>
      </div>
    </>
  )
}

export function MziziPhraseCard({
  loading = false,
  state,
  onRetry,
  phrase,
  translation,
  language,
  targetLanguage,
  pronunciation,
  example,
  exampleTranslation,
  category,
  mastered,
  onPlayAudio,
  onPractice,
  onClick,
  className,
}: MziziPhraseCardProps) {
  const { motion } = useMziziHarness("phrase-card")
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
        data-slot="mzizi-phrase-card"
        data-portal="https://mzizi.dev/components/mzizi-phrase-card"
        data-loading
        role="article"
        className={cn("animate-pulse space-y-3 rounded-[var(--radius-lg,14px)] bg-card p-4 shadow-soft", className)}
      >
        <div className="h-5 w-1/2 rounded bg-muted" />
        <div className="h-3 w-2/3 rounded bg-muted" />
        <div className="space-y-2 rounded-[var(--radius-sm,7px)] bg-muted p-3">
          <div className="h-2.5 w-full rounded bg-foreground/5" />
          <div className="h-2.5 w-1/2 rounded bg-foreground/5" />
        </div>
      </div>
    )
  return (
    <div
      data-slot="mzizi-phrase-card"
      style={animStyle}
      role="article"
      onClick={onClick}
      className={cn(
        "min-h-[48px] overflow-hidden rounded-[var(--radius-lg,14px)] shadow-soft bg-card transition-colors hover:ring-1 hover:ring-border focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
        onClick && "cursor-pointer",
        className
      )}
    >
      <SectionErrorBoundary
        section={phrase || "This phrase"}
        look="plain"
        level={3}
        state={state}
        onRetry={onRetry}
      >
        <Phrase
          phrase={phrase}
          translation={translation}
          language={language}
          targetLanguage={targetLanguage}
          pronunciation={pronunciation}
          example={example}
          exampleTranslation={exampleTranslation}
          category={category}
          mastered={mastered}
          onPlayAudio={onPlayAudio}
          onPractice={onPractice}
        />
      </SectionErrorBoundary>
    </div>
  )
}
