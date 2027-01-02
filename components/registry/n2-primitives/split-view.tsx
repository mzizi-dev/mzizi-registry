"use client"

import * as React from "react"

import { cn } from "@/lib/utils"
import { PageErrorBoundary, SectionErrorBoundary } from "@/components/ui/section-error-boundary"

interface SplitViewProps extends Omit<React.ComponentProps<"div">, "content"> {
  sidebar: React.ReactNode
  content: React.ReactNode
  sidebarWidth?: string
  sidebarPosition?: "left" | "right"
}

function SplitView({
  className,
  sidebar,
  content,
  sidebarWidth = "320px",
  sidebarPosition = "left",
  ...props
}: SplitViewProps) {
  return (
    <div
      data-slot="split-view"
      data-portal="https://mzizi.dev/components/split-view"
      className={cn(
        "flex min-h-0 w-full flex-col md:flex-row",
        sidebarPosition === "right" && "md:flex-row-reverse",
        className
      )}
      {...props}
    >
      <aside
        data-slot="split-view-sidebar"
        className={cn(
          "w-full shrink-0 overflow-y-auto border-border",
          sidebarPosition === "left"
            ? "border-b md:border-r md:border-b-0"
            : "border-b md:border-b-0 md:border-l"
        )}
        style={{ maxWidth: undefined }}
      >
        <div className="md:sticky md:top-0" style={{ width: "100%", maxWidth: sidebarWidth }}>
          <SectionErrorBoundary section="The side list" look="plain">
            {sidebar}
          </SectionErrorBoundary>
        </div>
      </aside>
      <main data-slot="split-view-content" className="min-w-0 flex-1 overflow-y-auto">
        <PageErrorBoundary section="This part">{content}</PageErrorBoundary>
      </main>
    </div>
  )
}

export { SplitView, type SplitViewProps }
