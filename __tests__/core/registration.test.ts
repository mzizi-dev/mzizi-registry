/**
 * The rules under the registration card, as a browser runs them: the WebAssembly
 * module, held to the cases the Rust tests are held to (`mzizi-rs/crates/mzizi-core/tests/registration.rs` writes them).
 * Then the page script itself, on the card as a page gets it: its markup and its rules are written in
 * Mzizi, and `mzizi-rs/crates/mzizi-roots/src/written.rs` holds those rules to the same cases.
 */
import { readFileSync } from "node:fs";
import path from "node:path";
import { beforeEach, describe, expect, test, vi } from "vitest";

import {
  type Core,
  setupCore,
  step,
} from "@/components/registry/n2-primitives/mzizi-core";
import { cases } from "../fixtures/core/registration.cases.json";

const ROOT = path.resolve(__dirname, "../..");
const bytes = readFileSync(
  path.join(ROOT, "components/registry/assets/mzizi-core-events.wasm"),
);
const browser = new WebAssembly.Instance(new WebAssembly.Module(bytes))
  .exports as unknown as Core;

const tickets = readFileSync(
  path.join(ROOT, "components/registry/assets/mzizi-core-tickets.wasm"),
);

describe("the WebAssembly a browser loads", () => {
  const core = browser;
  test.each(cases.map((c) => [c.say, c] as const))("%s", (_name, c) => {
    const answer = () =>
      step(core, "registration", c.input as Parameters<typeof step>[2]);
    if ("error" in c.output) expect(answer).toThrow(String(c.output.error));
    else expect(answer()).toEqual(c.output);
  });

  test("it can be asked as often as a person presses", () => {
    const input = { props: { tiers: [{ id: "a", name: "A", priceMinor: 0 }] } };
    const before = core.memory.buffer.byteLength;
    for (let i = 0; i < 2000; i++) step(core, "registration", input);
    expect(core.memory.buffer.byteLength).toBe(before);
  });

  test("a part it does not have is an error, not a silence", () => {
    expect(() => step(core, "nothing", { props: {} })).toThrow(/nothing/);
  });
});

describe("the page script", () => {
  const golden = readFileSync(
    path.join(
      ROOT,
      "mzizi-rs/crates/mzizi-roots/tests/goldens/mzizi-registration-card/default.html",
    ),
    "utf8",
  );
  let n = 0;
  const fetched = vi.fn();
  /** The card on a page, before its rules are there. */
  function page(): HTMLFormElement {
    // A new address each time: an address is fetched once for a page.
    document.body.innerHTML = golden.replace(
      "/mzizi-core-tickets.wasm",
      `/core-${n++}.wasm`,
    );
    return document.querySelector("form")!;
  }
  const part = <T extends HTMLElement = HTMLElement>(slot: string) =>
    document.querySelector<T>(`[data-slot="${slot}"]`)!;
  const button = (label: string) =>
    document.querySelector<HTMLButtonElement>(`[aria-label="${label}"]`)!;
  const live = (form: HTMLElement) =>
    vi.waitFor(() => expect(form.querySelector("[data-live]")).toBeNull());

  beforeEach(() => {
    fetched.mockReset();
    fetched.mockImplementation(async () => new Response(tickets));
    vi.stubGlobal("fetch", fetched);
    vi.stubGlobal("requestIdleCallback", (run: () => void) => setTimeout(run));
  });

  test("shows the steps and the total once the rules are there", async () => {
    const form = page();
    expect(button("One more").hidden).toBe(true);
    setupCore();
    await live(form);
    expect(button("One more").hidden).toBe(false);
    expect(button("One fewer").disabled).toBe(true);
    expect(part("registration-total-amount").textContent).toBe("$15.00");
    // Nothing happened yet, so nothing is said.
    expect(part("registration-said").textContent).toBe("");
  });

  test("steps the number, says it, and tells the app", async () => {
    const form = page();
    const heard: unknown[] = [];
    form.addEventListener("mzizi:changed", (e) =>
      heard.push((e as CustomEvent).detail),
    );
    setupCore();
    await live(form);
    button("One more").click();
    expect(part<HTMLInputElement>("registration-quantity").value).toBe("2");
    expect(part("registration-total-amount").textContent).toBe("$30.00");
    expect(part("registration-said").textContent).toBe("Quantity 2, $30.00");
    expect(heard).toEqual([{ tier: "general", quantity: 2 }]);
  });

  test("another ticket brings the number inside what is left of it", async () => {
    const form = page();
    setupCore();
    await live(form);
    const number = part<HTMLInputElement>("registration-quantity");
    number.value = "9";
    number.dispatchEvent(new Event("change", { bubbles: true }));
    document.querySelector<HTMLInputElement>('[value="vip"]')!.click();
    expect(number.value).toBe("3");
    expect(number.max).toBe("3");
    expect(button("One more").disabled).toBe(true);
    expect(part("registration-said").textContent).toBe(
      "VIP chosen. Quantity 3, $135.00",
    );
  });

  test("the app can take what is sent into its own hands", async () => {
    const form = page();
    setupCore();
    await live(form);
    const sent: unknown[] = [];
    form.addEventListener("mzizi:send", (e) => {
      sent.push((e as CustomEvent).detail);
      e.preventDefault();
    });
    const submit = new Event("submit", { bubbles: true, cancelable: true });
    form.dispatchEvent(submit);
    expect(sent).toEqual([{ tier: "general", quantity: 1 }]);
    expect(submit.defaultPrevented).toBe(true);
  });

  test("with no word from the app the form goes as a form does", async () => {
    const form = page();
    setupCore();
    await live(form);
    let stopped = true;
    // The last to hear it, in place of the browser.
    document.body.addEventListener(
      "submit",
      (e) => {
        stopped = e.defaultPrevented;
        e.preventDefault();
      },
      { once: true },
    );
    form.dispatchEvent(
      new Event("submit", { bubbles: true, cancelable: true }),
    );
    expect(stopped).toBe(false);
  });

  test("what a person did before the rules came is kept", async () => {
    const form = page();
    setupCore();
    const number = part<HTMLInputElement>("registration-quantity");
    number.value = "4";
    number.dispatchEvent(new Event("change", { bubbles: true }));
    await live(form);
    expect(number.value).toBe("4");
    expect(part("registration-total-amount").textContent).toBe("$60.00");
  });

  test("when the rules never come it stays the form it was, and a touch tries again", async () => {
    fetched.mockRejectedValueOnce(new Error("offline"));
    const form = page();
    const before = form.outerHTML;
    setupCore();
    await vi.waitFor(() => expect(fetched).toHaveBeenCalledTimes(1));
    await new Promise((r) => setTimeout(r));
    expect(form.outerHTML).toBe(before);
    form.dispatchEvent(new Event("pointerdown", { bubbles: true }));
    await live(form);
    expect(fetched).toHaveBeenCalledTimes(2);
  });

  test("where a person saves data nothing is fetched until they touch it", async () => {
    vi.stubGlobal("navigator", {
      ...navigator,
      connection: { saveData: true },
    });
    const form = page();
    setupCore();
    await new Promise((r) => setTimeout(r, 20));
    expect(fetched).not.toHaveBeenCalled();
    form.dispatchEvent(new Event("focusin", { bubbles: true }));
    await live(form);
    vi.unstubAllGlobals();
  });
});
