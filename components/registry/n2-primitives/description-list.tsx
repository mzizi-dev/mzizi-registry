"use client"

import * as React from "react"
import { Copy, Check } from "@/lib/icons"

import { EmptyState } from "@/components/ui/app-empty-state"
import { cn } from "@/lib/utils"

interface DescriptionItem {
  term: string
  detail: React.ReactNode
  copyable?: boolean
}

function CopyableDetail({ detail }: { detail: React.ReactNode }) {
  const [copied, setCopied] = React.useState(false)

  function handleCopy() {
    const text = typeof detail === "string" ? detail : String(detail)
    navigator.clipboard.writeText(text)
    setCopied(true)
    setTimeout(() => setCopied(false), 2000)
  }

  return (
    <span className="inline-flex items-center gap-2">
      {detail}
      <button
        type="button"
        onClick={handleCopy}
        className="shrink-0 p-0.5 text-muted-foreground transition-colors hover:text-foreground"
        aria-label="Copy value"
      >
        {copied ? (
          <Check className="size-3 text-status-success-text" />
        ) : (
          <Copy className="size-3" />
        )}
      </button>
    </span>
  )
}

function DescriptionList({
  items,
  emptyTitle = "No details yet",
  emptyMessage,
  className,
  ...props
}: {
  items: DescriptionItem[]
  /** What it says when `items` is empty. */
  emptyTitle?: string
  emptyMessage?: string
} & React.ComponentProps<"dl">) {
  // A <dl> may hold only terms and details, so the empty version stands in its place.
  if (items.length === 0)
    return (
      <div
        data-slot="description-list"
        className={className}
        {...(props as React.ComponentProps<"div">)}
      >
        <EmptyState look="plain" level={3} title={emptyTitle} message={emptyMessage} />
      </div>
    )
  return (
    <dl
      data-slot="description-list"
      data-portal="https://mzizi.dev/components/description-list"
      className={cn("grid grid-cols-1 gap-x-6 gap-y-3 sm:grid-cols-[auto_1fr]", className)}
      {...props}
    >
      {items.map((item) => (
        <React.Fragment key={item.term}>
          <dt className="text-sm font-medium text-muted-foreground">{item.term}</dt>
          <dd className="text-sm text-foreground">
            {item.copyable ? <CopyableDetail detail={item.detail} /> : item.detail}
          </dd>
        </React.Fragment>
      ))}
    </dl>
  )
}

export { DescriptionList, type DescriptionItem }
