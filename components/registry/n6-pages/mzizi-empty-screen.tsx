"use client";
import * as React from "react";
import { cn } from "@/lib/utils";
import { useMziziHarness } from "@/lib/harness";
import { LayoutDashboard } from "@/lib/icons";

interface MziziEmptyScreenProps {
  title?: string;
  description?: string;
  icon?: React.ReactNode;
  action?: { label: string; onClick: () => void };
  className?: string;
}

export function MziziEmptyScreen({
  title = "Nothing here yet",
  description = "Content will appear here once it is available.",
  icon,
  action,
  className,
}: MziziEmptyScreenProps) {
  const { motion } = useMziziHarness("empty-screen");
  const animStyle = React.useMemo(
    () =>
      motion.prefersReduced
        ? {}
        : {
            animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both`,
          },
    [motion],
  );

  return (
    <div
      data-slot="mzizi-empty-screen"
      data-portal="https://mzizi.dev/components/mzizi-empty-screen"
      role="status"
      style={animStyle}
      className={cn(
        "flex flex-col items-center justify-center px-6 py-16 text-center",
        className,
      )}
    >
      <div className="flex size-16 items-center justify-center rounded-full bg-muted">
        {icon || (
          <LayoutDashboard size={32} color="var(--color-muted-foreground)" />
        )}
      </div>
      <h2 className="mt-4 text-lg font-semibold text-foreground">{title}</h2>
      <p className="mt-1 max-w-sm text-sm text-muted-foreground">
        {description}
      </p>
      {action && (
        <button
          onClick={action.onClick}
          className="mt-6 min-h-[48px] rounded-full bg-primary px-6 text-sm font-medium text-white transition-colors hover:opacity-90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--color-primary,#00B0FF)]"
        >
          {action.label}
        </button>
      )}
    </div>
  );
}

export type { MziziEmptyScreenProps };
