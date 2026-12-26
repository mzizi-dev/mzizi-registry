/** The deck of cards: what turns it, what doesn't, and who can reach which card. */
import * as React from "react";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";

import { CardDeck } from "@/components/registry/n2-primitives/card-deck";

const mounted: Root[] = [];
afterEach(() => {
  for (const root of mounted.splice(0)) act(() => root.unmount());
  document.body.innerHTML = "";
});

beforeAll(() => {
  // jsdom has no pointer capture and no pointer events of its own.
  HTMLElement.prototype.setPointerCapture = vi.fn();
});

/** One pointer event. React hears a leave as the pointer going out. */
function point(
  at: Element,
  type: string,
  clientX: number,
  { buttons = 1, pointerType = "mouse" } = {},
) {
  const event = new MouseEvent(type, {
    bubbles: true,
    cancelable: true,
    button: 0,
    buttons,
    clientX,
  });
  Object.assign(event, { pointerId: 1, pointerType, isPrimary: true });
  act(() => void at.dispatchEvent(event));
}

function deck(names = ["One", "Two", "Three", "Four"]) {
  const onOpen = vi.fn((event: React.MouseEvent) => event.preventDefault());
  const box = document.body.appendChild(document.createElement("div"));
  const root = createRoot(box);
  mounted.push(root);
  act(() =>
    root.render(
      <CardDeck label="Cities to explore">
        {names.map((name) => (
          <a key={name} href={`/${name}`} onClick={onOpen}>
            {name}
          </a>
        ))}
      </CardDeck>,
    ),
  );
  const stack = box.querySelector<HTMLElement>(
    '[data-slot="card-deck-stack"]',
  )!;
  const front = () =>
    [...stack.children]
      .filter((card) => !card.hasAttribute("inert"))
      .map((card) => card.textContent)
      .join();
  const link = () =>
    stack.querySelector<HTMLElement>(":scope > :not([inert]) a")!;
  const press = (name: string) =>
    act(() =>
      box.querySelector<HTMLElement>(`[aria-label="${name}"]`)!.click(),
    );
  const drag = (by: number) => {
    point(stack, "pointerdown", 200);
    point(stack, "pointermove", 200 + by);
    point(stack, "pointerup", 200 + by);
  };
  return { box, drag, front, link, onOpen, press, stack };
}

describe("CardDeck", () => {
  it("has every card on the page, and only the front one in reach", () => {
    const { box, front, stack } = deck();
    expect(stack.children).toHaveLength(4);
    expect(front()).toBe("One");
    expect(
      [...stack.children].map((c) => (c as HTMLElement).dataset.place),
    ).toEqual(["front", "next", "after", "turned"]);
    expect(
      box.querySelector('[data-slot="card-deck-count"]')!.textContent,
    ).toBe("1 of 4");
    expect(box.querySelector("[class], [style]")).toBeNull();
  });

  it("turns with its buttons, and goes round", () => {
    const { front, press } = deck();
    press("Next card");
    expect(front()).toBe("Two");
    press("Previous card");
    press("Previous card");
    expect(front()).toBe("Four");
  });

  it("turns with the arrow keys, and keeps the focus on the front card", () => {
    const { front, link } = deck();
    link().focus();
    act(() => {
      link().dispatchEvent(
        new KeyboardEvent("keydown", {
          key: "ArrowRight",
          bubbles: true,
          cancelable: true,
        }),
      );
    });
    expect(front()).toBe("Two");
    expect(document.activeElement?.textContent).toBe("Two");
  });

  it("turns on a drag either way, without opening the card", () => {
    const { drag, front, link, onOpen, stack } = deck();
    const first = link();
    drag(-80);
    act(() => first.click());
    expect(onOpen).not.toHaveBeenCalled();
    expect(front()).toBe("Two");
    drag(80);
    expect(front()).toBe("One");
    expect(
      stack.querySelector<HTMLElement>("[data-place=front]")!.style.transform,
    ).toBe("");
  });

  it("turns on a finger's swipe as an iPhone reports it", () => {
    const { front, link, stack } = deck();
    const finger = { pointerType: "touch" };
    const at = link();
    point(at, "pointerdown", 200, finger);
    point(at, "pointermove", 180, finger);
    // The deck takes the finger from the link, which hears that as the finger leaving, with no button held.
    point(at, "pointerout", 160, { ...finger, buttons: 0 });
    point(stack, "pointermove", 120, finger);
    point(stack, "pointerup", 120, { ...finger, buttons: 0 });
    expect(front()).toBe("Two");
  });

  it("stays put when the page scrolls instead, on a short drag, and on a press that ended elsewhere", () => {
    const { drag, front, stack } = deck();
    point(stack, "pointerdown", 200, { pointerType: "touch" });
    point(stack, "pointermove", 120, { pointerType: "touch" });
    point(stack, "pointercancel", 120, { pointerType: "touch" });
    expect(front()).toBe("One");
    drag(-20);
    expect(front()).toBe("One");
    point(stack, "pointerdown", 200);
    point(stack, "pointermove", 90, { buttons: 0 });
    point(stack, "pointerup", 90);
    expect(front()).toBe("One");
    expect(stack.dataset.dragging).toBeUndefined();
  });

  it("turns on a finger's swipe that starts on a button, once", () => {
    const { box, front, press } = deck();
    const finger = { pointerType: "touch" };
    const next = box.querySelector('[aria-label="Next card"]')!;
    const slide = (by: number) => {
      point(next, "pointerdown", 300, finger);
      point(next, "pointermove", 300 + by, finger);
      point(next, "pointerup", 300 + by, { ...finger, buttons: 0 });
    };
    slide(-80);
    // The click that a browser may send after it doesn't turn a second card.
    press("Next card");
    expect(front()).toBe("Two");
    slide(80);
    expect(front()).toBe("One");
    // A tap that slipped is still a tap.
    slide(-15);
    press("Next card");
    expect(front()).toBe("Two");
  });

  it("only presses a button with a mouse", () => {
    const { box, front, stack } = deck();
    const next = box.querySelector('[aria-label="Next card"]')!;
    point(next, "pointerdown", 300);
    point(next, "pointermove", 200);
    expect(stack.dataset.dragging).toBeUndefined();
    point(next, "pointerup", 200);
    expect(front()).toBe("One");
  });

  it("opens the card on a tap", () => {
    const { drag, link, onOpen } = deck();
    drag(0);
    act(() => link().click());
    expect(onOpen).toHaveBeenCalledTimes(1);
  });

  it("is a plain card when there is only one, and nothing when there is none", () => {
    const { box } = deck(["One"]);
    expect(box.querySelector("button")).toBeNull();
    expect(box.querySelector("[data-many]")).toBeNull();
    expect(deck([]).box.innerHTML === "").toBe(true);
  });
});
