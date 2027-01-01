/**
 * Navigation data for the app shell's sidebar and command palette, and the
 * pure helpers behind them. Data-driven on purpose: an app registers a
 * section as one object, and the shell groups, nests and orders it.
 */
import type { IconName } from "./site-icons";

export type { IconName };

export interface NavItem {
  href: string;
  label: string;
  /**
   * One line about the item. Never printed in the sidebar: it is the
   * item's tooltip and accessible description (`aria-describedby`), and a
   * search term in the command palette.
   */
  description?: string;
  /** Kept as an alias of `description` for 0.3 callers. */
  summary?: string;
  icon?: IconName;
  /** A short tag after the label, e.g. "New" or "Beta". */
  badge?: string;
  /** How many wait behind it, such as unread messages. 0 draws nothing. */
  count?: number;
  /** The count in words, for a screen reader: "3 unread". */
  countLabel?: string;
  /**
   * Why the person can't open it, in a few words: "Ask the family owner". The
   * row says so, is not a link and carries no address; the command palette
   * leaves it out. The server still has to refuse the page.
   */
  locked?: string;
  /** Nested items, shown under a disclosure with a chevron. */
  children?: NavItem[];
  /**
   * When an item with children is a page itself, it is listed first under
   * its disclosure with this label (default "Overview").
   */
  overviewLabel?: string;
  /**
   * Current only on its own page, not on the pages below it: for a home such
   * as `/dashboard`, when a page like `/dashboard/settings` is not listed.
   */
  exact?: boolean;
}

export interface NavGroup {
  /** A quiet section label above the items; omit for the first group. */
  label?: string;
  items: NavItem[];
}

/** A flat registration, as an app keeps it: one line per section. */
export interface NavEntry extends Omit<NavItem, "children"> {
  /** The group label this entry sits under (e.g. "Content"). */
  group?: string;
  /** The `href` of the entry this one nests under. */
  parent?: string;
}

/**
 * True when `path` is `href` or, unless `exact`, below it. Query strings are
 * ignored. A link to a part of a page (`#who`, `/#who`) is never a page.
 */
