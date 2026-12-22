"use client"
import * as React from "react"
import { useMziziHarness } from "@/lib/harness"
import { Loader2, Shield, TriangleAlert, type LucideIcon } from "@/lib/icons"

type CryptoFallbackState = "pqc-active" | "pqc-loading" | "classical-fallback" | "no-crypto"

interface MziziCryptoFallbackProps {
  children: React.ReactNode
  state: CryptoFallbackState
  pqcAlgorithm?: string
  classicalAlgorithm?: string
  showIndicator?: boolean
  className?: string
}

const STATE_CONFIG: Record<
  CryptoFallbackState,
  { color: string; label: string; icon: LucideIcon }
> = {
  "pqc-active": {
    color: "var(--crypto-quantum-safe, #22C55E)",
    label: "Quantum-Safe",
    icon: Shield,
  },
  "pqc-loading": {
    color: "var(--status-info, #3B82F6)",
    label: "Loading PQC...",
    icon: Loader2,
  },
  "classical-fallback": {
    color: "var(--crypto-classical, var(--crypto-classical, #3B82F6))",
    label: "Standard Security",
    icon: Shield,
  },
  "no-crypto": {
    color: "var(--crypto-none, #EF4444)",
    label: "Unverified",
    icon: TriangleAlert,
  },
}

export function MziziCryptoFallback({
  children,
  state,
  pqcAlgorithm = "CRYSTALS-Dilithium",
  classicalAlgorithm = "ECDSA",
  showIndicator = true,
  className,
}: MziziCryptoFallbackProps) {
  const { log } = useMziziHarness("crypto-fallback")

  React.useEffect(() => {
    if (state === "classical-fallback")
      log.warn("pqc_fallback", { pqc: pqcAlgorithm, classical: classicalAlgorithm })
  }, [state, pqcAlgorithm, classicalAlgorithm, log])

  const config = STATE_CONFIG[state]

  return (
    <div
      data-slot="mzizi-crypto-fallback"
      data-portal="https://mzizi.dev/components/mzizi-crypto-fallback"
      className={className}
    >
      {children}
      {showIndicator && state !== "pqc-active" && (
        <div
          role="status"
          className="mt-2 flex items-center gap-2 text-xs"
          style={{ color: config.color }}
        >
          <config.icon className={state === "pqc-loading" ? "animate-spin" : ""} size={12} />
          <span>
            {config.label}
            {state === "classical-fallback" ? ` (${classicalAlgorithm})` : ""}
          </span>
        </div>
      )}
    </div>
  )
}
export type { CryptoFallbackState, MziziCryptoFallbackProps }
