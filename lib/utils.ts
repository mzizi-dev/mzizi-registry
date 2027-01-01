import { clsx, type ClassValue } from "clsx"
import { extendTailwindMerge } from "tailwind-merge"

/** `shadow-soft` is a card's lift, not a shadow colour, so a later `shadow-*` class replaces it. */
const twMerge = extendTailwindMerge({ extend: { classGroups: { shadow: [{ shadow: ["soft"] }] } } })

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs))
}
