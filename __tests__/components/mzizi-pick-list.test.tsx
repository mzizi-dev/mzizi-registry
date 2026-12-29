/**
 * The list "/" opens: what is a "/word", what a pick takes away, which keys the
 * list keeps from the message box, and that a list drawn from a script is the
 * list the component draws.
 */
import { createRoot, type Root } from "react-dom/client";
import { act, useState } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { MessageBox } from "@/components/ui/mzizi-message-box";
import { PickList } from "@/components/ui/mzizi-pick-list";
import {
  fillPicks,
  typedPick,
  type PickItem,
} from "@/lib/mzizi-pick-list-control";

const items = [
  {
    value: "law",
    label: "Zimbabwe law",
    about: "Acts and taxes",
    group: "Skills",
  },
  {
    value: "farm",
    label: "Café farm",
    group: "Skills",
    hint: "On",
    find: "maize",
  },
  { value: "all", label: "All plugins" },
];

describe("typedPick", () => {
  it.each([
    ["/", 1, { at: 0, word: "" }],
    ["Rates /zi", 9, { at: 6, word: "zi" }],
    ["a/b", 3, null],
    ["https://x", 9, null],
    ["/law now", 8, null],
    ["", 0, null],
  ])("%j", (text, cursor, want) => {
    expect(typedPick(text, cursor, "/")).toEqual(want);
  });
});

describe("in a message box", () => {
  let host: HTMLDivElement;
  let root: Root;
  const sent = vi.fn();
  const picked = vi.fn();
  function Chat({ more = [] }: { more?: PickItem[] }) {
    const [value, setValue] = useState("");
    return (
      <MessageBox
        id="q"
        label="Message"
        value={value}
        onValueChange={setValue}
        onSend={sent}
        picks={
          <PickList
            id="p"
            label="Skills"
            field="q"
            trigger="/"
            items={[...items, ...more]}
            onPick={picked}
          />
        }
      />
    );
  }
  const q = () => host.querySelector("textarea")!;
  const list = () => host.querySelector<HTMLElement>("#p")!;
  const names = () =>
    [...list().querySelectorAll('[role="option"]:not([hidden])')].map(
      (o) => (o as HTMLElement).dataset.value,
    );
  const type = (text: string) =>
    act(() => {
      q().setRangeText(text, 0, q().value.length, "end");
      q().dispatchEvent(new Event("input", { bubbles: true }));
    });
  const press = (key: string, more: KeyboardEventInit = {}) =>
    act(() => {
      q().dispatchEvent(
        new KeyboardEvent("keydown", {
          key,
          bubbles: true,
          cancelable: true,
          ...more,
        }),
      );
    });

  beforeEach(() => {
    vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
    Element.prototype.scrollIntoView ??= () => {};
    sent.mockClear();
    picked.mockClear();
    host = document.body.appendChild(document.createElement("div"));
    root = createRoot(host);
    act(() => root.render(<Chat />));
  });
  afterEach(() => {
    act(() => root.unmount());
    host.remove();
    vi.unstubAllGlobals();
  });

  it("opens on a slash, narrows without accents, and closes when nothing matches", () => {
    expect(list().hidden).toBe(true);
    type("Hi /");
    expect(names()).toEqual(["law", "farm", "all"]);
    expect(q().getAttribute("aria-activedescendant")).toBe("p-0");
    type("Hi /cafe");
    expect(names()).toEqual(["farm"]);
    type("Hi /maize");
    expect(names()).toEqual(["farm"]);
    type("Hi /zzz");
    expect(list().hidden).toBe(true);
    expect(q().hasAttribute("aria-activedescendant")).toBe(false);
  });

  it("Enter picks, takes only the /word and does not send", () => {
    type("Hi /");
    press("ArrowDown");
    press("Enter");
    expect(picked).toHaveBeenCalledWith("farm");
    expect(q().value).toBe("Hi ");
    expect(sent).not.toHaveBeenCalled();
    expect(list().hidden).toBe(true);
    press("Enter");
    expect(sent).toHaveBeenCalledWith("Hi");
  });

  it("Escape closes it and keeps the words, until that slash is gone", () => {
    type("Hi /l");
    press("Escape");
    expect(list().hidden).toBe(true);
    type("Hi /la");
    expect(list().hidden).toBe(true);
    type("Hi");
    type("Hi /");
    expect(list().hidden).toBe(false);
  });

  it("an Enter that picks a word in a keyboard neither picks nor sends", () => {
    type("Hi /");
    press("Enter", { keyCode: 229 });
    expect(picked).not.toHaveBeenCalled();
    expect(sent).not.toHaveBeenCalled();
  });

  it("says how many there are, and new items leave the person where they are", () => {
    type("Hi /");
    const said = () =>
      host.querySelector('[data-slot="pick-status"]')!.textContent;
    expect(said()).toBe("Skills: 3");
    press("ArrowDown");
    act(() => root.render(<Chat more={[{ value: "new", label: "New" }]} />));
    expect(said()).toBe("Skills: 4");
    expect(q().getAttribute("aria-activedescendant")).toBe("p-1");
    press("ArrowLeft");
    expect(list().hidden).toBe(true);
    expect(said()).toBe("");
  });

  it("gives the keys back when the list is gone and the field stays", () => {
    type("Hi /");
    const gone = list();
    const parent = gone.parentElement!;
    const next = gone.nextSibling;
    gone.remove();
    press("Enter");
    expect(sent).toHaveBeenCalledWith("Hi /");
    parent.insertBefore(gone, next);
  });

  it("a list drawn from a script is the list the component draws", () => {
    const made = document.createElement("div");
    made.id = "p";
    fillPicks(made, items);
    type("");
    expect(made.children).toHaveLength(2);
    [...made.children].forEach((group, i) =>
      expect(group.isEqualNode(list().children[i]!)).toBe(true),
    );
  });
});

describe("a message box that may not send", () => {
  it("keeps the words while busy, and when the app says no", () => {
    vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
    const host = document.body.appendChild(document.createElement("div"));
    const root = createRoot(host);
    const send = vi.fn(() => false);
    const draw = (busy: boolean) =>
      act(() =>
        root.render(
          <MessageBox
            id="b"
            label="Message"
            value="Hi"
            busy={busy}
            onSend={send}
          />,
        ),
      );
    draw(true);
    act(() => host.querySelector("form")!.requestSubmit());
    expect(send).not.toHaveBeenCalled();
    draw(false);
    act(() => host.querySelector("form")!.requestSubmit());
    expect(send).toHaveBeenCalledWith("Hi");
    expect(host.querySelector("textarea")!.value).toBe("Hi");
    act(() => root.unmount());
    host.remove();
    vi.unstubAllGlobals();
  });
});
