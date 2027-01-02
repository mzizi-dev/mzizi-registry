"use client"

import * as React from "react"
import { Copy, ExternalLink } from "@/lib/icons"

import { EmptyState } from "@/components/ui/app-empty-state"
import { cn } from "@/lib/utils"

interface PropertyItem {
  label: string
  value: React.ReactNode
  copyable?: string
  href?: string
}

interface PropertyListProps extends React.ComponentProps<"dl"> {
  items: PropertyItem[]
  /** What it says when `items` is empty. */
  emptyTitle?: string
  emptyMessage?: string
}

function PropertyList({
  className,
  items,
  emptyTitle = "No details yet",
  emptyMessage,
  ...props
}: PropertyListProps) {
  // A <dl> may hold only terms and details, so the empty version stands in its place.
  if (items.length === 0)
    return (
      <div
        data-slot="property-list"
        className={className}
        {...(props as React.ComponentProps<"div">)}
      >
        <EmptyState look="plain" level={3} title={emptyTitle} message={emptyMessage} />
      </div>
    )
  return (
    <dl
      data-slot="property-list"
      data-portal="https://mzizi.dev/components/property-list"
      className={cn("divide-y divide-border text-sm", className)}
      {...props}
    >
      {items.map((item) => (
        <PropertyListItem key={item.label} item={item} />
      ))}
    </dl>
  )
}

function PropertyListItem({ item }: { item: PropertyItem }) {
  return (
    <div
      data-slot="property-list-item"
      className="flex items-start justify-between gap-4 py-3 first:pt-0 last:pb-0"
    >
      <dt className="shrink-0 text-muted-foreground">{item.label}</dt>
      <dd className="flex items-center gap-2 text-right font-medium">
        {item.href ? (
          <a
            href={item.href}
            target="_blank"
            rel="noopener noreferrer"
            className="inline-flex items-center gap-2 text-primary hover:underline"
          >
            {item.value}
            <ExternalLink className="size-3" />
          </a>
        ) : (
          <span>{item.value}</span>
        )}
        {item.copyable && <CopyButton text={item.copyable} />}
      </dd>
    </div>
  )
}

function CopyButton({ text }: { text: string }) {
  return (
    <button
      type="button"
      className="inline-flex shrink-0 text-muted-foreground transition-colors hover:text-foreground"
      aria-label={`Copy ${text}`}
      onClick={() => navigator.clipboard?.writeText(text)}
    >
      <Copy className="size-3.5" />
    </button>
  )
}

export { PropertyList, type PropertyItem, type PropertyListProps }
