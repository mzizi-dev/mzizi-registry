"use client";

/**
 * The tab and the open section of a Profile or Settings page, kept in the
 * address: every tab can be linked to, and Back returns to the one before.
 * Tabs change without asking the server for the page again.
 *
 * It works with any router or none. Where the app has one that tells a page its
 * query, such as Next.js, pass that: `useTabAddress(tabs, useSearchParams())`.
 * Without it the hook reads the browser's own address, and the server draws the
 * first tab.
 */

import { useCallback, useRef, useSyncExternalStore } from "react";

/** A page moved its own address, which a browser tells nobody about. */
const MOVED = "mzizi:address";

const listen = (hear: () => void) => {
  addEventListener("popstate", hear);
  addEventListener(MOVED, hear);
  return () => {
    removeEventListener("popstate", hear);
    removeEventListener(MOVED, hear);
  };
};

/** Where the page is, and the presses that move it. */
export interface TabAddress<T extends string> {
  tab: T;
  /** The open section, or null. */
  section: string | null;
  openTab: (id: string) => void;
  openSection: (id: string) => void;
  /** Closes the section: Back where it was opened here, in place elsewhere. */
  closeSection: () => void;
}

/**
 * The tab and the section the address names, out of these tabs. `query` is what
 * the app's router says the query is now.
 */
export function useTabAddress<T extends string>(
  tabs: readonly { id: T }[],
  query?: { get(name: string): string | null } | null,
): TabAddress<T> {
  const search = useSyncExternalStore(
    listen,
    () => location.search,
    () => "",
  );
  const params = query ?? new URLSearchParams(search);
  const first = tabs[0].id;
  const asked = params.get("tab");
  const tab = tabs.find((t) => t.id === asked)?.id ?? first;
  const section = params.get("section");
  // Whether this page put the open section in the history: then Back closes it.
  const openedHere = useRef(false);

  const go = useCallback(
    (how: "push" | "replace", nextTab: string, nextSection?: string) => {
      const next = new URLSearchParams();
      if (nextTab !== first) next.set("tab", nextTab);
      if (nextSection) next.set("section", nextSection);
      const text = next.toString();
      const to = text ? `${location.pathname}?${text}` : location.pathname;
      if (how === "push") history.pushState(null, "", to);
      else history.replaceState(null, "", to);
      dispatchEvent(new Event(MOVED));
    },
    [first],
  );

  return {
    tab,
    section,
    openTab: (id) => {
      if (id === tab && !section) return;
      openedHere.current = false;
      go("push", id);
    },
    openSection: (id) => {
      openedHere.current = true;
      go("push", tab, id);
    },
    closeSection: () => {
      if (openedHere.current) {
        openedHere.current = false;
        history.back();
      } else {
        go("replace", tab);
      }
    },
  };
}
