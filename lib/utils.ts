import { clsx, type ClassValue } from "clsx"
import { extendTailwindMerge } from "tailwind-merge"

/** The type scale of `mzizi-tokens-globals.css`, by the names after `text-`. */
const textSizes = [
  "display", "display-sm", "h1", "h2", "h3", "h4", "h5", "h6",
  "body-lg", "body", "body-sm", "small", "caption", "code",
]

/**
 * What Mzizi names that Tailwind doesn't. Without `font-size`, `text-body` was read as a text
 * colour, so the next `text-foreground` removed it and the words fell back to the size around them.
 * `shadow-soft` is a card's lift, not a shadow colour, so a later `shadow-*` class replaces it.
 */
const twMerge = extendTailwindMerge({
  extend: {
    classGroups: { "font-size": [{ text: textSizes }], shadow: [{ shadow: ["soft"] }] },
  },
})

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs))
}
