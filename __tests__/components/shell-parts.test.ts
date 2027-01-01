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
