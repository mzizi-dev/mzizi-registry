"use client"

import * as React from "react"
import { cva, type VariantProps } from "class-variance-authority"
import { X } from "@/lib/icons"

import { cn } from "@/lib/utils"

const announcementBarVariants = cva(
  "relative flex w-full items-center justify-center gap-3 px-4 py-2.5 text-sm font-medium transition-all",
  {
    variants: {
      variant: {
        info: "bg-status-info/10 text-status-info-text dark:bg-status-info/20",
        success: "bg-status-success/10 text-status-success-text dark:bg-status-success/20",
        warning: "bg-status-warning/10 text-status-warning-text dark:bg-status-warning/20",
      },
    },
    defaultVariants: {
      variant: "info",
    },
  }
)

interface AnnouncementBarProps
  extends React.ComponentProps<"div">, VariantProps<typeof announcementBarVariants> {
  message: string
  dismissible?: boolean
  action?: React.ReactNode
  onDismiss?: () => void
}

function AnnouncementBar({
  className,
  variant = "info",
  message,
  dismissible = true,
  action,
  onDismiss,
  ...props
}: AnnouncementBarProps) {
  const [dismissed, setDismissed] = React.useState(false)

  if (dismissed) return null

  return (
    <div
      data-slot="announcement-bar"
      data-portal="https://mzizi.dev/components/announcement-bar"
      data-variant={variant}
      role="status"
      className={cn(announcementBarVariants({ variant }), className)}
      {...props}
    >
      <span className="flex-1 text-center">{message}</span>
      {action && <div className="shrink-0">{action}</div>}
      {dismissible && (
        <button
          type="button"
          className="absolute right-2 rounded-[var(--radius-md,12px)] p-1 transition-colors hover:bg-foreground/10"
          aria-label="Dismiss announcement"
          onClick={() => {
            setDismissed(true)
            onDismiss?.()
          }}
        >
          <X className="size-4" />
        </button>
      )}
    </div>
  )
}

export { AnnouncementBar, announcementBarVariants, type AnnouncementBarProps }