export function isCurrentHref(
  path: string,
  href: string,
  exact = false,
): boolean {
  if (href.includes("#")) return false;
  // Trailing slashes are trimmed with a scan, not `/\/+$/`, which backtracks
  // quadratically on a long run of slashes that does not end the string.
  const clean = (p: string) => {
    if (p.length <= 1) return p;
    let end = p.length;
    while (end > 0 && p.charCodeAt(end - 1) === 47) end--;
    return p.slice(0, end);
  };
  const p = clean(path.split(/[?#]/)[0] ?? "");
  const h = clean(href.split(/[?#]/)[0] ?? "");
  return p === h || (!exact && h !== "" && h !== "/" && p.startsWith(`${h}/`));
}

/**
 * The single best match for `path` among every href in the tree: the
 * longest href that is current. So `/dashboard` is not also current on
 * `/dashboard/people` when both are listed.
 */
export function currentHref(path: string, groups: NavGroup[]): string | null {
  let best: string | null = null;
  const visit = (items: NavItem[]) => {
    for (const item of items) {
      if (item.locked) continue;
      if (
        isCurrentHref(path, item.href, item.exact) &&
        (best === null || item.href.length > best.length)
      ) {
        best = item.href;
      }
      if (item.children) visit(item.children);
    }
  };
  for (const g of groups) visit(g.items);
  return best;
}

/**
 * Which of a page's own views `url` shows: the href with the same path whose
 * query is in the address, the one with the most of it when several are. So
 * `/me` is not also current on `/me?tab=apps` when both are listed.
 */
export function currentView(url: URL, hrefs: readonly string[]): string | null {
  let best: string | null = null;
  let most = -1;
  for (const href of hrefs) {
    if (href.includes("#")) continue;
    const to = new URL(href, url);
    const query = [...to.searchParams];
    if (
      to.origin !== url.origin ||
      !isCurrentHref(url.pathname, to.pathname, true)
    )
      continue;
    if (!query.every(([k, v]) => url.searchParams.getAll(k).includes(v)))
      continue;
    if (query.length > most) {
      best = href;
      most = query.length;
    }
  }
  return best;
}

/** Whether `item` or any of its descendants is the current href. */
export function containsHref(item: NavItem, href: string | null): boolean {
  if (href === null) return false;
  return (
    item.href === href ||
    (item.children ?? []).some((c) => containsHref(c, href))
  );
}

/**
 * Turn flat registrations into ordered groups with nesting. Groups appear
 * in `order` (labels not listed follow in first-seen order; entries with no
 * group go first, unlabelled). Children attach to the entry whose `href`
 * equals their `parent`; an unknown parent leaves the entry at top level,
 * so a registration never disappears.
 */
export function groupNav(
  entries: readonly NavEntry[],
  order: readonly string[] = [],
): NavGroup[] {
  const byHref = new Map<string, NavItem>();
  const top: { entry: NavEntry; item: NavItem }[] = [];
  for (const entry of entries) {
    const { group: _group, parent: _parent, ...rest } = entry;
    const item: NavItem = { ...rest };
    byHref.set(entry.href, item);
    top.push({ entry, item });
  }
  const roots: { entry: NavEntry; item: NavItem }[] = [];
  for (const t of top) {
    const parent = t.entry.parent ? byHref.get(t.entry.parent) : undefined;
    if (parent && parent !== t.item) {
      parent.children = [...(parent.children ?? []), t.item];
    } else {
      roots.push(t);
    }
  }
  const labels: string[] = [];
  for (const r of roots) {
    const g = r.entry.group ?? "";
    if (g !== "" && !labels.includes(g)) labels.push(g);
  }
  const ordered = [
    ...order.filter((l) => labels.includes(l)),
    ...labels.filter((l) => !order.includes(l)),
  ];
  const groups: NavGroup[] = [];
  const ungrouped = roots.filter((r) => !r.entry.group).map((r) => r.item);
  if (ungrouped.length > 0) groups.push({ items: ungrouped });
  for (const label of ordered) {
    groups.push({
      label,
      items: roots.filter((r) => r.entry.group === label).map((r) => r.item),
    });
  }
  return groups;
}

/** What a count shows in its small space. */
export const countText = (count: number): string =>
  count > 99 ? "99+" : String(count);

/** Every item a person can open, depth first, with its group label: the palette's list. */
export function flattenNav(
  groups: NavGroup[],
): (NavItem & { group?: string; trail: string[] })[] {
  const out: (NavItem & { group?: string; trail: string[] })[] = [];
  const visit = (
    items: NavItem[],
    group: string | undefined,
    trail: string[],
  ) => {
    for (const item of items) {
      if (item.locked) continue;
      out.push({ ...item, group, trail });
      if (item.children) visit(item.children, group, [...trail, item.label]);
    }
  };
  for (const g of groups) visit(g.items, g.label, []);
  return out;
}

/** Case- and accent-insensitive match of every word in `query`. */
export function matchesQuery(text: string, query: string): boolean {
  const fold = (s: string) =>
    s
      .normalize("NFD")
      .replace(/\p{Diacritic}/gu, "")
      .toLowerCase();
  const hay = fold(text);
  return fold(query)
    .split(/\s+/)
    .filter(Boolean)
    .every((w) => hay.includes(w));
}

/** Items whose label, description, group or trail match `query`. */
export function searchNav(groups: NavGroup[], query: string) {
  const q = query.trim();
  return flattenNav(groups).filter(
    (i) =>
      q !== "" &&
      matchesQuery(
        [
          i.label,
          i.description ?? i.summary ?? "",
          i.group ?? "",
          ...i.trail,
        ].join(" "),
        q,
      ),
  );
}

/**
 * Closes a drawer that stands beside the page (AppShell's `drawer="slide"`)
 * with a swipe to the left, on the drawer or on the page's edge. Both follow
 * the finger; a short or slow swipe springs back. The menu button, Escape and
 * a press on the page still close it, so nothing depends on the gesture (WCAG
 * 2.5.1). Returns what stops it.
 */
export function closeOnSwipe(
  shell: HTMLElement,
  side: HTMLElement,
): () => void {
  let from: { id: number; x: number; y: number; at: number } | null = null;
  let dragging = false;
  const rest = () => {
    from = null;
    dragging = false;
    shell.removeAttribute("data-dragging");
    shell.style.removeProperty("--app-drag");
  };
  const down = (e: PointerEvent) => {
    if (
      e.pointerType === "mouse" ||
      !e.isPrimary ||
      !side.matches(":popover-open")
    )
      return;
    from = { id: e.pointerId, x: e.clientX, y: e.clientY, at: e.timeStamp };
  };
  const move = (e: PointerEvent) => {
    if (!from || e.pointerId !== from.id) return;
    const x = e.clientX - from.x;
    const y = e.clientY - from.y;
    if (!dragging) {
      if (Math.abs(x) < 9 && Math.abs(y) < 9) return;
      // Up and down is a scroll, and to the right leads nowhere.
      if (x > 0 || Math.abs(y) > Math.abs(x)) {
        from = null;
        return;
      }
      dragging = true;
      shell.setAttribute("data-dragging", "");
    }
    shell.style.setProperty("--app-drag", `${Math.min(0, x)}px`);
  };
  const up = (e: PointerEvent) => {
    if (!from || e.pointerId !== from.id) return;
    const x = e.clientX - from.x;
    const quick = e.timeStamp - from.at < 300 && x < -30;
    const close = dragging && (quick || x < side.offsetWidth / -3);
    if (dragging) {
      // The press that ends a swipe does not also follow the link under it.
      const stop = (click: MouseEvent) => {
        click.preventDefault();
        click.stopPropagation();
      };
      shell.addEventListener("click", stop, { capture: true, once: true });
      setTimeout(
        () => shell.removeEventListener("click", stop, { capture: true }),
        0,
      );
    }
    rest();
    if (close && side.matches(":popover-open")) side.hidePopover();
  };
  shell.addEventListener("pointerdown", down);
  shell.addEventListener("pointermove", move);
  shell.addEventListener("pointerup", up);
  shell.addEventListener("pointercancel", rest);
  return () => {
    shell.removeEventListener("pointerdown", down);
    shell.removeEventListener("pointermove", move);
    shell.removeEventListener("pointerup", up);
    shell.removeEventListener("pointercancel", rest);
    rest();
  };
}

/**
 * Copies the text (or the value) of the element with this id. Where the
 * browser refuses the clipboard, it selects the text for the person to copy.
 * True when it was copied.
 */
export async function copyFrom(id: string): Promise<boolean> {
  const from = document.getElementById(id);
  if (!from) return false;
  const field =
    from instanceof HTMLInputElement || from instanceof HTMLTextAreaElement
      ? from
      : null;
  try {
    await navigator.clipboard.writeText(
      field ? field.value : (from.textContent ?? "").trim(),
    );
    return true;
  } catch {
    if (field) {
      field.focus();
      field.select();
    } else {
      window.getSelection()?.selectAllChildren(from);
    }
    return false;
  }
}
