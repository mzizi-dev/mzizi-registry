/**
 * The page script on two parts that ask it for more than a press: a calendar that turns
 * its month inside a form without sending it, and messages that go by the clock.
 * `registration.test.ts` holds what every part shares.
 */
import { readFileSync } from "node:fs";
import path from "node:path";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

import { setupCore, tell } from "@/components/registry/n2-primitives/mzizi-core";

const ROOT = path.resolve(__dirname, "../..");
const wasm = (family: string) =>
  readFileSync(path.join(ROOT, `components/registry/assets/mzizi-core-${family}.wasm`));
const golden = (name: string) =>
  readFileSync(path.join(ROOT, `mzizi-rs/crates/mzizi-roots/tests/goldens/${name}.html`), "utf8");

let n = 0;
/** One part of a family on a page, in a form, before its rules are there. */
function page(family: string, name: string): HTMLElement {
  const bytes = wasm(family);
  vi.stubGlobal("fetch", async () => new Response(bytes));
  vi.stubGlobal("requestIdleCallback", (run: () => void) => setTimeout(run));
  // A new address each time: an address is fetched once for a page.
  const html = golden(name)
    .replace(/ data-core-src="[^"]*"/, "")
    .replace("data-core=", `data-core-src="/page-${n++}.wasm" data-core=`);
  document.body.innerHTML = `<form>${html}</form>`;
  return document.querySelector<HTMLElement>("[data-core]")!;
}
const part = <T extends HTMLElement = HTMLElement>(slot: string) =>
  document.querySelector<T>(`[data-slot="${slot}"]`)!;
const press = (name: string) => document.querySelector<HTMLButtonElement>(`button[aria-label="${name}"]`)!;
const day = (name: string) => document.querySelector<HTMLInputElement>(`[aria-label="${name}"]`)!;

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  document.body.innerHTML = "";
});

describe("the calendar", () => {
  let sent: number;
  beforeEach(() => {
    sent = 0;
  });
  /** The calendar once a press of Next has been answered. */
  async function turned(): Promise<HTMLElement> {
    const root = page("forms", "calendar/default");
    document.querySelector("form")!.addEventListener("submit", (e) => {
      e.preventDefault();
      sent += 1;
    });
    setupCore();
    await vi.waitFor(() => {
      if (part("calendar-title").textContent === "January 2027") press("Next month").click();
      expect(part("calendar-title").textContent).toBe("February 2027");
    });
    return root;
  }

  test("another month is shown, and the form it stands in is not sent", async () => {
    await turned();
    const before = sent;
    press("Next month").click();
    expect(part("calendar-title").textContent).toBe("March 2027");
    expect(sent).toBe(before);
    expect(part("calendar-said").textContent).toContain("March 2027");
  });

  test("the day that was chosen is still the answer while another month is shown", async () => {
    await turned();
    const answers = new FormData(document.querySelector("form")!);
    expect([...answers.values()]).toContain("2027-01-15");
  });

  test("a day pressed there takes its place, and the app hears it", async () => {
    const root = await turned();
    const heard: unknown[] = [];
    root.addEventListener("mzizi:changed", (e) => heard.push((e as CustomEvent).detail));
    day("Wednesday 10 February 2027").click();
    const answers = [...new FormData(document.querySelector("form")!).values()].filter(Boolean);
    expect(answers).toContain("2027-02-10");
    expect(answers).not.toContain("2027-01-15");
    expect(heard).toHaveLength(1);
  });
});

describe("messages", () => {
  const shown = () =>
    [...document.querySelectorAll<HTMLElement>('[data-slot="sonner-toast"]')].filter((t) => !t.hidden);
  async function ready(): Promise<HTMLElement> {
    const root = page("feedback", "sonner/default");
    setupCore();
    // `data-live` goes once the rules are here and the part listens.
    await vi.waitFor(() => expect(root.querySelector("[data-live]")).toBeNull());
    vi.useFakeTimers();
    return root;
  }

  test("the app tells it what to show, in its own words and never as markup", async () => {
    await ready();
    tell("toasts", { do: "show", kind: "success", value: "Saved <b>now</b>" });
    expect(shown()).toHaveLength(1);
    expect(shown()[0]!.textContent).toContain("Saved <b>now</b>");
    expect(shown()[0]!.querySelector("b")).toBeNull();
  });

  test("one that is told before the rules are here is shown once they are", async () => {
    page("feedback", "sonner/default");
    setupCore();
    tell("toasts", { do: "show", value: "Saved" });
    await vi.waitFor(() => expect(shown()).toHaveLength(1));
  });

  test("it goes by itself, and waits while a person is on it", async () => {
    const root = await ready();
    tell("toasts", { do: "show", value: "Saved" });
    await vi.advanceTimersByTimeAsync(3000);
    expect(shown()).toHaveLength(1);
    root.matches = ((q: string) => q.includes(":hover")) as typeof root.matches;
    root.dispatchEvent(new Event("pointerenter"));
    await vi.advanceTimersByTimeAsync(60_000);
    expect(shown()).toHaveLength(1);
    root.matches = Element.prototype.matches;
    root.dispatchEvent(new Event("pointerleave"));
    await vi.advanceTimersByTimeAsync(10_000);
    expect(shown()).toHaveLength(0);
  });

  test("one that says something went wrong stays until it is closed", async () => {
    await ready();
    tell("toasts", { do: "show", kind: "error", value: "It was not sent" });
    await vi.advanceTimersByTimeAsync(120_000);
    expect(shown()).toHaveLength(1);
    shown()[0]!.querySelector<HTMLButtonElement>('[aria-label="Close"]')!.click();
    expect(shown()).toHaveLength(0);
  });
});
