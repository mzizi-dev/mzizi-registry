"use client"

import * as React from "react"
import { ThumbsUp, ThumbsDown } from "@/lib/icons"

import { cn } from "@/lib/utils"

type FeedbackValue = "positive" | "negative" | null

function AiFeedback({
  className,
  value,
  onFeedback,
  showTextInput = false,
  onTextFeedback,
  ...props
}: React.ComponentProps<"div"> & {
  value?: FeedbackValue
  onFeedback?: (value: FeedbackValue) => void
  showTextInput?: boolean
  onTextFeedback?: (text: string) => void
}) {
  const [text, setText] = React.useState("")

  const handleFeedback = (type: "positive" | "negative") => {
    onFeedback?.(value === type ? null : type)
  }

  return (
    <div
      data-slot="ai-feedback"
      data-portal="https://mzizi.dev/components/ai-feedback"
      className={cn("flex flex-col gap-2", className)}
      {...props}
    >
      <div className="flex items-center gap-2">
        <button
          onClick={() => handleFeedback("positive")}
          aria-label="Helpful"
          aria-pressed={value === "positive"}
          className={cn(
            "inline-flex size-8 items-center justify-center rounded-[var(--radius-lg,14px)] transition-colors",
            value === "positive"
              ? "bg-status-success/15 text-status-success-text"
              : "text-muted-foreground hover:bg-foreground/6 hover:text-foreground"
          )}
        >
          <ThumbsUp className="size-4" />
        </button>
        <button
          onClick={() => handleFeedback("negative")}
          aria-label="Not helpful"
          aria-pressed={value === "negative"}
          className={cn(
            "inline-flex size-8 items-center justify-center rounded-[var(--radius-lg,14px)] transition-colors",
            value === "negative"
              ? "bg-destructive-container text-destructive-text"
              : "text-muted-foreground hover:bg-foreground/6 hover:text-foreground"
          )}
        >
          <ThumbsDown className="size-4" />
        </button>
      </div>
      {showTextInput && value && (
        <div className="flex gap-2">
          <textarea
            data-slot="ai-feedback-text"
            value={text}
            onChange={(e) => setText(e.target.value)}
            placeholder="Tell us more..."
            className="min-h-16 w-full resize-none rounded-[var(--radius-xl,17px)] border border-border-control bg-input/30 px-3 py-2 text-sm outline-none placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50"
          />
          <button
            onClick={() => {
              onTextFeedback?.(text)
              setText("")
            }}
            className="self-end rounded-[var(--radius-lg,14px)] bg-primary px-3 py-1.5 text-xs font-medium text-primary-foreground transition-colors hover:bg-primary/80"
          >
            Send
          </button>
        </div>
      )}
    </div>
  )
}

export { AiFeedback, type FeedbackValue }
