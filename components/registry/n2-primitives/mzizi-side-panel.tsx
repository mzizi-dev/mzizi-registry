"use client";

/**
 * SidePanel (React) — more about what is on the page, beside it on a desktop
 * and as a sheet over its lower part on a phone: a chat's context, a task, an
 * open file. Any button opens it with `popoverTarget`. On a desktop the page
 * beside it stays in use, so only its own button or Escape closes it. On a
 * phone a press outside closes it as well, and the page under it can't be
 * reached until it closes.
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
import { useEffect, useRef, useState, type ReactNode } from "react";

import { Icon } from "@/components/ui/site-icon";
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary";

interface SidePanelProps {
  /** Unique on the page and with no space: a button opens the panel with `popoverTarget`. */
  id: string;
  title: string;
  /** Names the button that closes it, in the reader's language. */
  closeLabel?: string;
  /** Draws a button that makes the panel wider on a desktop, and names it, in the reader's language. */
  wideLabel?: string;
  children?: ReactNode;
  /** Actions that stay in view under what scrolls. */
  foot?: ReactNode;
}

function SidePanel({
  id,
  title,
  closeLabel = "Close",
  wideLabel,
  children,
  foot,
}: SidePanelProps) {
  const ref = useRef<HTMLElement>(null);
  // The button that widens it needs a script, so it shows once there is one.
  const [ready, setReady] = useState(false);
  const [wide, setWide] = useState(false);
  useEffect(() => setReady(true), []);

  useEffect(() => {
    const panel = ref.current;
    if (!panel) return;
    const heard = new AbortController();
    const { signal } = heard;
    // The stylesheet decides when it is a sheet: it is then as wide as the page.
    const isSheet = () =>
      panel.offsetWidth >= document.documentElement.clientWidth;
    const isOpen = () => panel.matches(":popover-open");
    // A sheet covers the page, so what is under it can't be reached by a key or a screen
    // reader until it closes. What opens over the page (a notice, a menu, a dialog) still can,
    // however deep in the page it is.
    const over =
      '[popover], dialog, [aria-live], [role="dialog"], [role="alertdialog"], [role="menu"], [role="listbox"], [role="status"], [role="alert"]';
    const under: HTMLElement[] = [];
    const hide = (el: Element) => {
      if (!(el instanceof HTMLElement) || el.inert || el.matches(over)) return;
      if (el.querySelector(over)) {
        for (const child of el.children) hide(child);
        return;
      }
      el.inert = true;
      under.push(el);
    };
    // Taken off the page while open, it never says that it closed.
    const gone = new MutationObserver(() => {
      if (!panel.isConnected) uncover();
    });
    const uncover = () => {
      gone.disconnect();
      for (const el of under.splice(0)) el.inert = false;
    };
    const cover = () => {
      const sheet = isOpen() && isSheet();
      if (sheet === under.length > 0) return;
      uncover();
      if (!sheet) return;
      for (
        let at: HTMLElement = panel;
        at.parentElement && at !== document.body;
        at = at.parentElement
      ) {
        for (const beside of at.parentElement.children)
          if (beside !== at) hide(beside);
      }
      gone.observe(document.documentElement, {
        childList: true,
        subtree: true,
      });
    };
    let opener: Element | null = null;
    panel.addEventListener(
      "beforetoggle",
      (e) => {
        if ((e as ToggleEvent).newState === "open")
          opener = document.activeElement;
        else {
          const covered = under.length > 0;
          uncover();
          // A press beside a sheet takes the focus to nothing, so that counts as well.
          const at = document.activeElement;
          if (
            (panel.contains(at) || (covered && at === document.body)) &&
            opener instanceof HTMLElement
          )
            opener.focus();
        }
      },
      { signal },
    );
    panel.addEventListener(
      "toggle",
      () => {
        cover();
        if (isOpen() && isSheet())
          panel
            .querySelector<HTMLElement>('[data-slot="side-panel-close"]')
            ?.focus();
      },
      { signal },
    );
    window.addEventListener("resize", cover, { signal });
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
        if ((e.target as Element).closest(over)) return;
        e.preventDefault();
        e.stopPropagation();
        panel.hidePopover();
      },
      { capture: true, signal },
    );
    return () => {
      heard.abort();
      uncover();
    };
  }, []);

  return (
    <aside
      ref={ref}
      id={id}
      popover="manual"
      data-wide={wide ? "" : undefined}
      aria-labelledby={`${id}-title`}
      data-slot="mzizi-side-panel"
    >
      <div data-slot="side-panel-head">
        <h2 id={`${id}-title`} data-slot="side-panel-title">
          {title}
        </h2>
        {wideLabel && (
          <button
            type="button"
            hidden={!ready}
            aria-pressed={wide}
            aria-label={wideLabel}
            data-slot="side-panel-wide"
            onClick={() => setWide(!wide)}
          >
            <Icon name="maximize" />
          </button>
        )}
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
      {/* The title and the way out are beside what can fail, so a reader can always leave. */}
      <div data-slot="side-panel-body">
        <SectionErrorBoundary section={title} look="plain" level={3}>
          {children}
        </SectionErrorBoundary>
      </div>
      {foot != null && foot !== false && (
        <div data-slot="side-panel-foot">
          <SectionErrorBoundary section="Actions" size="inline">
            {foot}
          </SectionErrorBoundary>
        </div>
      )}
    </aside>
  );
}

export { SidePanel, type SidePanelProps };
