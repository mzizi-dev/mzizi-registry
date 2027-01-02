import { act } from "react";
import { renderToString } from "react-dom/server";
import { beforeEach, describe, expect, it } from "vitest";
import { useTabAddress } from "@/components/registry/n3-brand/use-tab-address";
import { renderHook } from "../helpers/render-hook";

const TABS = [{ id: "profile" }, { id: "interests" }, { id: "security" }];
const open = () => renderHook(() => useTabAddress(TABS));
const at = () => location.pathname + location.search;
/** Back takes a moment in a browser, and in jsdom too. */
const back = (how: () => void) =>
  act(
    () =>
      new Promise<void>((resolve) => {
        addEventListener("popstate", () => resolve(), { once: true });
        how();
      }),
  );

beforeEach(() => history.replaceState(null, "", "/settings"));

describe("useTabAddress", () => {
  it("shows the first tab, and the one a link names", () => {
    expect(open().result.current).toMatchObject({
      tab: "profile",
      section: null,
    });
    history.replaceState(null, "", "/settings?tab=security&section=devices");
    expect(open().result.current).toMatchObject({
      tab: "security",
      section: "devices",
    });
    history.replaceState(null, "", "/settings?tab=nothing");
    expect(open().result.current.tab).toBe("profile");
  });

  it("keeps the tab in the address, and Back returns to the one before", async () => {
    const { result } = open();
    act(() => result.current.openTab("interests"));
    expect([at(), result.current.tab]).toEqual([
      "/settings?tab=interests",
      "interests",
    ]);
    const entries = history.length;
    act(() => result.current.openTab("interests"));
    expect(history.length).toBe(entries);
    await back(() => history.back());
    expect([at(), result.current.tab]).toEqual(["/settings", "profile"]);
  });

  it("closes a section it opened by going back", async () => {
    const { result } = open();
    act(() => result.current.openSection("name"));
    expect([at(), result.current.section]).toEqual([
      "/settings?section=name",
      "name",
    ]);
    await back(() => result.current.closeSection());
    expect([at(), result.current.section]).toEqual(["/settings", null]);
  });

  it("closes a section a link opened without leaving the page", () => {
    history.replaceState(null, "", "/settings?tab=security&section=devices");
    const entries = history.length;
    const { result } = open();
    act(() => result.current.closeSection());
    expect([at(), result.current.section]).toEqual([
      "/settings?tab=security",
      null,
    ]);
    expect(history.length).toBe(entries);
  });

  it("follows the app's own router where it is given one", () => {
    const { result, rerender } = renderHook(
      ({ query }: { query: string }) =>
        useTabAddress(TABS, new URLSearchParams(query)),
      { query: "tab=interests" },
    );
    expect(result.current.tab).toBe("interests");
    rerender({ query: "tab=security&section=devices" });
    expect(result.current).toMatchObject({
      tab: "security",
      section: "devices",
    });
  });

  it("draws the first tab on a server, which has no address of its own", () => {
    const Page = () => <p>{useTabAddress(TABS).tab}</p>;
    expect(renderToString(<Page />)).toBe("<p>profile</p>");
  });
});
