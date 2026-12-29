"use client";

/**
 * CopyButton (React) — copies the text of the element `target` names: a client
 * secret, an address, a command. A button that can't work without a script is
 * not shown without one, so the server renders it hidden, and it shows once
 * the page runs. What came of the press is said in words, on the page and to a
 * screen reader. Where the clipboard is refused it selects the text instead.
 *
 * To copy a value that is not on the page, use the registry's `copy-button`.
 *
 * Implements contract `app/copy-button` beside `app-copy-button.astro`, with
 * the same markup and classes.
 */
import { useEffect, useRef, useState } from "react";

import { Icon } from "@/components/ui/site-icon";
import { copyFrom } from "@/lib/app-nav";
import { cn } from "@/lib/ui-utils";
import { appButtonVariants } from "@/lib/ui-variants";

interface CopyButtonProps {
  /** The id of the element whose text, or whose value, is copied. */
  target: string;
  /** What it copies: "Copy client secret". */
  label: string;
  /** Said once it is copied. */
  copiedLabel?: string;
  /** Said when the browser refuses, after the text is selected. */
  failedLabel?: string;
  /** Draws the picture only. The label stays its name. */
  iconOnly?: boolean;
  className?: string;
}

function CopyButton({
  target,
  label,
  copiedLabel = "Copied",
  failedLabel = "Selected. Copy it with your keyboard.",
  iconOnly = false,
  className,
}: CopyButtonProps) {
  const root = useRef<HTMLSpanElement>(null);
  const clear = useRef<ReturnType<typeof setTimeout>>(undefined);
  const [said, setSaid] = useState("");

  useEffect(() => {
    if (root.current) root.current.hidden = false;
    return () => clearTimeout(clear.current);
  }, []);

  const copy = async () => {
    const ok = await copyFrom(target);
    setSaid(ok ? copiedLabel : failedLabel);
    clearTimeout(clear.current);
    clear.current = setTimeout(() => setSaid(""), 5000);
  };

  return (
    <span
      ref={root}
      data-slot="copy-button"
      data-target={target}
      data-copied={copiedLabel}
      data-failed={failedLabel}
      className={cn(
        "inline-flex items-center gap-control-between",
        className,
      )}
      hidden
    >
      <button
        type="button"
        aria-label={iconOnly ? label : undefined}
        title={iconOnly ? label : undefined}
        className={appButtonVariants({ variant: "outline", size: "sm" })}
        onClick={copy}
      >
        <Icon name="copy" className="h-4 w-4" />
        {!iconOnly && <span>{label}</span>}
      </button>
      <span
        role="status"
        data-slot="copy-said"
        className="text-body-sm text-muted-foreground"
      >
        {said}
      </span>
    </span>
  );
}

export { CopyButton, type CopyButtonProps };
