"use client"

import * as React from "react"
import DOMPurify from "dompurify"

import { cn } from "@/lib/utils"
import { ArrowLeft, ArrowRight, Star } from "@/lib/icons"

/**
 * Tags a chapter body may contain.
 *
 * `content` is an HTML string written into the DOM, and a chapter body is
 * externally authored by construction — a serialised book, a CMS field, a
 * community submission. It was injected raw, so any caller passing content it
 * did not write itself shipped stored XSS, and nothing in the component or its
 * registry entry said the prop had to be sanitised first.
 *
 * An allow-list rather than a deny-list: prose needs a small, closed set of
 * tags, and a deny-list has to anticipate every sink browsers grow next. No
 * `style`, no `id`, and no event handlers — DOMPurify strips `on*` regardless,
 * but the narrow attribute list is what keeps a chapter from restyling the page
 * around it.
 */
const ALLOWED_TAGS = [
  "p",
  "br",
  "hr",
  "blockquote",
  "pre",
  "code",
  "strong",
  "b",
  "em",
  "i",
  "u",
  "s",
  "sup",
  "sub",
  "mark",
  "small",
  "h1",
  "h2",
  "h3",
  "h4",
  "h5",
  "h6",
  "ul",
  "ol",
  "li",
  "dl",
  "dt",
  "dd",
  "a",
  "img",
  "figure",
  "figcaption",
  "span",
  "div",
  "table",
  "thead",
  "tbody",
  "tfoot",
  "tr",
  "th",
  "td",
  "caption",
]
const ALLOWED_ATTR = [
  "href",
  "title",
  "alt",
  "src",
  "width",
  "height",
  "lang",
  "dir",
  "colspan",
  "rowspan",
]

function sanitize(html: string): string {
  return DOMPurify.sanitize(html, {
    ALLOWED_TAGS,
    ALLOWED_ATTR,
    // Drop javascript:, data: and every other scheme that is not a document.
    ALLOWED_URI_REGEXP: /^(?:https?|mailto|tel|#|\/|\.)/i,
  })
}

interface ChapterReaderProps extends React.ComponentProps<"article"> {
  title: string
  chapterNumber?: number
  /** Chapter body as HTML. Sanitised on render — see `sanitize` above. */
  content: string
  authorName?: string
  wordCount?: number
  readingTimeMin?: number
  fontSize?: "sm" | "default" | "lg" | "xl"
  onBookmark?: () => void
  isBookmarked?: boolean
  onNextChapter?: () => void
  onPrevChapter?: () => void
  hasNext?: boolean
  hasPrev?: boolean
}

const fontSizeClasses = {
  sm: "text-sm leading-relaxed",
  default: "text-base leading-relaxed",
  lg: "text-lg leading-loose",
  xl: "text-xl leading-loose",
}

function ChapterReader({
  title,
  chapterNumber,
  content,
  authorName,
  wordCount,
  readingTimeMin,
  fontSize = "default",
  onBookmark,
  isBookmarked,
  onNextChapter,
  onPrevChapter,
  hasNext,
  hasPrev,
  className,
  ...props
}: ChapterReaderProps) {
  return (
    <article
      data-slot="chapter-reader"
      data-portal="https://mzizi.dev/components/chapter-reader"
      className={cn("mx-auto max-w-2xl px-4 py-8", className)}
      {...props}
    >
      {/* Header */}
      <header className="mb-8 text-center">
        {chapterNumber !== undefined && (
          <div className="text-xs font-medium tracking-wider text-muted-foreground uppercase">
            Chapter {chapterNumber}
          </div>
        )}
        <h1 className="mt-2 text-2xl font-bold" style={{ fontFamily: "var(--font-serif, serif)" }}>
          {title}
        </h1>
        <div className="mt-2 flex items-center justify-center gap-3 text-xs text-muted-foreground">
          {authorName && <span>by {authorName}</span>}
          {wordCount && <span>{wordCount.toLocaleString()} words</span>}
          {readingTimeMin && <span>{readingTimeMin} min read</span>}
        </div>
        {onBookmark && (
          <button
            onClick={onBookmark}
            className="mt-3 inline-flex h-8 items-center gap-2 rounded-full border border-border px-3 text-xs font-medium transition-colors hover:bg-foreground/6"
            aria-label={isBookmarked ? "Remove bookmark" : "Add bookmark"}
          >
            <Star className={cn("size-4", isBookmarked && "fill-current")} aria-hidden="true" />
            {isBookmarked ? "Bookmarked" : "Bookmark"}
          </button>
        )}
      </header>

      {/* Content */}
      <div
        className={cn(
          "prose prose-neutral dark:prose-invert max-w-none",
          fontSizeClasses[fontSize]
        )}
        style={{ fontFamily: "var(--font-serif, serif)" }}
        dangerouslySetInnerHTML={{ __html: sanitize(content) /* nosemgrep (DOMPurify, above) */ }}
      />

      {/* Navigation */}
      {(hasPrev || hasNext) && (
        <nav className="mt-12 flex items-center justify-between border-t border-border pt-6">
          {hasPrev && onPrevChapter ? (
            <button
              onClick={onPrevChapter}
              className="inline-flex h-12 items-center gap-2 rounded-full border border-border px-6 text-sm font-medium transition-colors hover:bg-foreground/6"
            >
              <ArrowLeft className="size-4" aria-hidden="true" />
              Previous
            </button>
          ) : (
            <div />
          )}
          {hasNext && onNextChapter ? (
            <button
              onClick={onNextChapter}
              className="inline-flex h-12 items-center gap-2 rounded-full bg-primary px-6 text-sm font-medium text-primary-foreground"
            >
              Next Chapter
              <ArrowRight className="size-4" aria-hidden="true" />
            </button>
          ) : (
            <div />
          )}
        </nav>
      )}
    </article>
  )
}

export { ChapterReader }
export type { ChapterReaderProps }
