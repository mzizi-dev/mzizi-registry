"use client"

import { useState } from "react"
import { Button } from "@/components/ui/button"
import { Separator } from "@/components/ui/separator"
import { Home, BarChart3, Users, FileText, Settings, Moon, Sun, Zap } from "@/lib/icons"

const navItems = [
  { icon: Home, label: "Home" },
  { icon: BarChart3, label: "Analytics" },
  { icon: Users, label: "Team" },
  { icon: FileText, label: "Documents" },
  { icon: Settings, label: "Settings" },
]

function Sidebar14() {
  const [dark, setDark] = useState(false)

  return (
    <aside
      data-slot="sidebar-block"
      data-portal="https://mzizi.dev/components/sidebar-block"
      aria-label="Sidebar navigation"
      className="flex h-screen w-60 flex-col border-r border-border bg-card"
    >
      <div className="flex h-14 items-center gap-2 px-4">
        <Zap className="size-5 text-cobalt-text" />
        <span className="font-serif text-lg font-semibold text-foreground">Mukoko</span>
      </div>
      <Separator />
      <nav className="flex-1 space-y-2 p-3">
        {navItems.map((item) => (
          <Button key={item.label} variant="ghost" className="w-full justify-start gap-3" size="sm">
            <item.icon className="size-4" />
            {item.label}
          </Button>
        ))}
      </nav>
      <Separator />
      <div className="p-3">
        <div className="flex items-center justify-between rounded-[var(--radius-lg,14px)] bg-muted px-3 py-2">
          <span className="text-sm text-muted-foreground">Theme</span>
          <button
            onClick={() => setDark(!dark)}
            className="flex size-8 items-center justify-center rounded-[var(--radius-md,12px)] bg-background text-foreground transition-colors hover:bg-accent"
            aria-label="Toggle theme"
          >
            {dark ? <Sun className="size-4" /> : <Moon className="size-4" />}
          </button>
        </div>
      </div>
    </aside>
  )
}

export { Sidebar14 }
