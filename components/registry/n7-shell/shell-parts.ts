/**
 * The scripts of the app's frame: the header, the shell, the connection notice and the tabs. Each
 * `setup…` finds its parts on the page by what they are called, so a page drawn by the Astro builds
 * and one drawn by the Rust builds run the same lines. Framework-free, and safe to call again after
 * a router changes the page. Every one of them only adds to a page that already works without it.
 */
import { closeOnSwipe } from "./app-nav";

// Not a mark on the page: a router that puts a saved page back would keep the mark and lose the listeners.
const ready = new WeakSet<Element>();

/** The parts of a kind that are not at work yet. */
function fresh(selector: string): HTMLElement[] {
  const found = [...document.querySelectorAll<HTMLElement>(selector)].filter((part) => !ready.has(part));
  for (const part of found) ready.add(part);
  return found;
}

let scrolling = false;

/** Marks every header as `data-scrolled` once the page has moved under it. */
export function setupHeaders(): void {
  const read = () => {
    for (const header of document.querySelectorAll('[data-slot="mzizi-header"][data-look]')) {
      header.toggleAttribute("data-scrolled", window.scrollY > 7);
    }
  };
  read();
  if (scrolling) return;
  scrolling = true;
  window.addEventListener("scroll", read, { passive: true });
}

let escaping = false;

/**
 * Keeps the choice to collapse in the cookie that the shell names in `data-persist`, closes the
 * drawer when a place in it is chosen or it is swiped away, and lets Escape hide a tooltip.
 */
export function setupShells(): void {
  for (const shell of fresh('[data-slot="app-shell"]')) {
    const toggle = shell.querySelector<HTMLInputElement>("[data-shell-collapse]");
    const cookie = shell.dataset.persist;
    if (toggle && cookie && /^[\w-]+$/.test(cookie)) {
      toggle.addEventListener("change", () => {
        const secure = window.location.protocol === "https:" ? "; Secure" : "";
        document.cookie = `${cookie}=${toggle.checked ? "collapsed" : "expanded"}; Path=/; Max-Age=31536000; SameSite=Lax${secure}`;
      });
    }
    // A place chosen in the drawer closes it, also where the app changes the page itself.
    const side = shell.querySelector<HTMLElement>('[data-slot="app-sidebar"]');
    side?.addEventListener("click", (e) => {
      if (e.metaKey || e.ctrlKey || e.shiftKey || e.altKey || !(e.target as Element).closest('a[href]:not([target="_blank"])')) return;
      if (side.matches(":popover-open")) side.hidePopover();
    });
    if (side && shell.dataset.drawer === "slide") closeOnSwipe(shell, side);
  }
  if (escaping) return;
  escaping = true;
  // WCAG 1.4.13: a tooltip can be dismissed without moving the pointer or focus. Escape hides
  // tooltips until the pointer or focus moves.
  const tips = (hidden: boolean) => {
    for (const shell of document.querySelectorAll('[data-slot="app-shell"]')) shell.toggleAttribute("data-tips-hidden", hidden);
  };
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") tips(true);
  });
  document.addEventListener("pointerover", () => tips(false));
  document.addEventListener("focusin", () => tips(false));
}

/** Says when the device loses its connection and when it is back, where the notice has words for it. */
export function setupConnectionNotices(): void {
  for (const root of fresh('[data-slot="connection-notice"]')) {
    const line = root.querySelector<HTMLElement>('[data-slot="connection-notice-line"]');
    const text = root.querySelector<HTMLElement>('[data-slot="connection-notice-text"]');
    const close = root.querySelector<HTMLElement>('[data-slot="connection-notice-close"]');
    if (!line || !text || !close) continue;
    close.hidden = false;
    close.addEventListener("click", () => (line.hidden = true));
    const { offline, online } = root.dataset;
    if (offline === undefined || online === undefined) continue;

    let clear: ReturnType<typeof setTimeout> | undefined;
    const say = (state: string, words: string) => {
      clearTimeout(clear);
      root.dataset.state = state;
      text.textContent = words;
      for (const picture of root.querySelectorAll<HTMLElement>('[data-slot="connection-notice-picture"]'))
        picture.hidden = (picture.dataset.online === "true") !== (state === "online");
      line.hidden = false;
    };
    const drop = () => say("offline", offline);
    const back = () => {
      if (root.dataset.state !== "offline") return;
      say("online", online);
      clear = setTimeout(() => (line.hidden = true), 5000);
    };
    window.addEventListener("offline", drop);
    window.addEventListener("online", back);
    if (!navigator.onLine) drop();
  }
}

