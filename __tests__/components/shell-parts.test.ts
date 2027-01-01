/**
 * The scripts of the app's frame, on the pages the Rust builds draw (`tests/goldens`), so what is
 * tested is what an app serves.
 */
import { readFileSync } from "node:fs";
import path from "node:path";
import { beforeEach, describe, expect, test, vi } from "vitest";

import {
  setupConnectionNotices,
  setupHeaders,
  setupShells,
  setupTabRows,
  setupTabs,
} from "@/components/registry/n7-shell/shell-parts";

const GOLDENS = path.resolve(
  __dirname,
  "../../mzizi-rs/crates/mzizi-roots/tests/goldens",
);
const page = (part: string, state = "default") => {
  document.body.innerHTML = readFileSync(
    path.join(GOLDENS, part, `${state}.html`),
    "utf8",
  );
};
const slot = (name: string) =>
  document.querySelector<HTMLElement>(`[data-slot="${name}"]`)!;
const key = (on: Element, name: string) =>
  on.dispatchEvent(
    new KeyboardEvent("keydown", {
      key: name,
      bubbles: true,
      cancelable: true,
    }),
  );
const press = (on: Element, held: MouseEventInit = {}) => {
  const e = new MouseEvent("click", {
    bubbles: true,
    cancelable: true,
    ...held,
  });
  on.dispatchEvent(e);
  return e;
};

beforeEach(() => {
  history.replaceState(null, "", "/events/7?from=home");
});

describe("tabs", () => {
  const tab = (id: string) => document.getElementById(`tabs-tab-${id}`)!;
  const chosen = () =>
    document.querySelector('[role="tab"][aria-selected="true"]')!.id;
  const shown = () =>
    [
      ...document.querySelectorAll<HTMLElement>(
        '[role="tabpanel"]:not([hidden])',
      ),
    ].map((p) => p.id);
  beforeEach(() => {
    page("tabs");
    setupTabs();
  });

  test("one tab is in the order of the Tab key", () => {
    expect(
      [...document.querySelectorAll<HTMLElement>('[role="tab"]')].map(
        (t) => t.tabIndex,
      ),
    ).toEqual([0, -1, -1, -1]);
  });
  test("a press shows its panel, and the address follows", () => {
    expect(press(tab("guests")).defaultPrevented).toBe(true);
    expect([chosen(), shown()]).toEqual([
      "tabs-tab-guests",
      ["tabs-panel-guests"],
    ]);
    expect(location.pathname + location.search).toBe(
      "/events/7?from=home&tab=guests",
    );
  });
  test("a panel that is not on the page is the server's to send", () => {
    expect(press(tab("money")).defaultPrevented).toBe(false);
    expect(chosen()).toBe("tabs-tab-overview");
  });
  test("a press that opens a new window is left alone", () => {
    expect(press(tab("guests"), { metaKey: true }).defaultPrevented).toBe(
      false,
    );
  });
  test("a tab that is off does nothing", () => {
    press(tab("old"));
    expect(chosen()).toBe("tabs-tab-overview");
  });
  test("the arrows move and choose, and pass the one that is off", () => {
    key(tab("overview"), "ArrowRight");
    expect([document.activeElement!.id, chosen()]).toEqual([
      "tabs-tab-guests",
      "tabs-tab-guests",
    ]);
    key(tab("guests"), "End");
    // Its panel is not here: it has the focus, and Enter or Space asks the server for it.
    expect([document.activeElement!.id, chosen()]).toEqual([
      "tabs-tab-money",
      "tabs-tab-guests",
    ]);
    key(tab("money"), "ArrowRight");
    expect(chosen()).toBe("tabs-tab-overview");
  });
  test("Space chooses, as Enter does", () => {
    tab("guests").focus();
    key(tab("guests"), " ");
    expect(chosen()).toBe("tabs-tab-guests");
  });
  test("a second call adds nothing", () => {
    setupTabs();
    key(tab("overview"), "ArrowRight");
    expect(chosen()).toBe("tabs-tab-guests");
  });
});

