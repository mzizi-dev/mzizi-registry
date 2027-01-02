"use client"

import * as React from "react"
import { ChevronRight } from "@/lib/icons"

import { cn } from "@/lib/utils"
import { EmptyState } from "@/components/ui/app-empty-state"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

interface TreeNode {
  id: string
  label: string
  icon?: React.ReactNode
  children?: TreeNode[]
}

interface TreeViewProps extends Omit<React.ComponentProps<"div">, "onSelect"> {
  data: TreeNode[]
  onSelect?: (id: string) => void
  expandedIds?: Set<string>
  defaultExpandedIds?: Set<string>
  /** The list is still on its way: it doesn't say yet that there is nothing in it. */
  loading?: boolean
  /** Draws the failed or the not found version: the list didn't come. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  /** What it says when there is nothing in it. */
  emptyTitle?: string
  emptyMessage?: string
}

function TreeView({
  className,
  data,
  onSelect,
  expandedIds: controlledExpandedIds,
  defaultExpandedIds,
  loading = false,
  state,
  onRetry,
  emptyTitle = "Nothing here yet",
  emptyMessage,
  ...props
}: TreeViewProps) {
  const [internalExpandedIds, setInternalExpandedIds] = React.useState<Set<string>>(
    defaultExpandedIds ?? new Set()
  )
  const expandedIds = controlledExpandedIds ?? internalExpandedIds

  const toggle = React.useCallback(
    (id: string) => {
      if (!controlledExpandedIds) {
        setInternalExpandedIds((prev) => {
          const next = new Set(prev)
          if (next.has(id)) next.delete(id)
          else next.add(id)
          return next
        })
      }
    },
    [controlledExpandedIds]
  )

  const failed = loading ? undefined : state
  if (failed || (!loading && data.length === 0))
    return (
      <div data-slot="tree-view" className={className} {...props}>
        {failed ? (
          <SectionErrorBoundary
            section="This list"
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
      data-slot="tree-view"
      data-portal="https://mzizi.dev/components/tree-view"
      role="tree"
      className={cn("text-sm", className)}
      {...props}
    >
      {data.map((node) => (
        <TreeNodeItem
          key={node.id}
          node={node}
          level={0}
          expandedIds={expandedIds}
          onToggle={toggle}
          onSelect={onSelect}
        />
      ))}
    </div>
  )
}

function TreeNodeItem({
  node,
  level,
  expandedIds,
  onToggle,
  onSelect,
}: {
  node: TreeNode
  level: number
  expandedIds: Set<string>
  onToggle: (id: string) => void
  onSelect?: (id: string) => void
}) {
  const hasChildren = node.children && node.children.length > 0
  const isExpanded = expandedIds.has(node.id)

  return (
    <div data-slot="tree-node" role="treeitem" aria-expanded={hasChildren ? isExpanded : undefined}>
      <div
        className={cn(
          "flex cursor-pointer items-center gap-2 rounded-[var(--radius-md,12px)] px-2 py-1.5 transition-colors hover:bg-foreground/6",
          "outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50"
        )}
        style={{ paddingLeft: `${level * 20 + 8}px` }}
        tabIndex={0}
        onClick={() => {
          if (hasChildren) onToggle(node.id)
          onSelect?.(node.id)
        }}
        onKeyDown={(e) => {
          if (e.key === "Enter" || e.key === " ") {
            e.preventDefault()
            if (hasChildren) onToggle(node.id)
            onSelect?.(node.id)
          }
        }}
      >
        {hasChildren ? (
          <ChevronRight
            className={cn(
              "size-4 shrink-0 text-muted-foreground transition-transform duration-200",
              isExpanded && "rotate-90"
            )}
          />
        ) : (
          <span className="size-4 shrink-0" />
        )}
        {node.icon && <span className="shrink-0 text-muted-foreground">{node.icon}</span>}
        <span className="truncate">{node.label}</span>
      </div>
      {hasChildren && isExpanded && (
        <div
          className="relative ml-[19px] border-l border-muted"
          style={{ marginLeft: `${level * 20 + 19}px` }}
        >
          {node.children!.map((child) => (
            <TreeNodeItem
              key={child.id}
              node={child}
              level={level + 1}
              expandedIds={expandedIds}
              onToggle={onToggle}
              onSelect={onSelect}
            />
          ))}
        </div>
      )}
    </div>
  )
}

export { TreeView, type TreeNode, type TreeViewProps }
