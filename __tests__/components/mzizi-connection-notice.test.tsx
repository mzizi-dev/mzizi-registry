import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { ConnectionNotice } from "@/components/registry/n5-resilience/mzizi-connection-notice";

let root: Root;
let box: HTMLElement;
const say = (event: string) =>
  act(() => void window.dispatchEvent(new Event(event)));
const line = () =>
  box.querySelector<HTMLElement>('[data-slot="connection-notice-line"]')!;
const text = () =>
  box.querySelector('[data-slot="connection-notice-text"]')!.textContent;

beforeEach(() => {
  vi.useFakeTimers();
  box = document.body.appendChild(document.createElement("div"));
  root = createRoot(box);
});
afterEach(() => {
  act(() => root.unmount());
  box.remove();
  vi.useRealTimers();
});

describe("the connection notice", () => {
  it("is quiet until the connection drops, and says when it is back for five seconds", () => {
    act(() => root.render(<ConnectionNotice />));
    expect(line().hidden).toBe(true);
    say("online");
    expect(line().hidden).toBe(true);
    say("offline");
    expect(line().hidden).toBe(false);
    expect(text()).toBe("You're offline. What you see may be out of date.");
    say("online");
    expect(text()).toBe("You're back online.");
    act(() => void vi.advanceTimersByTime(5000));
    expect(line().hidden).toBe(true);
  });

  it("closes, and opens again when the app has something else to say", () => {
    act(() => root.render(<ConnectionNotice state="saved" />));
    act(() => box.querySelector("button")!.click());
    expect(line().hidden).toBe(true);
    act(() => root.render(<ConnectionNotice state="waiting" />));
    expect(line().hidden).toBe(false);
  });
});
