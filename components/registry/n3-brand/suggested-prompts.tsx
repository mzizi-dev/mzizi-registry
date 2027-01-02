"use client"

import * as React from "react"

import { cn } from "@/lib/utils"

function SuggestedPrompts({
  className,
  prompts,
  onSelect,
  ...props
}: React.ComponentProps<"div"> & {
  prompts: string[]
  onSelect?: (prompt: string) => void
}) {
  // With nothing to suggest, it leaves its room to the chat.
  if (prompts.length === 0) return null
  return (
    <div
      data-slot="suggested-prompts"
      data-portal="https://mzizi.dev/components/suggested-prompts"
      role="group"
      aria-label="Suggested prompts"
      className={cn("flex scrollbar-none gap-2 overflow-x-auto pb-1", className)}
      {...props}
    >
      {prompts.map((prompt) => (
        <button
          key={prompt}
          onClick={() => onSelect?.(prompt)}
          className="inline-flex shrink-0 items-center rounded-full border border-border bg-input/30 px-3 py-1.5 text-sm text-foreground transition-colors hover:bg-input/50 hover:text-foreground"
        >
          {prompt}
        </button>
      ))}
    </div>
  )
}

export { SuggestedPrompts }
