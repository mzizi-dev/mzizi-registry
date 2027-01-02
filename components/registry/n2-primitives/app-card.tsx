import * as React from "react"

import { cn } from "@/lib/ui-utils"
import { cardVariants } from "@/lib/ui-variants"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/**
 * Card — the Dashboard Standard card (`contracts/app/card`), held to that whole
 * contract: the `.card` surface with `cardVariants` padding (0 / 16 / 24 / 32px). The
 * React twin of `app-card.astro`; a server component. The registry primitive, with its
 * header, title, description, action, content and footer parts, is `card`.
 */
export function Card({
  padding,
  className,
  label = "This part",
  children,
  ...props
}: React.ComponentProps<"div"> & {
  padding?: "none" | "sm" | "md" | "lg"
  /** What it is called where what is in it couldn't be drawn: "<label> couldn't load". */
  label?: string
}) {
  return (
    <div data-slot="card" className={cn(cardVariants({ padding }), className)} {...props}>
      {children != null && (
        <SectionErrorBoundary section={label} look="plain">
          {children}
        </SectionErrorBoundary>
      )}
    </div>
  )
}
