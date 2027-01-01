import * as React from "react"
import { cva, type VariantProps } from "class-variance-authority"
import { cn } from "@/lib/utils"
import { Badge } from "@/components/ui/badge"

const featuredCardVariants = cva(
  "ring-border bg-card text-card-foreground group/featured relative flex flex-col overflow-hidden rounded-2xl ring-1 transition-shadow hover:ring-border-control",
  {
    variants: {
      mineral: {
        cobalt: "",
        tanzanite: "",
        malachite: "",
        gold: "",
        terracotta: "",
      },
    },
    defaultVariants: {
      mineral: "cobalt",
    },
  }
)

/* The mineral shows as a dot in the badge. Complete literal class strings, so Tailwind generates every one. */
const mineralDots = {
  cobalt: "bg-[var(--color-cobalt)]",
  tanzanite: "bg-[var(--color-tanzanite)]",
  malachite: "bg-[var(--color-malachite)]",
  gold: "bg-[var(--color-gold)]",
  terracotta: "bg-[var(--color-terracotta)]",
} as const

interface FeaturedCardProps extends VariantProps<typeof featuredCardVariants> {
  title: string
  description?: string
  image?: string
  badge?: string
  href?: string
  className?: string
}

function FeaturedCard({
  title,
  description,
  image,
  badge,
  href,
  mineral = "cobalt",
  className,
}: FeaturedCardProps) {
  const classes = cn(featuredCardVariants({ mineral, className }))
  const content = (
    <>
      {image && (
        <div className="aspect-video w-full overflow-hidden">
          <img
            src={image}
            alt={title}
            className="size-full object-cover"
          />
        </div>
      )}
      <div className="flex flex-1 flex-col gap-2 p-6">
        {badge && (
          <Badge variant="secondary" className="w-fit">
            <span aria-hidden="true" className={cn("size-2 rounded-full", mineralDots[mineral ?? "cobalt"])} />
            {badge}
          </Badge>
        )}
        <h3 className="font-serif text-lg font-medium">
          {!badge && mineral && (
            <span aria-hidden="true" className={cn("me-2 inline-block size-2 rounded-full align-middle", mineralDots[mineral])} />
          )}
          {title}
        </h3>
        {description && (
          <p className="line-clamp-3 text-sm leading-relaxed text-muted-foreground">
            {description}
          </p>
        )}
      </div>
    </>
  )

  if (href) {
    return (
      <a href={href} data-slot="featured-card" data-mineral={mineral} className={classes}>
        {content}
      </a>
    )
  }

  return (
    <div data-slot="featured-card" data-mineral={mineral} className={classes}>
      {content}
    </div>
  )
}

export { FeaturedCard, featuredCardVariants }
export type { FeaturedCardProps }
