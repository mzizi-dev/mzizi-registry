"use client"
import * as React from "react"
import { cn } from "@/lib/utils"
import { PageErrorBoundary, SectionErrorBoundary } from "@/components/ui/section-error-boundary"
interface MapPageProps {
  mapContent?: React.ReactNode
  searchBar?: React.ReactNode
  bottomSheet?: React.ReactNode
  showMyLocation?: boolean
  children?: React.ReactNode
  loading?: boolean
  /** Draws the failed or the not found version: the map didn't come. Search and the sheet stay. */
  state?: "failed" | "missing"
  /** Asks for the map again. Without it the failed version has no button. */
  onRetry?: () => void
  className?: string
}
export function MapPage({
  mapContent,
  searchBar,
  bottomSheet,
  children,
  loading = false,
  state,
  onRetry,
  className,
}: MapPageProps) {
  if (loading)
    return (
      <main
        data-slot="map-page"
        data-portal="https://mzizi.dev/components/map-page"
        data-loading
        role="main"
        className={cn("relative h-screen animate-pulse", className)}
      >
        <div className="h-full bg-muted" />
        <div className="absolute top-4 right-4 left-4 h-12 rounded-full bg-card shadow" />
      </main>
    )
  return (
    <main
      data-slot="map-page"
      role="main"
      aria-label="Map"
      className={cn("relative flex h-screen flex-col", className)}
    >
      {searchBar && (
        <div className="absolute top-4 right-4 left-4 z-10">
          <SectionErrorBoundary section="Search" size="inline">
            {searchBar}
          </SectionErrorBoundary>
        </div>
      )}
      <div className="relative flex-1">
        <SectionErrorBoundary
          section="The map"
          look="plain"
          state={state}
          onRetry={onRetry}
          // It fills the map's place, and starts below the search box that floats there.
          frame={
            <div
              className={cn(
                "flex h-full flex-col items-center justify-center bg-muted",
                searchBar && "pt-16"
              )}
            />
          }
        >
          {mapContent || (
            <div className="flex h-full items-center justify-center bg-muted text-sm text-muted-foreground">
              Map loads here
            </div>
          )}
        </SectionErrorBoundary>
        <PageErrorBoundary section="This part">{children}</PageErrorBoundary>
      </div>
      {bottomSheet && (
        <div className="relative z-10">
          <SectionErrorBoundary section="This part">{bottomSheet}</SectionErrorBoundary>
        </div>
      )}
    </main>
  )
}
export type { MapPageProps }
