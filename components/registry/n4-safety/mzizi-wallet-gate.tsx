"use client";
import * as React from "react";
import { cn } from "@/lib/utils";
import { useMziziHarness } from "@/lib/harness";
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary";
import { Wallet } from "@/lib/icons";

type WalletStatus =
  "disconnected" | "connecting" | "connected" | "wrong-network";
type TokenType = "MIT" | "MXT" | "NST" | "NHC";

interface MziziWalletGateProps {
  children: React.ReactNode;
  walletStatus: WalletStatus;
  requiredToken?: TokenType;
  requiredBalance?: number;
  currentBalance?: number;
  onConnect?: () => void;
  fallback?: React.ReactNode;
  loading?: boolean;
  /** Draws the failed or the not found version: the check could not be made. */
  state?: "failed" | "missing";
  /** Makes the check again. Without it the failed version has no button. */
  onRetry?: () => void;
  className?: string;
}

const TOKEN_INFO: Record<
  TokenType,
  { label: string; color: string; desc: string }
> = {
  MIT: {
    label: "MIT (Identity)",
    color: "var(--primary)",
    desc: "Soulbound identity token — non-transferable",
  },
  MXT: {
    label: "MXT (Exchange)",
    color: "var(--status-warning)",
    desc: "Transferable token for transactions",
  },
  NST: {
    label: "NST (Storage)",
    color: "var(--primary)",
    desc: "Storage allocation token",
  },
  NHC: {
    label: "NHC (Utility)",
    color: "var(--primary)",
    desc: "Network utility token",
  },
};

export function MziziWalletGate({
  children,
  walletStatus,
  requiredToken,
  requiredBalance = 0,
  currentBalance = 0,
  onConnect,
  fallback,
  loading = false,
  state,
  onRetry,
  className,
}: MziziWalletGateProps) {
  const { log, motion } = useMziziHarness("wallet-gate");
  const animStyle = React.useMemo(
    () =>
      motion.prefersReduced
        ? {}
        : {
            animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both`,
          },
    [motion],
  );

  React.useEffect(() => {
    if (!state && walletStatus !== "connected")
      log.info(`wallet_blocked: status=${walletStatus}`);
  }, [state, walletStatus, log]);

  if (loading)
    return (
      <div
        data-slot="mzizi-wallet-gate"
        data-portal="https://mzizi.dev/components/mzizi-wallet-gate"
        data-loading
        role="status"
        className="h-36 animate-pulse rounded-[var(--radius-lg,14px)] bg-muted"
      />
    );

  // A check that failed lets nobody through: what it guards is not drawn.
  if (state)
    return (
      <div data-slot="mzizi-wallet-gate" className={className}>
        <SectionErrorBoundary
          section="The wallet check"
          message="This part stays closed until the check is done."
          level={3}
          state={state}
          onRetry={onRetry}
        />
      </div>
    );
  if (
    walletStatus === "connected" &&
    (!requiredToken || currentBalance >= requiredBalance)
  )
    return <SectionErrorBoundary section="This part">{children}</SectionErrorBoundary>;
  if (fallback) return <>{fallback}</>;

  const tokenInfo = requiredToken ? TOKEN_INFO[requiredToken] : null;
  const isBalanceIssue =
    walletStatus === "connected" &&
    requiredToken &&
    currentBalance < requiredBalance;

  return (
    <div
      data-slot="mzizi-wallet-gate"
      role="alert"
      aria-live="polite"
      style={animStyle}
      className={cn(
        "flex flex-col items-center gap-4 rounded-[var(--radius-lg,14px)] bg-card p-6 text-center shadow-soft",
        className,
      )}
    >
      <div className="flex size-14 items-center justify-center rounded-full bg-primary/15">
        <Wallet size={28} color="var(--primary)" />
      </div>
      <div>
        <p
          className="text-base font-semibold text-foreground"
          style={{ fontFamily: "var(--font-serif)" }}
        >
          {walletStatus === "wrong-network"
            ? "Wrong Network"
            : isBalanceIssue
              ? "Insufficient Balance"
              : walletStatus === "connecting"
                ? "Connecting Wallet..."
                : "Wallet Required"}
        </p>
        <p className="mt-1 text-sm text-muted-foreground">
          {walletStatus === "wrong-network"
            ? "Please switch to the Nyuchi Network or Polygon."
            : isBalanceIssue && tokenInfo
              ? `Requires ${requiredBalance} ${tokenInfo.label}. You have ${currentBalance}.`
              : walletStatus === "connecting"
                ? "Waiting for wallet approval..."
                : "Connect your wallet to access Web3 features."}
        </p>
        {tokenInfo && !isBalanceIssue && (
          <p className="mt-1 text-xs" style={{ color: tokenInfo.color }}>
            {tokenInfo.desc}
          </p>
        )}
      </div>
      {onConnect && walletStatus !== "connecting" && (
        <button
          onClick={onConnect}
          className="min-h-[48px] rounded-full bg-primary px-6 text-sm font-medium text-primary-foreground transition-colors hover:opacity-90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
        >
          {walletStatus === "wrong-network"
            ? "Switch Network"
            : isBalanceIssue
              ? "Get Tokens"
              : "Connect Wallet"}
        </button>
      )}
    </div>
  );
}
export type { WalletStatus, TokenType, MziziWalletGateProps };
