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
 * It carries no class: the look is in `styles/pattern/mzizi-workspace.css`,
 * which an app loads once.
 *
 * Implements contract `app/copy-button` beside `mzizi-copy-button.astro`, with
 * the same markup.
 */
import { useEffect, useRef, useState } from "react";

import { Icon } from "@/components/ui/site-icon";
import { copyFrom } from "@/lib/app-nav";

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
}

function CopyButton({
  target,
  label,
  copiedLabel = "Copied",
  failedLabel = "Selected. Copy it with your keyboard.",
  iconOnly = false,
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
      data-slot="mzizi-copy-button"
      data-target={target}
      data-copied={copiedLabel}
      data-failed={failedLabel}
      hidden
    >
      <button
        type="button"
        aria-label={iconOnly ? label : undefined}
        title={iconOnly ? label : undefined}
        data-slot="copy-button-press"
        onClick={copy}
      >
        <Icon name="copy" />
        {!iconOnly && <span>{label}</span>}
      </button>
      <span role="status" data-slot="copy-said">
        {said}
      </span>
    </span>
  );
}

export { CopyButton, type CopyButtonProps };
