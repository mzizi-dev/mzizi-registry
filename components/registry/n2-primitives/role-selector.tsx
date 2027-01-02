"use client"

import * as React from "react"
import { Shield } from "@/lib/icons"

import { cn } from "@/lib/utils"
import { EmptyState } from "@/components/ui/app-empty-state"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

interface Role {
  id: string
  name: string
  description: string
  permissions: string[]
}

function RoleSelector({
  roles,
  value,
  onChange,
  loading = false,
  state,
  onRetry,
  emptyTitle = "No roles yet",
  emptyMessage,
  className,
  ...props
}: {
  roles: Role[]
  value?: string
  onChange: (roleId: string) => void
  /** The list is still on its way: it doesn't say yet that there is nothing in it. */
  loading?: boolean
  /** Draws the failed or the not found version: the list didn't come. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  /** What it says when there is nothing in it. */
  emptyTitle?: string
  emptyMessage?: string
} & Omit<React.ComponentProps<"div">, "onChange">) {
  const failed = loading ? undefined : state
  if (failed || (!loading && roles.length === 0))
    return (
      <div data-slot="role-selector" className={className} {...props}>
        {failed ? (
          <SectionErrorBoundary
            section="The roles"
            look="plain"
            level={3}
            state={failed}
            onRetry={onRetry}
          />
        ) : (
          <EmptyState look="plain" level={3} title={emptyTitle} message={emptyMessage} />
        )}
      </div>
    )
  return (
    <div
      data-slot="role-selector"
      data-portal="https://mzizi.dev/components/role-selector"
      className={cn("flex flex-col gap-2", className)}
      role="radiogroup"
      aria-label="Select a role"
      {...props}
    >
      {roles.map((role) => {
        const isSelected = role.id === value
        return (
          <button
            key={role.id}
            type="button"
            role="radio"
            aria-checked={isSelected}
            onClick={() => onChange(role.id)}
            className={cn(
              "flex items-start gap-3 rounded-[var(--radius-xl,17px)] p-4 text-left ring-1 transition-all",
              isSelected
                ? "bg-primary/5 ring-2 ring-primary"
                : "bg-card ring-border hover:bg-secondary"
            )}
          >
            <div
              className={cn(
                "mt-0.5 flex size-4 shrink-0 items-center justify-center rounded-full border-2 transition-colors",
                isSelected
                  ? "border-primary"
                  : "border-border"
              )}
            >
              {isSelected && (
                <div className="size-2 rounded-full bg-primary" />
              )}
            </div>
            <div className="flex min-w-0 flex-1 flex-col gap-2">
              <div className="flex items-center gap-2">
                <span className="text-sm font-medium text-foreground">{role.name}</span>
                <span className="inline-flex items-center gap-2 text-xs text-muted-foreground">
                  <Shield className="size-3" />
                  {role.permissions.length} permissions
                </span>
              </div>
              <span className="text-sm text-muted-foreground">{role.description}</span>
            </div>
          </button>
        )
      })}
    </div>
  )
}

export { RoleSelector, type Role }
