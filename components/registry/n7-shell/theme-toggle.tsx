"use client"

import * as React from "react"
import { useTheme } from "next-themes"

import { Button } from "@/components/ui/button"
import { Monitor, Moon, Sun } from "@/lib/icons"

/* ═══════════════════════════════════════════════════════════════
   THEME TOGGLE — N7 shell

   One button that steps through automatic, light and dark, and says
   which one is on. The header and the sidebar draw it.
   ═══════════════════════════════════════════════════════════════ */

type Theme = "light" | "dark" | "system"

/** The next theme after each one. */
const NEXT: Record<Theme, Theme> = { system: "light", light: "dark", dark: "system" }

const ICONS = { system: Monitor, light: Sun, dark: Moon }

const LABELS: Record<Theme, string> = {
  system: "Theme: automatic. Press for light.",
  light: "Theme: light. Press for dark.",
  dark: "Theme: dark. Press for automatic.",
}

/** `labels` replaces what a screen reader says for each theme, so it reads in any language. */
export function ThemeToggle({ labels }: { labels?: Partial<Record<Theme, string>> }) {
  const { theme, setTheme } = useTheme()
  // The server does not know the reader's theme, so the first paint is the automatic one.
  const [mounted, setMounted] = React.useState(false)
  React.useEffect(() => setMounted(true), [])

  const now: Theme = mounted && (theme === "light" || theme === "dark") ? theme : "system"
  const Icon = ICONS[now]

  return (
    <Button
      variant="ghost"
      size="icon-sm"
      aria-label={labels?.[now] ?? LABELS[now]}
      onClick={() => setTheme(NEXT[now])}
    >
      <Icon size={16} aria-hidden />
    </Button>
  )
}
