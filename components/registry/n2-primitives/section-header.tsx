import * as React from "react"

import { cn } from "@/lib/utils"

type MineralAccent = "cobalt" | "tanzanite" | "malachite" | "gold" | "terracotta"

interface SectionHeaderProps extends React.ComponentProps<"div"> {
  title: string
  description?: string
  action?: React.ReactNode
  mineral?: MineralAccent
}

const MINERAL_DOT: Record<MineralAccent, string> = {
  cobalt: "bg-cobalt",
  tanzanite: "bg-tanzanite",
  malachite: "bg-malachite",
  gold: "bg-gold",
  terracotta: "bg-terracotta",
}

function SectionHeader({
  className,
  title,
  description,
  action,
  mineral,
  ...props
}: SectionHeaderProps) {
  return (
    <div
      data-slot="section-header"
      data-portal="https://mzizi.dev/components/section-header"
      className={cn("flex items-start justify-between gap-4", className)}
      {...props}
    >
      <div className="flex items-start gap-3">
        {mineral && (
          <div className={cn("mt-2.5 size-2 shrink-0 rounded-full", MINERAL_DOT[mineral])} />
        )}
        <div>
          <h2 className="text-lg font-semibold">{title}</h2>
          {description && <p className="mt-1 text-sm text-muted-foreground">{description}</p>}
        </div>
      </div>
      {action && <div className="shrink-0">{action}</div>}
    </div>
  )
}

export { SectionHeader, type SectionHeaderProps, type MineralAccent }
