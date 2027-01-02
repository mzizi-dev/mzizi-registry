/**
 * The rules under the card deck in the browser's own build, held to the cases the Rust tests are held
 * to, and the page script on the markup the Rust build draws: a button, a key and a swipe.
 */
import { readFileSync } from "node:fs";
import path from "node:path";
import { beforeEach, describe, expect, test, vi } from "vitest";

import { type Core, setupCore, step } from "@/components/registry/n2-primitives/mzizi-core";
import { cases } from "../fixtures/core/deck.cases.json";

const ROOT = path.resolve(__dirname, "../..");
const bytes = readFileSync(path.join(ROOT, "components/registry/assets/mzizi-core-layout.wasm"));
const core = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports as unknown as Core;

describe("the WebAssembly a browser loads", () => {
  test.each(cases.map((c) => [c.say, c] as const))("%s", (_name, c) => {
    const answer = () => step(core, "deck", c.input as Parameters<typeof step>[2]);
    if ("error" in c.output) expect(answer).toThrow(String(c.output.error));
    else expect(answer()).toEqual(c.output);
  });
});

describe("the page script", () => {
  const golden = readFileSync(
    path.join(ROOT, "mzizi-rs/crates/mzizi-roots/tests/goldens/card-deck/default.html"),
    "utf8",
  );
  let n = 0;
  let deck: HTMLElement;
  const cards = () => [...deck.querySelectorAll<HTMLElement>('[data-slot="card-deck-card"]')];
  const places = () => cards().map((c) => c.dataset.place);
  const button = (label: string) => deck.querySelector<HTMLButtonElement>(`[aria-label="${label}"]`)!;

  /** happy-dom has no swipe, so its three events are sent by hand. */
  const point = (on: Element, type: string, x: number, more: PointerEventInit = {}) =>
    on.dispatchEvent(
      new PointerEvent(type, {
        bubbles: true,
        cancelable: true,
        isPrimary: true,
        button: 0,
        buttons: 1,
        clientX: x,
        pointerType: "touch",
        ...more,
      }),
    );
  const swipe = (on: Element, by: number, more?: PointerEventInit) => {
    point(on, "pointerdown", 200, more);
    point(on, "pointermove", 200 + by / 2, more);
    point(on, "pointermove", 200 + by, more);
    point(on, "pointerup", 200 + by, more);
    const click = new MouseEvent("click", { bubbles: true, cancelable: true });
    on.dispatchEvent(click);
    return click;
  };

  beforeEach(async () => {
    vi.stubGlobal("fetch", async () => new Response(bytes));
    vi.stubGlobal("requestIdleCallback", (run: () => void) => setTimeout(run));
    document.body.innerHTML = golden.replace("/mzizi-core-layout.wasm", `/deck-${n++}.wasm`);
    deck = document.querySelector('[data-slot="card-deck"]')!;
    expect(places()).toEqual([undefined, undefined, undefined]);
    setupCore();
    await vi.waitFor(() => expect(deck.querySelector("[data-live]")).toBeNull());
  });

  test("the front card is in reach and the others are not", () => {
    expect(places()).toEqual(["front", "next", "turned"]);
    expect(cards().map((c) => c.hasAttribute("inert"))).toEqual([false, true, true]);
    expect(deck.querySelector<HTMLElement>('[data-slot="card-deck-nav"]')!.hidden).toBe(false);
  });

  test("a button turns one card, says where the reader is and tells the app", () => {
    const heard: unknown[] = [];
    deck.addEventListener("mzizi:changed", (e) => heard.push((e as CustomEvent).detail));
    button("Next card").click();
    expect(places()).toEqual(["turned", "front", "next"]);
    expect(deck.querySelector('[data-slot="card-deck-count"]')!.textContent).toBe("2 of 3");
    button("Previous card").click();
    button("Previous card").click();
    expect(places()).toEqual(["next", "turned", "front"]);
    expect(heard).toEqual([{ front: 1 }, { front: 0 }, { front: 2 }]);
  });

  test("an arrow key does the same, and the focus goes to the card in front", () => {
    const first = cards()[0]!.querySelector("a")!;
    first.focus();
    const key = new KeyboardEvent("keydown", { key: "ArrowRight", bubbles: true, cancelable: true });
    first.dispatchEvent(key);
    expect(key.defaultPrevented).toBe(true);
    expect(places()[1]).toBe("front");
    expect(document.activeElement).toBe(cards()[1]!.querySelector("a"));
    // With a modifier it is the browser's own, such as back a page.
    first.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowLeft", altKey: true, bubbles: true }));
    expect(places()[1]).toBe("front");
  });

  test("a swipe turns a card and never opens it, and a tap does", () => {
    const link = cards()[0]!.querySelector("a")!;
    expect(swipe(link, 30).defaultPrevented).toBe(true);
    expect(places()[0]).toBe("front");
    expect(swipe(link, -90).defaultPrevented).toBe(true);
    expect(places()[1]).toBe("front");
    expect(cards()[0]!.style.transform).toBe("");
    expect(deck.dataset.dragging).toBeUndefined();
    const next = cards()[1]!.querySelector("a")!;
    let opened = false;
    document.body.addEventListener("click", (e) => ((opened = !e.defaultPrevented), e.preventDefault()), {
      once: true,
    });
    swipe(next, 3);
    expect(opened).toBe(true);
    expect(places()[1]).toBe("front");
  });

  test("a swipe that starts on a button turns one card, not two, and a slip on it is a press", () => {
    swipe(button("Next card"), -90);
    expect(places()[1]).toBe("front");
    swipe(button("Next card"), -12);
    expect(places()[2]).toBe("front");
  });

  test("a mouse that let go outside the page turns nothing", () => {
    const link = cards()[0]!.querySelector("a")!;
    point(link, "pointerdown", 200, { pointerType: "mouse" });
    point(link, "pointermove", 100, { pointerType: "mouse" });
    expect(cards()[0]!.style.transform).toBe("translateX(-100px)");
    point(link, "pointermove", 90, { pointerType: "mouse", buttons: 0 });
    expect(cards()[0]!.style.transform).toBe("");
    expect(places()[0]).toBe("front");
  });
});
