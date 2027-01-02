import * as React from "react"

import { cn } from "@/lib/utils"

interface ChangeGroup {
  type: "added" | "changed" | "fixed" | "removed"
  items: string[]
}

const typeStyles = {
  added:
    "bg-status-success-container text-status-success-on-container",
  changed:
    "bg-primary/15 text-foreground",
  fixed:
    "bg-status-warning-container text-status-warning-on-container",
  removed: "bg-destructive-container text-destructive-text",
} as const

function ChangelogEntry({
  version,
  date,
  changes,
  emptyMessage = "No changes are listed for this version.",
  className,
  ...props
}: {
  version: string
  date: string
  changes: ChangeGroup[]
  /** What it says when the version lists no changes. */
  emptyMessage?: string
} & React.ComponentProps<"div">) {
  return (
    <div
      data-slot="changelog-entry"
      data-portal="https://mzizi.dev/components/changelog-entry"
      className={cn("flex flex-col gap-4", className)}
      {...props}
    >
      <div className="flex items-baseline gap-3">
        <h3 className="font-mono text-lg font-bold text-foreground">{version}</h3>
        <span className="text-sm text-muted-foreground">{date}</span>
      </div>
      {changes.length === 0 && <p className="text-sm text-muted-foreground">{emptyMessage}</p>}
      <div className="flex flex-col gap-3">
        {changes.map((group) => (
          <div key={group.type} className="flex flex-col gap-2">
            <span
              className={cn(
                "inline-flex w-fit rounded-full px-2 py-0.5 text-xs font-medium capitalize",
                typeStyles[group.type]
              )}
            >
              {group.type}
            </span>
            <ul className="flex flex-col gap-2 pl-4">
              {group.items.map((item, index) => (
                <li
                  key={index}
                  className="list-disc text-sm text-foreground marker:text-muted-foreground"
                >
                  {item}
                </li>
              ))}
            </ul>
          </div>
        ))}
      </div>
    </div>
  )
}

export { ChangelogEntry, type ChangeGroup }
