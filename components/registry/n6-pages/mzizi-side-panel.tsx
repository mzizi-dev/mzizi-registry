"use client";

/**
 * SidePanel (React) — more about what is on the page, beside it on a desktop
 * and as a sheet over its lower part on a phone: a chat's context, a task, an
 * open file. Any button opens it with `popoverTarget`. On a desktop the page
 * beside it stays in use, so only its own button or Escape closes it. On a
 * phone a press outside closes it as well.
 *
 * It is in the browser's top layer, over everything that is not: what must show
 * over it (a dialog, a menu, a notice) is a `<dialog>` or a popover too. The page
 * makes room for it where its main part has `data-slot="app-main"`.
 *
 * It carries no class: the look is in `styles/pattern/mzizi-workspace.css`,
 * which an app loads once.
 *
 * Implements contract `app/side-panel` beside `mzizi-side-panel.astro`, with
 * the same markup.
 */
import { useEffect, useRef, type ReactNode } from "react";

import { Icon } from "@/components/ui/site-icon";

interface SidePanelProps {
  /** Unique on the page and with no space: a button opens the panel with `popoverTarget`. */
  id: string;
  title: string;
  /** Names the button that closes it, in the reader's language. */
  closeLabel?: string;
  children?: ReactNode;
  /** Actions that stay in view under what scrolls. */
  foot?: ReactNode;
}

function SidePanel({
  id,
  title,
  closeLabel = "Close",
  children,
  foot,
}: SidePanelProps) {
  const ref = useRef<HTMLElement>(null);

  useEffect(() => {
    const panel = ref.current;
    if (!panel) return;
    const heard = new AbortController();
    const { signal } = heard;
    // The stylesheet decides when it is a sheet: it is then as wide as the page.
    const isSheet = () =>
      panel.offsetWidth >= document.documentElement.clientWidth;
    const isOpen = () => panel.matches(":popover-open");
    let opener: Element | null = null;
    panel.addEventListener(
      "beforetoggle",
      (e) => {
        if ((e as ToggleEvent).newState === "open")
          opener = document.activeElement;
        else if (
          panel.contains(document.activeElement) &&
          opener instanceof HTMLElement
        )
          opener.focus();
      },
      { signal },
    );
    panel.addEventListener(
      "toggle",
      () => {
        if (isOpen() && isSheet())
          panel
            .querySelector<HTMLElement>('[data-slot="side-panel-close"]')
            ?.focus();
      },
      { signal },
    );
    document.addEventListener(
      "keydown",
      (e) => {
        if (
          e.key !== "Escape" ||
          e.defaultPrevented ||
          e.isComposing ||
          !isOpen()
        )
          return;
        // Escape empties a search box first.
        if (
          e.target instanceof HTMLInputElement &&
          e.target.type === "search" &&
          e.target.value
        )
          return;
        // Something opened over it (a menu, a dialog) closes first.
        if (
          document.querySelector("[popover=auto]:popover-open") ||
          document.querySelector("dialog[open]")
        )
          return;
        if (isSheet() || panel.contains(document.activeElement))
          panel.hidePopover();
      },
      { signal },
    );
    // A press outside the sheet closes it, and its click goes no further. One in something
    // that opened over the page (a notice, a list, a dialog) is left alone.
    document.addEventListener(
      "click",
      (e) => {
        if (!isOpen() || !isSheet() || panel.contains(e.target as Node)) return;
        if (
          (e.target as Element).closest(
            '[popover], dialog, [aria-live], [role="dialog"], [role="alertdialog"], [role="menu"], [role="listbox"], [role="status"], [role="alert"]',
          )
        )
          return;
        e.preventDefault();
        e.stopPropagation();
        panel.hidePopover();
      },
      { capture: true, signal },
    );
    return () => heard.abort();
  }, []);

  return (
    <aside
      ref={ref}
      id={id}
      popover="manual"
      aria-labelledby={`${id}-title`}
      data-slot="mzizi-side-panel"
    >
      <div data-slot="side-panel-head">
        <h2 id={`${id}-title`} data-slot="side-panel-title">
          {title}
        </h2>
        <button
          type="button"
          popoverTarget={id}
          popoverTargetAction="hide"
          aria-label={closeLabel}
          data-slot="side-panel-close"
        >
          <Icon name="close" />
        </button>
      </div>
      <div data-slot="side-panel-body">{children}</div>
      {foot != null && foot !== false && (
        <div data-slot="side-panel-foot">{foot}</div>
      )}
    </aside>
  );
}

export { SidePanel, type SidePanelProps };
