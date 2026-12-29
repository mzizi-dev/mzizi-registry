import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { closeOnSwipe, copyFrom } from "@/components/registry/n7-shell/app-nav";

describe("closeOnSwipe", () => {
  let shell: HTMLElement;
  let side: HTMLElement;
  let open: boolean;
  let stop: () => void;

  beforeEach(() => {
    document.body.innerHTML =
      '<div id="shell"><aside id="side"><a href="/a">A</a></aside><main></main></div>';
    shell = document.getElementById("shell")!;
    side = document.getElementById("side")!;
    open = true;
    // jsdom has no popovers and no layout.
    vi.spyOn(side, "matches").mockImplementation(
      (selector: string) => selector === ":popover-open" && open,
    );
    side.hidePopover = () => {
      open = false;
    };
    Object.defineProperty(side, "offsetWidth", { value: 330 });
    stop = closeOnSwipe(shell, side);
  });
  afterEach(() => stop());

  const send = (
    type: string,
    x: number,
    y: number,
    at: number,
    pointerType = "touch",
  ) => {
    const event = new MouseEvent(type, {
      bubbles: true,
      clientX: x,
      clientY: y,
    });
    Object.defineProperties(event, {
      pointerType: { value: pointerType },
      pointerId: { value: 1 },
      isPrimary: { value: true },
      timeStamp: { value: at },
    });
    side.firstElementChild!.dispatchEvent(event);
  };
  const drag = () => shell.style.getPropertyValue("--app-drag");

  it("follows the finger, and closes past a third of the width", () => {
    send("pointerdown", 300, 100, 0);
    send("pointermove", 200, 104, 400);
    expect(drag()).toBe("-100px");
    expect(shell.hasAttribute("data-dragging")).toBe(true);
    send("pointermove", 180, 104, 800);
    send("pointerup", 180, 104, 900);
    expect(open).toBe(false);
    expect(drag()).toBe("");
    expect(shell.hasAttribute("data-dragging")).toBe(false);
  });

  it("closes on a short, quick swipe, and springs back from a slow one", () => {
    send("pointerdown", 300, 100, 0);
    send("pointermove", 260, 100, 700);
    send("pointerup", 260, 100, 800);
    expect(open).toBe(true);
    send("pointerdown", 300, 100, 1000);
    send("pointermove", 260, 100, 1080);
    send("pointerup", 260, 100, 1100);
    expect(open).toBe(false);
  });

  it("leaves scrolling, a swipe to the right and a mouse alone", () => {
    for (const [x, y, pointer] of [
      [290, 40, "touch"],
      [380, 100, "touch"],
      [100, 100, "mouse"],
    ] as const) {
      send("pointerdown", 300, 100, 0, pointer);
      send("pointermove", x, y, 50, pointer);
      send("pointermove", 20, y, 80, pointer);
      expect(drag()).toBe("");
      send("pointerup", 20, y, 100, pointer);
      expect(open).toBe(true);
    }
  });

  it("does not follow the link that a swipe ends on, and follows the next press", () => {
    const click = () =>
      side.firstElementChild!.dispatchEvent(
        new MouseEvent("click", { bubbles: true, cancelable: true }),
      );
    vi.useFakeTimers();
    shell.addEventListener("click", (event) => event.preventDefault());
    const reached = vi.fn();
    side.addEventListener("click", reached);
    send("pointerdown", 300, 100, 0);
    send("pointermove", 100, 100, 100);
    send("pointerup", 100, 100, 120);
    click();
    expect(reached).not.toHaveBeenCalled();
    vi.runAllTimers();
    click();
    expect(reached).toHaveBeenCalledOnce();
    vi.useRealTimers();
  });

  it("stops when it is told to", () => {
    stop();
    send("pointerdown", 300, 100, 0);
    send("pointermove", 100, 100, 100);
    send("pointerup", 100, 100, 120);
    expect(open).toBe(true);
  });
});

describe("copyFrom", () => {
  const clipboard = (writeText: (text: string) => Promise<void>) =>
    vi.stubGlobal("navigator", { clipboard: { writeText } });
  beforeEach(() => {
    document.body.innerHTML =
      '<code id="secret">\n  abc-123\n</code><input id="field" value=" kept as it is " />';
  });
  afterEach(() => vi.unstubAllGlobals());

  it("copies an element's text without the space round it, and a field's value as it is", async () => {
    const writeText = vi.fn(async () => {});
    clipboard(writeText);
    expect(await copyFrom("secret")).toBe(true);
    expect(await copyFrom("field")).toBe(true);
    expect(writeText.mock.calls).toEqual([["abc-123"], [" kept as it is "]]);
  });

  it("selects the text where the browser refuses", async () => {
    clipboard(async () => {
      throw new Error("refused");
    });
    expect(await copyFrom("secret")).toBe(false);
    expect(window.getSelection()!.toString().trim()).toBe("abc-123");
    expect(await copyFrom("field")).toBe(false);
    expect(document.activeElement?.id).toBe("field");
  });

  it("says no for an element that is not there", async () => {
    expect(await copyFrom("gone")).toBe(false);
  });
});
