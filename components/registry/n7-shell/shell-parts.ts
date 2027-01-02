/**
 * The scripts of the app's frame: the header, the shell, the connection notice, the tabs and
 * the panels beside the page. Each
 * `setup…` finds its parts on the page by what they are called, so a page drawn by the Astro builds
 * and one drawn by the Rust builds run the same lines. Framework-free, and safe to call again after
 * a router changes the page. Every one of them only adds to a page that already works without it.
 */
import { closeOnSwipe } from "./app-nav";

// Not a mark on the page: a router that puts a saved page back would keep the mark and lose the listeners.
const ready = new WeakSet<Element>();

/** The parts of a kind that are not at work yet. */
function fresh(selector: string): HTMLElement[] {
  const found = [...document.querySelectorAll<HTMLElement>(selector)].filter(
    (part) => !ready.has(part),
  );
  for (const part of found) ready.add(part);
  return found;
}

let scrolling = false;

/** Marks every header as `data-scrolled` once the page has moved under it. */
export function setupHeaders(): void {
  const read = () => {
    for (const header of document.querySelectorAll(
      '[data-slot="mzizi-header"][data-look]',
    )) {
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
    const toggle = shell.querySelector<HTMLInputElement>(
      "[data-shell-collapse]",
    );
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
      if (
        e.metaKey ||
        e.ctrlKey ||
        e.shiftKey ||
        e.altKey ||
        !(e.target as Element).closest('a[href]:not([target="_blank"])')
      )
        return;
      if (side.matches(":popover-open")) side.hidePopover();
    });
    if (side && shell.dataset.drawer === "slide") closeOnSwipe(shell, side);
  }
  if (escaping) return;
  escaping = true;
  // WCAG 1.4.13: a tooltip can be dismissed without moving the pointer or focus. Escape hides
  // tooltips until the pointer or focus moves.
  const tips = (hidden: boolean) => {
    for (const shell of document.querySelectorAll('[data-slot="app-shell"]'))
      shell.toggleAttribute("data-tips-hidden", hidden);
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
    const line = root.querySelector<HTMLElement>(
      '[data-slot="connection-notice-line"]',
    );
    const text = root.querySelector<HTMLElement>(
      '[data-slot="connection-notice-text"]',
    );
    const close = root.querySelector<HTMLElement>(
      '[data-slot="connection-notice-close"]',
    );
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
      for (const picture of root.querySelectorAll<HTMLElement>(
        '[data-slot="connection-notice-picture"]',
      ))
        picture.hidden =
          (picture.dataset.online === "true") !== (state === "online");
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

const TAB_ROWS =
  ':is([data-slot="tab-nav"], [data-slot="profile-tab-list"], [data-slot="settings-nav"], [data-slot="tabs-list"])';
const TAB =
  '[data-slot="tab-nav-item"], [data-slot="profile-tab"], [data-slot="settings-nav-item"], [data-slot="tabs-trigger"]';
const CHOSEN = '[aria-current="page"], [aria-selected="true"]';

/** The size of a rem, in pixels: 16, and 32 where the text is at 200%. */
const rem = () =>
  Number.parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;

/**
 * How far to scroll a row for one of its tabs to stand whole and clear of the fade (1.75rem), as near
 * the middle as leaves a name partly in view at each side that holds more, so that one can see there is
 * more. `missed` counts the sides where no name does.
 */
function place(
  row: Element,
  tab: Element | null,
): { by: number; missed: number } {
  const box = row.getBoundingClientRect();
  const pad = getComputedStyle(row);
  const all = [...row.querySelectorAll(TAB)].map((one) =>
    one.getBoundingClientRect(),
  );
  const first =
    Math.min(...all.map((one) => one.left)) -
    (Number.parseFloat(pad.paddingLeft) || 0) -
    box.left;
  const last =
    Math.max(...all.map((one) => one.right)) +
    (Number.parseFloat(pad.paddingRight) || 0) -
    box.right;
  if (last - first < 0.5) return { by: 0, missed: 0 };
  const inset = tab
    ? Number.parseFloat(getComputedStyle(tab).paddingLeft) || 0
    : 0;
  const fade = 1.75 * rem();
  const at = tab?.getBoundingClientRect();
  // Never a few pixels short of an end: they would hold nothing worth a fade.
  const near = Math.min(Math.max(8, (last - first) * 0.03), (last - first) / 2);
  const keep = (by: number) =>
    by > last - near ? last : by < first + near ? first : by;
  const middle = keep(
    at ? at.left + at.width / 2 - (box.left + box.width / 2) : first,
  );
  // All but fits: a little less room in each tab, or a little more, is better than a fade over nothing.
  if (last - first < 4) return { by: middle, missed: 1 };
  let best = { by: middle, missed: 3 };
  for (let step = 0; step <= box.width / 2; step += 4) {
    for (const by of at
      ? [keep(middle - step), keep(middle + step)]
      : [middle]) {
      const left = box.left + by;
      const right = box.right + by;
      const more = { left: by > first + 1, right: by < last - 1 };
      if (
        at &&
        step > 0 &&
        (at.left < left + (more.left ? fade : 0) ||
          at.right > right - (more.right ? fade : 0))
      )
        continue;
      // A name shows that it goes on when three quarters of the fade lie over it and it ends under the fade or past it.
      const cut = (edge: number, side: 1 | -1) =>
        all.some((one) => {
          const [near, far] =
            side === 1
              ? [one.left + inset, one.right - inset]
              : [-one.right + inset, -one.left - inset];
          return (
            near < edge * side - fade * 0.75 && far > edge * side - fade * 0.25
          );
        });
      const missed =
        Number(more.left && !cut(left, -1)) +
        Number(more.right && !cut(right, 1));
      if (missed < best.missed) best = { by, missed };
      if (missed === 0) return best;
    }
  }
  return best;
}

/** Brings one tab into view in its row. Only the row moves, never the page. */
function bring(row: Element, tab: Element | null): void {
  row.scrollLeft += place(row, tab).by;
}

/** The width and the text size a row was last made ready for. */
const fitted = new WeakMap<Element, string>();

function fit(row: HTMLElement, again = false): void {
  const now = `${row.clientWidth} ${rem()}`;
  if (!again && fitted.get(row) === now) return;
  fitted.set(row, now);
  // The page's own text size counts too: the stylesheet can only ask for the device's.
  row.dataset.row = rem() < 28 ? "scroll" : "wrap";
  const chosen = row.querySelector(CHOSEN);
  // A row may end between two names. A little more or less room in each tab then puts a name there, or makes them all fit.
  let best = { room: 0, missed: 3 };
  for (const room of [0, 1, -1, 2, -2, 3, -3, 4, -4, 5, -5, 6, 7, 8]) {
    if (best.missed === 0) break;
    row.style.setProperty("--tab-room", `${room}px`);
    const { missed } = place(row, chosen);
    if (missed < best.missed) best = { room, missed };
  }
  // Beside a very long name no other can be partly in view, so the row wraps and shows them all.
  if (best.missed > 0) row.dataset.row = "wrap";
  if (best.room && best.missed === 0)
    row.style.setProperty("--tab-room", `${best.room}px`);
  else row.style.removeProperty("--tab-room");
  bring(row, chosen);
}

let lettering = false;

/**
 * Lets a row of tabs that is longer than its place scroll, with the chosen one in view: the views of a
 * page, the tabs of Profile and Settings, and the sections of Settings on a phone. A tab that gets the
 * focus from the keyboard moves whole into view. Where the text is at 175% or more, the row wraps.
 */
export function setupTabRows(): void {
  for (const row of fresh(TAB_ROWS)) {
    fit(row);
    if (typeof ResizeObserver !== "undefined")
      new ResizeObserver(() => fit(row)).observe(row);
    row.addEventListener("focusin", (e) => {
      const tab = (e.target as Element).closest(TAB);
      // Not on a press: the tab would move from under the finger.
      if (tab?.matches(":focus-visible")) bring(row, tab);
    });
  }
  if (lettering) return;
  lettering = true;
  // The letters may be wider or narrower once their own font is here.
  document.fonts?.addEventListener("loadingdone", () => {
    for (const row of document.querySelectorAll<HTMLElement>(TAB_ROWS))
      fit(row, true);
  });
}

const off = (tab: Element) => tab.getAttribute("aria-disabled") === "true";

/**
 * Shows a tab's panel without asking the server for the page again, and moves between tabs with the
 * arrows, Home and End. The address follows, so a reload and a shared link show the same tab.
 */
export function setupTabs(): void {
  setupTabRows();
  for (const root of fresh('[data-slot="tabs"][data-link]')) {
    const list = root.querySelector<HTMLElement>('[role="tablist"]');
    if (!list) continue;
    const tabs = [...list.querySelectorAll<HTMLElement>('[role="tab"]')];
    const panel = (tab: HTMLElement) =>
      document.getElementById(tab.getAttribute("aria-controls") ?? "");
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
      bring(list, chosen);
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
    for (const tab of tabs)
      tab.tabIndex = tab.getAttribute("aria-selected") === "true" ? 0 : -1;
    list.addEventListener("click", (e) => {
      const tab = (e.target as Element).closest<HTMLElement>('[role="tab"]');
      if (
        !tab ||
        e.metaKey ||
        e.ctrlKey ||
        e.shiftKey ||
        e.altKey ||
        off(tab) ||
        !here(tab)
      )
        return;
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
        {
          vertical: list.getAttribute("aria-orientation") === "vertical",
          rtl: getComputedStyle(list).direction === "rtl",
        },
      );
      if (to === undefined) return;
      e.preventDefault();
      const next = tabs[to]!;
      next.focus();
      if (here(next)) show(next);
    });
  }
}