describe("the connection notice", () => {
  const online = (on: boolean) => {
    vi.spyOn(navigator, "onLine", "get").mockReturnValue(on);
    window.dispatchEvent(new Event(on ? "online" : "offline"));
  };
  test("says that the device is offline, then that it is back, and then is quiet", () => {
    vi.useFakeTimers();
    page("mzizi-connection-notice");
    setupConnectionNotices();
    const line = slot("connection-notice-line");
    expect(line.hidden).toBe(true);
    online(false);
    expect([line.hidden, slot("connection-notice-text").textContent]).toEqual([
      false,
      "You're offline. What you see may be out of date.",
    ]);
    online(true);
    expect(slot("connection-notice-text").textContent).toBe(
      "You're back online.",
    );
    vi.advanceTimersByTime(5000);
    expect(line.hidden).toBe(true);
    vi.useRealTimers();
    vi.restoreAllMocks();
  });
  test("a person can close it", () => {
    page("mzizi-connection-notice", "offline");
    setupConnectionNotices();
    const close = slot("connection-notice-close");
    expect(close.hidden).toBe(false);
    press(close);
    expect(slot("connection-notice-line").hidden).toBe(true);
  });
});

describe("the shell and its header", () => {
  test("the choice to collapse is kept in the cookie the shell names", () => {
    page("app-shell");
    const shell = slot("app-shell");
    shell.dataset.persist = "app-nav";
    setupShells();
    const toggle = shell.querySelector<HTMLInputElement>(
      "[data-shell-collapse]",
    )!;
    toggle.checked = true;
    toggle.dispatchEvent(new Event("change", { bubbles: true }));
    expect(document.cookie).toContain("app-nav=collapsed");
  });
  test("Escape hides a tooltip until the pointer moves", () => {
    page("app-shell");
    setupShells();
    key(document.body, "Escape");
    expect(slot("app-shell").hasAttribute("data-tips-hidden")).toBe(true);
    document.body.dispatchEvent(
      new MouseEvent("pointerover", { bubbles: true }),
    );
    expect(slot("app-shell").hasAttribute("data-tips-hidden")).toBe(false);
  });
  test("a header is marked once the page has moved under it", () => {
    page("mzizi-header");
    setupHeaders();
    const header = slot("mzizi-header");
    expect(header.hasAttribute("data-scrolled")).toBe(false);
    Object.defineProperty(window, "scrollY", {
      value: 200,
      configurable: true,
    });
    window.dispatchEvent(new Event("scroll"));
    expect(header.hasAttribute("data-scrolled")).toBe(true);
    Object.defineProperty(window, "scrollY", { value: 0, configurable: true });
  });
});

