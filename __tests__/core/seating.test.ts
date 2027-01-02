/**
 * The page script under a seating plan, on the markup the Rust build draws: picking, the arrow keys, and
 * the whole hall at once. What can be picked and what it comes to are held in `cases.test.ts`.
 */
import { readFileSync } from "node:fs";
import path from "node:path";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

import { setupCore } from "@/components/registry/n2-primitives/mzizi-core";
import { setupSeating } from "@/components/registry/n3-brand/seating-parts";

const ROOT = path.resolve(__dirname, "../..");
const bytes = readFileSync(
  path.join(ROOT, "components/registry/assets/mzizi-core-seating.wasm"),
);
const golden = (state: string) =>
  readFileSync(
    path.join(
      ROOT,
      `mzizi-rs/crates/mzizi-roots/tests/goldens/mzizi-seating-plan/${state}.html`,
    ),
    "utf8",
  );

let n = 0;
/** The plan on a page. jsdom has no layout, so a test says how wide the hall and the page are. */
function page(state = "default", hall = 300, screen = 400): HTMLElement {
  vi.spyOn(HTMLElement.prototype, "scrollWidth", "get").mockReturnValue(hall);
  vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(screen);
  document.body.innerHTML = golden(state).replace(
    "data-core=",
    `data-core-src="/seating-${n++}.wasm" data-core=`,
  );
  return document.querySelector<HTMLElement>(
    '[data-slot="mzizi-seating-plan"]',
  )!;
}
const part = (slot: string) =>
  document.querySelector<HTMLElement>(`[data-slot="${slot}"]`)!;
const seat = (id: string) =>
  document.querySelector<HTMLInputElement>(`input[value="${id}"]`)!;
const whole = () => document.querySelector<HTMLElement>("[data-whole]")!;
const live = (plan: HTMLElement) =>
  vi.waitFor(() => expect(plan.querySelector("[data-live]")).toBeNull());
const press = (key: string) =>
  document.activeElement!.dispatchEvent(
    new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }),
  );

beforeEach(() => {
  vi.stubGlobal(
    "fetch",
    vi.fn(async () => new Response(bytes)),
  );
  vi.stubGlobal("requestIdleCallback", (run: () => void) => setTimeout(run));
  vi.stubGlobal("scrollBy", vi.fn());
});
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

describe("picking a seat", () => {
  test("says what was picked, and the app hears it", async () => {
    const plan = page();
    const heard: unknown[] = [];
    plan.addEventListener("mzizi:changed", (e) =>
      heard.push((e as CustomEvent).detail),
    );
    setupCore();
    setupSeating();
    await live(plan);
    seat("B-7").click();
    expect(seat("B-7").checked).toBe(true);
    expect(part("seating-names").textContent).toBe("B7");
    expect(part("seating-total").textContent).toBe("1 seat, US$15.00");
    expect(part("seating-said").textContent).toBe(
      "Row B, seat 7 picked. 1 seat, US$15.00",
    );
    expect(heard).toEqual([{ picked: ["B-7"], totalMinor: 1500 }]);
  });

  test("one more than the app allows is not picked", async () => {
    const plan = page();
    setupCore();
    await live(plan);
    for (const id of ["A-1", "A-2", "A-7", "A-8", "B-3", "B-6"])
      seat(id).click();
    seat("B-7").click();
    expect(seat("B-7").checked).toBe(false);
    expect(plan.querySelectorAll("input:checked")).toHaveLength(6);
  });

  test("a seat that was picked before the rules came is kept", async () => {
    const plan = page();
    setupCore();
    seat("C-1").click();
    await live(plan);
    expect(seat("C-1").checked).toBe(true);
    expect(part("seating-names").textContent).toBe("C1");
  });

  test("with no rules it is still a form of checkboxes", () => {
    const plan = page();
    seat("C-1").click();
    expect(new FormData(plan as HTMLFormElement).getAll("seat")).toEqual([
      "C-1",
    ]);
  });
});

describe("the keys", () => {
  test("one seat is reached with Tab, and the arrows go on from there", () => {
    const plan = page();
    setupSeating();
    expect(plan.querySelectorAll('input[tabindex="0"]')).toHaveLength(1);
    seat("A-1").focus();
    press("ArrowRight");
    expect(document.activeElement).toBe(seat("A-2"));
    expect(seat("A-2").tabIndex).toBe(0);
    expect(seat("A-1").tabIndex).toBe(-1);
    press("End");
    expect(document.activeElement).toBe(seat("A-8"));
    press("ArrowRight");
    expect(document.activeElement).toBe(seat("A-8"));
    press("Home");
    expect(document.activeElement).toBe(seat("A-1"));
  });

  test("it is set up once, however often it is asked", () => {
    page();
    setupSeating();
    setupSeating();
    seat("A-1").focus();
    press("ArrowRight");
    expect(document.activeElement).toBe(seat("A-2"));
  });
});

describe("the whole hall", () => {
  test("a hall that fits has no button for it", () => {
    const plan = page();
    setupSeating();
    expect(whole().hidden).toBe(true);
    expect(plan.hasAttribute("data-all")).toBe(false);
  });

  test("a wider one starts whole, and a press goes closer and picks nothing", () => {
    const plan = page("default", 900);
    setupSeating();
    expect(whole().hidden).toBe(false);
    expect(whole().getAttribute("aria-pressed")).toBe("true");
    const click = new MouseEvent("click", {
      bubbles: true,
      cancelable: true,
      detail: 1,
    });
    part("seating-hall").dispatchEvent(click);
    expect(click.defaultPrevented).toBe(true);
    expect(plan.hasAttribute("data-all")).toBe(false);
    expect(plan.querySelector("input:checked")).toBeNull();
    whole().click();
    expect(plan.hasAttribute("data-all")).toBe(true);
  });

  test("it starts close where a seat is picked already", () => {
    const plan = page("picked", 900);
    setupSeating();
    expect(plan.hasAttribute("data-all")).toBe(false);
    expect(whole().hidden).toBe(false);
  });

  test("the keys go to a seat at its own size", () => {
    const plan = page("default", 900);
    setupSeating();
    seat("A-1").focus();
    expect(plan.hasAttribute("data-all")).toBe(false);
  });

  test("a screen reader's press picks the seat it is on", () => {
    page("default", 900);
    setupSeating();
    seat("A-1").click();
    expect(seat("A-1").checked).toBe(true);
  });
});