/**
 * The panels beside the page: what an open one covers on a phone, Escape, a press beside it, the button
 * that makes it wider, and the way back to what opened it.
 */
export function setupSidePanels(): void {
  for (const panel of fresh('[data-slot="mzizi-side-panel"]')) {
    // Gone from the page (a view transition): stop listening.
    const heard = new AbortController();
    const { signal } = heard;
    // The stylesheet decides when it is a sheet: it is then as wide as the page.
    const isSheet = () => panel.offsetWidth >= document.documentElement.clientWidth;
    const isOpen = () => panel.matches(":popover-open");
    // A sheet covers the page, so what is under it can't be reached by a key or a screen
    // reader until it closes. What opens over the page (a notice, a menu, a dialog) still can,
    // however deep in the page it is.
    const over = '[popover], dialog, [aria-live], [role="dialog"], [role="alertdialog"], [role="menu"], [role="listbox"], [role="status"], [role="alert"]';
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
      for (let at: HTMLElement = panel; at.parentElement && at !== document.body; at = at.parentElement) {
        for (const beside of at.parentElement.children) if (beside !== at) hide(beside);
      }
      gone.observe(document.documentElement, { childList: true, subtree: true });
    };
    let opener: Element | null = null;
    panel.addEventListener("beforetoggle", (e) => {
      if ((e as ToggleEvent).newState === "open") opener = document.activeElement;
      else {
        const covered = under.length > 0;
        uncover();
        // A press beside a sheet takes the focus to nothing, so that counts as well.
        const at = document.activeElement;
        if ((panel.contains(at) || (covered && at === document.body)) && opener instanceof HTMLElement) opener.focus();
      }
    });
    panel.addEventListener("toggle", () => {
      cover();
      if (isOpen() && isSheet()) panel.querySelector<HTMLElement>('[data-slot="side-panel-close"]')?.focus();
    });
    window.addEventListener("resize", cover, { signal });
    const wide = panel.querySelector<HTMLButtonElement>('[data-slot="side-panel-wide"]');
    if (wide) {
      wide.hidden = false;
      wide.addEventListener("click", () => {
        wide.setAttribute("aria-pressed", String(panel.toggleAttribute("data-wide")));
      });
    }
    document.addEventListener("keydown", (e) => {
      if (!panel.isConnected) return heard.abort();
      if (e.key !== "Escape" || e.defaultPrevented || e.isComposing || !isOpen()) return;
      // Escape empties a search box first.
      if (e.target instanceof HTMLInputElement && e.target.type === "search" && e.target.value) return;
      // Something opened over it (a menu, a dialog) closes first.
      if (document.querySelector("[popover=auto]:popover-open") || document.querySelector("dialog[open]")) return;
      if (isSheet() || panel.contains(document.activeElement)) panel.hidePopover();
    }, { signal });
    // A press outside the sheet closes it, and its click goes no further. One in something
    // that opened over the page (a notice, a list, a dialog) is left alone.
    document.addEventListener(
      "click",
      (e) => {
        if (!panel.isConnected) return heard.abort();
        if (!isOpen() || !isSheet() || panel.contains(e.target as Node)) return;
        if ((e.target as Element).closest(over)) return;
        e.preventDefault();
        e.stopPropagation();
        panel.hidePopover();
      },
      { capture: true, signal },
    );
  }
}
