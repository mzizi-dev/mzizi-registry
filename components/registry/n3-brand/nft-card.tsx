import * as React from "react"
import { cn } from "@/lib/utils"
import { Gem } from "@/lib/icons"

type NftType = "ticket" | "badge" | "chapter" | "artwork" | "collectible"

interface NftCardProps extends React.ComponentProps<"div"> {
  name: string
  imageUrl?: string
  collection?: string
  tokenId?: string
  type?: NftType
  onClick?: () => void
}

const typeColors: Record<NftType, string> = {
  ticket: "bg-malachite-container text-malachite-on-container",
  badge: "bg-gold-container text-gold-on-container",
  chapter: "bg-tanzanite-container text-tanzanite-on-container",
  artwork: "bg-cobalt-container text-cobalt-on-container",
  collectible: "bg-terracotta-container text-terracotta-on-container",
}

function NftCard({
  name,
  imageUrl,
  collection,
  tokenId,
  type,
  onClick,
  className,
  ...props
}: NftCardProps) {
  return (
    <div
      data-slot="nft-card"
      data-portal="https://mzizi.dev/components/nft-card"
      className={cn(
        "group overflow-hidden rounded-[var(--radius-lg,14px)] shadow-soft bg-card",
        onClick && "cursor-pointer",
        className
      )}
      onClick={onClick}
      role={onClick ? "button" : undefined}
      tabIndex={onClick ? 0 : undefined}
      {...props}
    >
      <div className="aspect-square bg-muted">
        {imageUrl ? (
          <img
            src={imageUrl}
            alt={name}
            className="size-full object-cover"
          />
        ) : (
          <div className="flex size-full items-center justify-center text-2xl text-muted-foreground">
            <Gem className="size-8" aria-hidden="true" />
          </div>
        )}
      </div>
      <div className="p-3">
        <div className="flex items-start justify-between gap-2">
          <div className="line-clamp-1 text-sm font-medium">{name}</div>
          {type && (
            <span
              className={cn(
                "shrink-0 rounded-full px-1.5 py-0.5 text-sm font-bold uppercase",
                typeColors[type]
              )}
            >
              {type}
            </span>
          )}
        </div>
        {collection && (
          <div className="mt-0.5 truncate text-xs text-muted-foreground">{collection}</div>
        )}
        {tokenId && (
          <div className="mt-1 font-mono text-sm text-muted-foreground">#{tokenId}</div>
        )}
      </div>
    </div>
  )
}

export { NftCard }
export type { NftCardProps }