describe("a row of tabs longer than its place", () => {
  const box = (left: number, width: number) =>
    ({ left, width, right: left + width }) as DOMRect;
  /** A row of `wide` pixels at the screen's left, whose tabs are as wide as `tabs` says and move when it scrolls. */
  const lay = (row: HTMLElement, wide: number, tabs: number[]) => {
    row.getBoundingClientRect = () => box(0, wide);
    const all = [
      ...row.querySelectorAll<HTMLElement>("a[href], [role=tab]"),
    ].slice(0, tabs.length);
    all.forEach((tab, i) => {
      const from = tabs.slice(0, i).reduce((sum, one) => sum + one, 0);
      tab.getBoundingClientRect = () => box(from - row.scrollLeft, tabs[i]!);
    });
    return all;
  };
  const views = (chosen: number, count = 6) => {
    document.body.innerHTML = `<nav data-slot="tab-nav" data-look="shell">${Array.from(
      { length: count },
      (_, i) =>
        `<a href="/${i}" data-slot="tab-nav-item"${i === chosen ? ' aria-current="page"' : ""}>View ${i}</a>`,
    ).join("")}</nav>`;
    return slot("tab-nav");
  };

  test("starts with the chosen one in the middle, and the page stays where it is", () => {
    const row = views(3);
    lay(row, 350, [100, 100, 100, 100, 100, 100]);
    const scroll = vi.spyOn(window, "scrollTo");
    setupTabRows();
    // 300 + 50 - 175: a quarter of a name shows at each side.
    expect(row.scrollLeft).toBe(175);
    expect(row.dataset.row).toBe("scroll");
    expect(scroll).not.toHaveBeenCalled();
  });

  test("moves off the middle where no name would be partly in view", () => {
    const row = views(3);
    lay(row, 320, [100, 100, 100, 100, 100, 100]);
    setupTabRows();
    // In the middle (190) only the last 10 pixels of a name would show at the left, all of them faded.
    expect(row.scrollLeft).not.toBe(190);
    // The chosen one, 300 to 400, still stands clear of the fade at both sides.
    expect(row.scrollLeft).toBeLessThanOrEqual(300 - 28);
    expect(row.scrollLeft).toBeGreaterThanOrEqual(400 + 28 - 320);
  });

  test("the first and the last one stand at the very end, so nothing fades there", () => {
    const first = views(0);
    lay(first, 320, [100, 100, 100, 100, 100, 100]);
    setupTabRows();
    expect(first.scrollLeft).toBeLessThanOrEqual(0);
    const last = views(5);
    lay(last, 320, [100, 100, 100, 100, 100, 100]);
    setupTabRows();
    expect(last.scrollLeft).toBeGreaterThanOrEqual(280);
  });

  test("a row that fits stays as it is, and so does one with none chosen", () => {
    const fits = views(2, 3);
    lay(fits, 320, [100, 100, 100]);
    setupTabRows();
    expect(fits.scrollLeft).toBe(0);
    expect(fits.style.getPropertyValue("--tab-room")).toBe("");
    const none = views(9);
    lay(none, 320, [100, 100, 100, 100, 100, 100]);
    setupTabRows();
    expect(none.scrollLeft).toBeLessThanOrEqual(0);
  });

  test("a tab that gets the focus from the keyboard moves whole into view, clear of the fade", () => {
    const row = views(0);
    const tabs = lay(row, 320, [100, 100, 100, 100, 100, 100]);
    setupTabRows();
    for (const [i, tab] of tabs.entries()) {
      vi.spyOn(tab, "matches").mockImplementation(
        (asked) =>
          asked === ":focus-visible" ||
          Element.prototype.matches.call(tab, asked),
      );
      tab.focus();
      const { left, right } = tab.getBoundingClientRect();
      expect(left, `${i}`).toBeGreaterThanOrEqual(i === 0 ? 0 : 28);
      expect(right, `${i}`).toBeLessThanOrEqual(i === 5 ? 320 : 292);
    }
  });

  test("where a row is a few pixels too long, the focus still reaches both ends", () => {
    const row = views(5);
    const tabs = lay(row, 594, [100, 100, 100, 100, 100, 100]);
    setupTabRows();
    for (const tab of [tabs[0]!, tabs[5]!]) {
      vi.spyOn(tab, "matches").mockImplementation(
        (asked) =>
          asked === ":focus-visible" ||
          Element.prototype.matches.call(tab, asked),
      );
      tab.focus();
      expect(tab.getBoundingClientRect().left).toBeGreaterThanOrEqual(0);
      expect(tab.getBoundingClientRect().right).toBeLessThanOrEqual(594);
    }
  });

  test("a press does not move the tab from under the finger", () => {
    const row = views(0);
    const [, , third] = lay(row, 320, [100, 100, 100, 100, 100, 100]);
    setupTabRows();
    const before = row.scrollLeft;
    vi.spyOn(third!, "matches").mockReturnValue(false);
    third!.focus();
    expect(row.scrollLeft).toBe(before);
  });

  test("wraps beside a name so long that no other can be partly in view", () => {
    const row = views(0, 3);
    lay(row, 278, [270, 200, 80]);
    setupTabRows();
    expect(row.dataset.row).toBe("wrap");
    expect(row.style.getPropertyValue("--tab-room")).toBe("");
  });

  test("wraps where the page's text is at 200%", () => {
    document.documentElement.style.fontSize = "32px";
    const row = views(0);
    setupTabRows();
    expect(row.dataset.row).toBe("wrap");
    document.documentElement.style.fontSize = "";
  });

  test("a tab chosen later is brought into view", () => {
    page("tabs");
    setupTabs();
    const list = slot("tabs-list");
    const all = [...list.querySelectorAll<HTMLElement>('[role="tab"]')];
    lay(
      list,
      200,
      all.map(() => 150),
    );
    const at = all.findIndex(
      (tab) =>
        tab.getAttribute("aria-selected") !== "true" &&
        document.getElementById(tab.getAttribute("aria-controls") ?? ""),
    );
    press(all[at]!);
    const { left, right } = all[at]!.getBoundingClientRect();
    expect(left).toBeGreaterThanOrEqual(0);
    expect(right).toBeLessThanOrEqual(202);
  });
});
