"use client"

import { useState } from "react"
import { Button } from "@/components/ui/button"
import { Separator } from "@/components/ui/separator"
import { Home, BarChart3, Users, FileText, Settings, ChevronsUpDown, Check } from "@/lib/icons"

const workspaces = [
  { id: "mukoko", label: "Mukoko", color: "bg-cobalt" },
  { id: "events", label: "Mukoko Events", color: "bg-malachite" },
  { id: "bundu", label: "Bundu", color: "bg-malachite" },
]

const navItems = [
  { icon: Home, label: "Home" },
  { icon: BarChart3, label: "Analytics" },
  { icon: Users, label: "Team" },
  { icon: FileText, label: "Documents" },
  { icon: Settings, label: "Settings" },
]

function Sidebar15() {
  const [activeWs, setActiveWs] = useState("mukoko")
  const [wsOpen, setWsOpen] = useState(false)

  return (
    <aside
      data-slot="sidebar-block"
      data-portal="https://mzizi.dev/components/sidebar-block"
      aria-label="Sidebar navigation"
      className="flex h-screen w-60 flex-col border-r border-border bg-card"
    >
      {/* Workspace switcher */}
      <div className="relative p-3">
        <button
          onClick={() => setWsOpen(!wsOpen)}
          className="flex w-full items-center gap-3 rounded-[var(--radius-lg,14px)] border border-border px-3 py-2 text-left transition-colors hover:bg-foreground/6"
        >
          <span
            className={`size-5 shrink-0 rounded ${workspaces.find((w) => w.id === activeWs)?.color}`}
          />
          <span className="flex-1 text-sm font-medium text-foreground">
            {workspaces.find((w) => w.id === activeWs)?.label}
          </span>
          <ChevronsUpDown className="size-4 text-muted-foreground" />
        </button>
        {wsOpen && (
          <div className="absolute inset-x-3 top-full z-10 mt-1 rounded-[var(--radius-lg,14px)] border border-border bg-popover p-1 shadow-md">
            {workspaces.map((ws) => (
              <button
                key={ws.id}
                onClick={() => {
                  setActiveWs(ws.id)
                  setWsOpen(false)
                }}
                className="flex w-full items-center gap-3 rounded-[var(--radius-md,12px)] px-3 py-2 text-sm transition-colors hover:bg-foreground/6"
              >
                <span className={`size-4 shrink-0 rounded ${ws.color}`} />
                <span className="flex-1 text-foreground">{ws.label}</span>
                {activeWs === ws.id && <Check className="size-4 text-malachite-text" />}
              </button>
            ))}
          </div>
        )}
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
    </aside>
  )
}

export { Sidebar15 }