/**
 * Where a key moves to among tabs, as the place of one in `off` (true for a tab that is off), or
 * `undefined` where the key means nothing here. The same answers as `mzizi_core::navigation::tabs`.
 */
export function nextTab(
  off: readonly boolean[],
  at: number,
  key: string,
  { vertical = false, rtl = false }: { vertical?: boolean; rtl?: boolean } = {},
): number | undefined {
  const on = off.flatMap((no, i) => (no ? [] : [i]));
  if (on.length === 0) return undefined;
  const forward = vertical ? "ArrowDown" : rtl ? "ArrowLeft" : "ArrowRight";
  const back = vertical ? "ArrowUp" : rtl ? "ArrowRight" : "ArrowLeft";
  if (key === "Home") return on[0];
  if (key === "End") return on.at(-1);
  if (key === forward) return on.find((i) => i > at) ?? on[0];
  if (key === back) return on.findLast((i) => i < at) ?? on.at(-1);
  return undefined;
}

const off = (tab: Element) => tab.getAttribute("aria-disabled") === "true";

/**
 * Shows a tab's panel without asking the server for the page again, and moves between tabs with the
 * arrows, Home and End. The address follows, so a reload and a shared link show the same tab.
 */
export function setupTabs(): void {
  for (const root of fresh('[data-slot="tabs"][data-link]')) {
    const list = root.querySelector<HTMLElement>('[role="tablist"]');
    if (!list) continue;
    const tabs = [...list.querySelectorAll<HTMLElement>('[role="tab"]')];
    const panel = (tab: HTMLElement) => document.getElementById(tab.getAttribute("aria-controls") ?? "");
    // A panel the server left out is the server's to send, so that link stays a link.
    const here = (tab: HTMLElement) => panel(tab) !== null;
    const show = (chosen: HTMLElement) => {
      for (const tab of tabs) {
        const on = tab === chosen;
        tab.setAttribute("aria-selected", String(on));
        tab.dataset.state = on ? "active" : "inactive";
        tab.tabIndex = on ? 0 : -1;
        const its = panel(tab);
        if (its) its.hidden = !on;
      }
      // Only this row's part of the address: the rest may have changed since the page was drawn.
      const href = (chosen as HTMLAnchorElement).href;
      const param = root.dataset.link;
      if (!href || !param) return;
      const from = new URL(href);
      const to = new URL(location.href);
      to.searchParams.set(param, from.searchParams.get(param) ?? "");
      to.hash = from.hash;
      history.replaceState(history.state, "", to);
    };
    for (const tab of tabs) tab.tabIndex = tab.getAttribute("aria-selected") === "true" ? 0 : -1;
    list.addEventListener("click", (e) => {
      const tab = (e.target as Element).closest<HTMLElement>('[role="tab"]');
      if (!tab || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey || off(tab) || !here(tab)) return;
      e.preventDefault();
      show(tab);
    });
    list.addEventListener("keydown", (e) => {
      const at = tabs.indexOf(e.target as HTMLElement);
      if (at < 0 || e.metaKey || e.ctrlKey || e.altKey) return;
      // A link answers Enter by itself, and a tab answers Space too.
      if (e.key === " ") {
        e.preventDefault();
        tabs[at]!.click();
        return;
      }
      const to = nextTab(
        tabs.map((tab) => off(tab)),
        at,
        e.key,
        { vertical: list.getAttribute("aria-orientation") === "vertical", rtl: getComputedStyle(list).direction === "rtl" },
      );
      if (to === undefined) return;
      e.preventDefault();
      const next = tabs[to]!;
      next.focus();
      if (here(next)) show(next);
    });
  }
}
