import * as React from "react"
import { Star, QuoteIcon } from "@/lib/icons"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"
import { cn } from "@/lib/utils"

interface ReviewCardProps {
  /** Render the skeleton instead of the content. */
  loading?: boolean
  /** Draws the failed or the not found version: the review didn't come, or was taken away. */
  state?: "failed" | "missing"
  /** Asks for the review again. Without it the failed version has no button. */
  onRetry?: () => void
  author: string
  rating: number
  content: string
  date?: string
  avatar?: string
  className?: string
}

/** Drawn inside the boundary, so a review with something missing takes only the card's own room. */
function Review({
  author,
  rating,
  content,
  date,
  avatar,
}: Pick<ReviewCardProps, "author" | "rating" | "content" | "date" | "avatar">) {
  return (
    <>
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-2">
          {Array.from({ length: 5 }, (_, i) => (
            <Star
              key={i}
              className={cn(
                "size-4",
                i < rating
                  ? "fill-gold text-gold-text"
                  : "text-muted-foreground/30"
              )}
            />
          ))}
        </div>
        <QuoteIcon className="size-5 text-muted-foreground/20" />
      </div>
      <p className="flex-1 text-sm leading-relaxed text-foreground">{content}</p>
      <div className="flex items-center gap-3">
        {avatar ? (
          <img src={avatar} alt={author} className="size-8 rounded-full object-cover" />
        ) : (
          <div className="flex size-8 items-center justify-center rounded-full bg-muted text-xs font-medium text-muted-foreground">
            {author.charAt(0).toUpperCase()}
          </div>
        )}
        <div className="flex flex-col">
          <span className="text-sm font-medium">{author}</span>
          {date && <span className="text-xs text-muted-foreground">{date}</span>}
        </div>
      </div>
    </>
  )
}

function ReviewCard({
  loading = false,
  state,
  onRetry,
  author,
  rating,
  content,
  date,
  avatar,
  className,
}: ReviewCardProps) {
  if (loading)
    return (
      <div
        data-slot="review-card"
        data-portal="https://mzizi.dev/components/review-card"
        data-loading
        className={cn("animate-pulse space-y-3 rounded-[var(--radius-lg,14px)] bg-card p-4 shadow-soft", className)}
      >
        <div className="h-4 w-2/3 rounded bg-muted" />
        <div className="h-3 w-full rounded bg-muted" />
        <div className="h-3 w-1/2 rounded bg-muted" />
      </div>
    )

  return (
    <div
      data-slot="review-card"
      className={cn(
        "flex flex-col gap-4 rounded-[var(--radius-lg,14px)] bg-card p-6 text-sm text-card-foreground shadow-soft",
        className
      )}
    >
      <SectionErrorBoundary
        section="This review"
        look="plain"
        level={3}
        state={state}
        onRetry={onRetry}
      >
        <Review author={author} rating={rating} content={content} date={date} avatar={avatar} />
      </SectionErrorBoundary>
    </div>
  )
}

export { ReviewCard }
export type { ReviewCardProps }
