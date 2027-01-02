"use client"

import * as React from "react"

import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

function MasonryGrid({
  children,
  columns = 3,
  gap = "1rem",
  className,
  ...props
}: {
  children: React.ReactNode
  columns?: number
  gap?: string
} & React.ComponentProps<"div">) {
  return (
    <div
      data-slot="masonry-grid"
      data-portal="https://mzizi.dev/components/masonry-grid"
      className={cn("[&>*]:break-inside-avoid", className)}
      style={{
        columns,
        columnGap: gap,
      }}
      {...props}
    >
      {React.Children.map(children, (child) => (
        <div style={{ marginBottom: gap }}>
          <SectionErrorBoundary section="This one" level={3}>
            {child}
          </SectionErrorBoundary>
        </div>
      ))}
    </div>
  )
}

export { MasonryGrid }
