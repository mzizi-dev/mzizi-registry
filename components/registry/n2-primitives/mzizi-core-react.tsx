"use client"

/**
 * Brings the Mzizi parts of a React page to life: `setupCore` from `mzizi-core.ts`, each
 * time the page shows new ones. Put it in the layout once, after the parts.
 */
import { useEffect } from "react"

import { setupCore } from "./mzizi-core"

export function MziziCore() {
  useEffect(() => {
    setupCore()
  })
  return null
}
