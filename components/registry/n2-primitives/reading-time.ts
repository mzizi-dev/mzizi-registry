/**
 * Word count and reading time for Markdown bodies. Code fences, inline
 * code, images and link targets are left out of the count, and reading
 * time is rounded up at 200 words a minute, never less than one minute.
 */

const WORDS_PER_MINUTE = 200;

export function countWords(markdown: string): number {
  if (!markdown) return 0;
  // Strip Markdown fences, links, and asset references before counting
  // so a 50-line code block doesn't inflate the count beyond what a
  // reader actually consumes.
  const text = markdown
    .replace(/```[\s\S]*?```/g, " ")
    .replace(/`[^`]*`/g, " ")
    .replace(/!\[[^\]]*\]\([^)]*\)/g, " ")
    .replace(/\[([^\]]+)\]\([^)]*\)/g, "$1")
    .replace(/[#>*_~`-]/g, " ");
  return text
    .split(/\s+/)
    .map((s) => s.trim())
    .filter(Boolean).length;
}

export function readingTimeMinutes(words: number): number {
  return Math.max(1, Math.ceil(words / WORDS_PER_MINUTE));
}
