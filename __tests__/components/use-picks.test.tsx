import { act } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import {
  carryOver,
  usePicks,
  type PicksSource,
} from "@/components/registry/n3-brand/use-picks";
import { renderHook, until } from "../helpers/render-hook";

const KEY = "test-picks";
const load = vi.fn<() => Promise<string[]>>();
const save = vi.fn<(id: string, on: boolean) => Promise<void>>();

function open(over: Partial<PicksSource> = {}) {
  return renderHook((props: Partial<PicksSource>) =>
    usePicks({
      storageKey: KEY,
      userId: "anna",
      authLoading: false,
      isKnown: (id) => id !== "gone",
      load,
      save,
      ...over,
      ...props,
    }),
  );
}

const onDevice = () => JSON.parse(localStorage.getItem(KEY) ?? "null");

beforeEach(() => {
  const kept = new Map<string, string>();
  vi.stubGlobal("localStorage", {
    getItem: (key: string) => kept.get(key) ?? null,
    setItem: (key: string, value: string) => void kept.set(key, value),
    removeItem: (key: string) => void kept.delete(key),
    clear: () => kept.clear(),
  });
  load.mockReset().mockResolvedValue(["music"]);
  save.mockReset().mockResolvedValue();
});

describe("signed in", () => {
  it("shows the account's picks", async () => {
    const { result } = open();
    expect(result.current.loading).toBe(true);
    await until(() => expect(result.current.selected).toEqual(["music"]));
    expect(result.current.loading).toBe(false);
  });

  it("shows a pick as chosen only once it is saved", async () => {
    const { result } = open();
    await until(() => expect(result.current.loading).toBe(false));
    let saved = () => {};
    save.mockReturnValue(new Promise((resolve) => (saved = resolve)));
    let press = Promise.resolve();
    act(() => {
      press = result.current.onToggle("history", true);
    });
    expect(result.current.selected).toEqual(["music"]);
    await act(async () => {
      saved();
      await press;
    });
    expect(result.current.selected).toEqual(["music", "history"]);
  });

  it("rejects, and changes nothing, when the save failed", async () => {
    const { result } = open();
    await until(() => expect(result.current.loading).toBe(false));
    save.mockRejectedValue(new Error("503"));
    await expect(result.current.onToggle("history", true)).rejects.toThrow();
    expect(result.current.selected).toEqual(["music"]);
  });

  it("is failed, never empty, when the account could not be read", async () => {
    load.mockRejectedValueOnce(new Error("503"));
    const { result } = open();
    await until(() => expect(result.current.failed).toBe(true));
    act(() => result.current.onRetry());
    await until(() => expect(result.current.selected).toEqual(["music"]));
    expect(result.current.failed).toBe(false);
  });

  it("reads the account again when the page comes back", async () => {
    const { result } = open();
    await until(() => expect(result.current.loading).toBe(false));
    load.mockResolvedValue(["history"]);
    act(() => void document.dispatchEvent(new Event("visibilitychange")));
    await until(() => expect(result.current.selected).toEqual(["history"]));
  });

  it("tells the other open list at once", async () => {
    const a = open();
    const b = open();
    await until(() => expect(b.result.current.loading).toBe(false));
    await until(() => expect(a.result.current.loading).toBe(false));
    await act(() => a.result.current.onToggle("history", true));
    expect(b.result.current.selected).toEqual(["music", "history"]);
  });
});

describe("pressed before the list was read", () => {
  it("saves the pick, then shows the whole account and not that pick alone", async () => {
    let read = (_: string[]) => {};
    load.mockReturnValueOnce(new Promise((resolve) => (read = resolve)));
    const { result } = open();
    await until(() => expect(load).toHaveBeenCalledTimes(1));
    load.mockResolvedValue(["music", "history"]);
    await act(() => result.current.onToggle("history", true));
    expect(save.mock.calls).toEqual([["history", true]]);
    expect(result.current.selected).toEqual(["music", "history"]);
    await act(async () => read(["music"]));
    expect(result.current.selected).toEqual(["music", "history"]);
  });

  it("keeps what this device had while it is unknown who is signed in", async () => {
    localStorage.setItem(KEY, JSON.stringify(["art"]));
    const { result } = open({ userId: null, authLoading: true });
    await act(() => result.current.onToggle("history", true));
    expect(onDevice()).toEqual(["art", "history"]);
  });
});

describe("signed out", () => {
  it("keeps picks on this device and asks the server for nothing", async () => {
    const { result } = open({ userId: null });
    await until(() => expect(result.current.loading).toBe(false));
    await act(() => result.current.onToggle("history", true));
    expect(result.current.selected).toEqual(["history"]);
    expect(onDevice()).toEqual(["history"]);
    expect(load).not.toHaveBeenCalled();
    expect(save).not.toHaveBeenCalled();
  });

  it("starts from what the app kept before", async () => {
    const { result } = open({ userId: null, earlier: () => ["art", "gone"] });
    await until(() => expect(result.current.selected).toEqual(["art"]));
  });
});

describe("at sign-in", () => {
  it("adds this device's picks once, then the account rules", async () => {
    localStorage.setItem(KEY, JSON.stringify(["history", "gone"]));
    load.mockResolvedValue(["music", "history"]);
    const { result, unmount } = open();
    await until(() => expect(result.current.loading).toBe(false));
    expect(save.mock.calls).toEqual([["history", true]]);
    expect(onDevice()).toEqual([]);
    unmount();

    // Removed elsewhere since: it does not come back from this device.
    load.mockResolvedValue(["music"]);
    const again = open();
    await until(() => expect(again.result.current.selected).toEqual(["music"]));
    expect(save).toHaveBeenCalledTimes(1);
  });

  it("keeps them on the device when they could not be saved", async () => {
    localStorage.setItem(KEY, JSON.stringify(["history"]));
    save.mockRejectedValue(new Error("503"));
    const { result } = open();
    await until(() => expect(result.current.failed).toBe(true));
    expect(onDevice()).toEqual(["history"]);
  });

  it("counts an app's earlier list only when the account has none", async () => {
    const first = open({ earlier: () => ["art"] });
    await until(() => expect(first.result.current.selected).toEqual(["music"]));
    first.unmount();
    expect(save).not.toHaveBeenCalled();

    localStorage.clear();
    load.mockResolvedValue([]);
    const second = open({ earlier: () => ["art"] });
    await until(() => expect(second.result.current.selected).toEqual(["art"]));
    expect(save).toHaveBeenCalledWith("art", true);
  });

  it("saves once when two parts of the page ask together", async () => {
    localStorage.setItem(KEY, JSON.stringify(["history"]));
    const source = { storageKey: KEY, isKnown: () => true, save };
    expect(await Promise.all([carryOver(source), carryOver(source)])).toEqual([
      1, 1,
    ]);
    expect(save).toHaveBeenCalledTimes(1);
  });
});
