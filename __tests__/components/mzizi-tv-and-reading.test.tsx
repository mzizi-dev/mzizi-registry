/**
 * The TV menu, Settings on a TV, the arrow keys under both, and the reading page. A remote has four arrows, OK and Back, so
 * these tests press nothing else.
 */
import * as React from "react";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { moveFocus } from "@/components/registry/n2-primitives/use-remote-navigation";
import {
  MziziPageSection,
  MziziReadingPage,
} from "@/components/registry/n6-pages/mzizi-reading-page";
import {
  DeviceList,
  InterestPicker,
  ThemeChoice,
} from "@/components/registry/n13-identity/mzizi-profile-parts";
import { MziziTvSettings } from "@/components/registry/n13-identity/mzizi-tv-settings";
import {
  MziziTvNav,
  type MziziTvNavProps,
} from "@/components/registry/n7-shell/mzizi-tv-nav";

const mounted: Root[] = [];
function render(ui: React.ReactElement) {
  const box = document.body.appendChild(document.createElement("div"));
  const root = createRoot(box);
  mounted.push(root);
  act(() => root.render(ui));
  return {
    box,
    rerender: (next: React.ReactElement) => act(() => root.render(next)),
  };
}
/** One press of a key. OK on a control that nothing held back is a click, as in a browser. */
function press(key: string) {
  const at = document.activeElement ?? document.body;
  const down = new KeyboardEvent("keydown", {
    key,
    bubbles: true,
    cancelable: true,
  });
  act(() => {
    at.dispatchEvent(down);
    if (key === "Enter" && !down.defaultPrevented) (at as HTMLElement).click();
    at.dispatchEvent(
      new KeyboardEvent("keyup", { key, bubbles: true, cancelable: true }),
    );
  });
  return down;
}
const here = () => document.activeElement?.textContent;
const wait = (ms: number) => act(() => vi.advanceTimersByTime(ms));

beforeEach(() => vi.useFakeTimers());
afterEach(() => {
  for (const root of mounted.splice(0)) act(() => root.unmount());
  document.body.innerHTML = "";
  vi.useRealTimers();
});

const Dot = () => <svg />;
const item = (id: string, onSelect?: () => void) => ({
  id: id.toLowerCase(),
  label: id,
  icon: Dot,
  onSelect,
});
function tv(props: Partial<MziziTvNavProps> = {}) {
  return (
    <MziziTvNav
      items={[item("Home"), item("Family"), item("Call")]}
      sidebarItems={[item("Profile"), item("Home"), item("Help")]}
      activeId="home"
      {...props}
    />
  );
}
const nav = (box: Element) =>
  box.querySelector<HTMLElement>('[data-slot="mzizi-tv-nav"]')!;
const sidebar = (box: Element) =>
  box.querySelector<HTMLElement>('[data-slot="tv-nav-sidebar"]')!;

describe("mzizi-tv-nav", () => {
  it("starts on the current section and moves along the bar", () => {
    render(tv());
    expect(here()).toBe("Home");
    press("ArrowRight");
    expect(here()).toBe("Family");
    press("ArrowRight");
    press("ArrowRight");
    expect(here()).toBe("Call");
  });

  it("opens the sidebar past the left end, on the current section, and right closes it", () => {
    const onSidebarChange = vi.fn();
    const { box } = render(tv({ onSidebarChange }));
    expect(sidebar(box).dataset.state).toBe("closed");
    press("ArrowLeft");
    expect(sidebar(box).dataset.state).toBe("open");
    expect(sidebar(box).contains(document.activeElement)).toBe(true);
    expect(here()).toBe("Home");
    press("ArrowUp");
    expect(here()).toBe("Profile");
    press("ArrowRight");
    expect(sidebar(box).dataset.state).toBe("closed");
    expect(here()).toBe("Home");
    expect(onSidebarChange.mock.calls).toEqual([[true], [false]]);
  });

  it("closes the sidebar with Back, and leaves Back alone when it is closed", () => {
    const { box } = render(tv());
    press("ArrowLeft");
    expect(press("GoBack").defaultPrevented).toBe(true);
    expect(sidebar(box).dataset.state).toBe("closed");
    expect(press("GoBack").defaultPrevented).toBe(false);
  });

  it.each(["Enter", "ArrowRight", "Escape"])(
    "fades after ten seconds, and %s then only brings the bar back",
    (key) => {
      const open = vi.fn();
      const seen = vi.fn();
      const { box } = render(
        tv({ items: [item("Home", open), item("Family")] }),
      );
      window.addEventListener("keydown", seen);
      wait(9_999);
      expect(nav(box).dataset.idle).toBeUndefined();
      wait(1);
      expect(nav(box).dataset.idle).toBe("true");
      press(key);
      expect(nav(box).dataset.idle).toBeUndefined();
      expect(open).not.toHaveBeenCalled();
      expect(seen).not.toHaveBeenCalled();
      expect(here()).toBe("Home");
      press("Enter");
      expect(open).toHaveBeenCalledTimes(1);
      window.removeEventListener("keydown", seen);
    },
  );

  it("counts the ten seconds from the last key, and goes back to the current section", () => {
    const onIdleChange = vi.fn();
    const { box } = render(tv({ onIdleChange }));
    wait(8_000);
    press("ArrowRight");
    wait(8_000);
    expect(nav(box).dataset.idle).toBeUndefined();
    expect(here()).toBe("Family");
    wait(2_000);
    expect(nav(box).dataset.idle).toBe("true");
    expect(here()).toBe("Home");
    expect(onIdleChange.mock.calls).toEqual([[true]]);
  });

  it("closes an open sidebar when it fades", () => {
    const { box } = render(tv());
    press("ArrowLeft");
    wait(10_000);
    expect(sidebar(box).dataset.state).toBe("closed");
  });

  it("does not fade while someone types, and keeps their keys", () => {
    const { box } = render(
      tv({
        children: (
          <div data-remote-row="">
            <input defaultValue="Harare" />
          </div>
        ),
      }),
    );
    const input = box.querySelector("input")!;
    act(() => input.focus());
    input.setSelectionRange(3, 3);
    expect(press("ArrowLeft").defaultPrevented).toBe(false);
    wait(60_000);
    expect(nav(box).dataset.idle).toBeUndefined();
    expect(document.activeElement).toBe(input);
  });

  it("goes between the screen's own rows and the bar", () => {
    render(tv({ children: <button data-remote-row="">Play</button> }));
    press("ArrowUp");
    expect(here()).toBe("Play");
    press("ArrowDown");
    expect(here()).toBe("Home");
  });

  it("reaches the bar and the sidebar past a screen with columns of its own", () => {
    const { box } = render(
      tv({
        children: (
          <>
            <div data-remote-column="alone">
              <button data-remote-row="">Side</button>
            </div>
            <div data-remote-column="">
              <button data-remote-row="">Top</button>
              <button data-remote-row="">Low</button>
            </div>
          </>
        ),
      }),
    );
    press("ArrowUp");
    expect(here()).toBe("Low");
    press("ArrowLeft");
    expect(here()).toBe("Side");
    press("ArrowRight");
    expect(here()).toBe("Top");
    press("ArrowDown");
    press("ArrowDown");
    expect(here()).toBe("Home");
    press("ArrowLeft");
    expect(sidebar(box).dataset.state).toBe("open");
    press("ArrowRight");
    expect(sidebar(box).dataset.state).toBe("closed");
    expect(here()).toBe("Home");
  });

  it("gives the remote away while paused, and takes it back after", () => {
    const { box, rerender } = render(tv({ paused: true }));
    expect(document.activeElement).toBe(document.body);
    expect(press("ArrowRight").defaultPrevented).toBe(false);
    wait(60_000);
    expect(nav(box).dataset.idle).toBeUndefined();
    rerender(tv());
    expect(here()).toBe("Home");
  });

  it("lets a control on the screen use the arrows first", () => {
    render(
      tv({
        children: (
          <button data-remote-row="" onKeyDown={(e) => e.preventDefault()}>
            Tabs
          </button>
        ),
      }),
    );
    press("ArrowUp");
    expect(here()).toBe("Tabs");
    press("ArrowDown");
    expect(here()).toBe("Tabs");
  });

  it("never leaves the remote with no place", () => {
    render(tv());
    act(() => (document.activeElement as HTMLElement).blur());
    press("ArrowRight");
    expect(here()).toBe("Home");
  });

  it("keeps the bar when hideAfter is 0", () => {
    const { box } = render(tv({ hideAfter: 0 }));
    wait(600_000);
    expect(nav(box).dataset.idle).toBeUndefined();
  });
});

describe("moveFocus", () => {
  function panel(html: string) {
    const box = document.body.appendChild(document.createElement("div"));
    box.innerHTML = html;
    return box;
  }
  const focus = (box: Element, id: string) =>
    box.querySelector<HTMLElement>(`#${id}`)!.focus();

  it("keeps to the same spot in a grid, and to the end of a shorter row", () => {
    const box = panel(`<div data-remote-grid>
      <div data-remote-row><button id="a1"></button><button id="a2"></button><button id="a3"></button></div>
      <div data-remote-row><button id="b1"></button><button id="b2"></button></div></div>`);
    focus(box, "a2");
    moveFocus(box, "ArrowDown");
    expect(document.activeElement?.id).toBe("b2");
    focus(box, "a3");
    moveFocus(box, "ArrowDown");
    expect(document.activeElement?.id).toBe("b2");
  });

  it("lands on the chosen control of a row, and skips a row with nothing to press", () => {
    const box = panel(`<button id="a" data-remote-row></button>
      <div data-remote-row><button disabled></button></div>
      <div data-remote-row><button id="c"></button><button id="d" aria-pressed="true"></button></div>`);
    focus(box, "a");
    moveFocus(box, "ArrowDown");
    expect(document.activeElement?.id).toBe("d");
  });

  it("swaps left and right on a right-to-left page", () => {
    const box = panel(
      `<div data-remote-row><button id="a"></button><button id="b"></button></div>`,
    );
    box.style.direction = "rtl";
    focus(box, "a");
    moveFocus(box, "ArrowLeft");
    expect(document.activeElement?.id).toBe("b");
  });

  it("never holds the remote in a field: up and down go on", () => {
    for (const field of [
      "email",
      "number",
      "date",
      "text",
      "submit",
      "range",
    ]) {
      const box = panel(
        `<input id="a" type="${field}" data-remote-row><button id="b" data-remote-row></button>`,
      );
      focus(box, "a");
      expect(moveFocus(box, "ArrowDown")).toBe(true);
      expect(document.activeElement?.id, field).toBe("b");
      box.remove();
    }
  });

  it("goes on from a list once its last choice is reached", () => {
    const box = panel(
      `<select id="a" data-remote-row><option>1<option>2</select><button id="b" data-remote-row></button>`,
    );
    focus(box, "a");
    expect(moveFocus(box, "ArrowDown")).toBe(false);
    box.querySelector("select")!.selectedIndex = 1;
    expect(moveFocus(box, "ArrowDown")).toBe(true);
    expect(document.activeElement?.id).toBe("b");
  });

  it("goes on from a list whose placeholder cannot be chosen", () => {
    const box = panel(
      `<button id="b" data-remote-row></button><select id="a" data-remote-row><option disabled>Choose<option selected>1<option>2</select>`,
    );
    focus(box, "a");
    expect(moveFocus(box, "ArrowUp")).toBe(true);
    expect(document.activeElement?.id).toBe("b");
  });

  it("follows the text's own direction in a field", () => {
    const box = panel(
      `<div data-remote-row><input id="a" value="سلام"><button id="b"></button></div>`,
    );
    box.style.direction = "rtl";
    focus(box, "a");
    const field = box.querySelector("input")!;
    field.setSelectionRange(0, 0);
    expect(moveFocus(box, "ArrowLeft")).toBe(false);
    field.setSelectionRange(4, 4);
    expect(moveFocus(box, "ArrowLeft")).toBe(true);
    expect(document.activeElement?.id).toBe("b");
  });

  it("passes over a control that is not drawn", () => {
    const box =
      panel(`<div data-remote-row><button id="a"></button><input type="file" hidden><button id="b"></button></div>
      <div data-remote-row style="display:none"><button></button></div>
      <button id="c" data-remote-row></button>`);
    focus(box, "a");
    moveFocus(box, "ArrowRight");
    expect(document.activeElement?.id).toBe("b");
    moveFocus(box, "ArrowDown");
    expect(document.activeElement?.id).toBe("c");
  });

  it("moves the cursor in an editable text first, and leaves at its end", () => {
    const box = panel(
      `<div data-remote-row><div id="a" contenteditable="true" tabindex="0">Mhoro</div><button id="b"></button></div>`,
    );
    focus(box, "a");
    const text = box.querySelector("#a")!.firstChild!;
    getSelection()!.collapse(text, 2);
    expect(moveFocus(box, "ArrowRight")).toBe(false);
    getSelection()!.collapse(text, 5);
    expect(moveFocus(box, "ArrowRight")).toBe(true);
    expect(document.activeElement?.id).toBe("b");
  });

  it("leaves a slider its arrows, and every other key alone", () => {
    const box = panel(`<input id="a" type="range" data-remote-row>`);
    focus(box, "a");
    expect(moveFocus(box, "ArrowRight")).toBe(false);
    expect(moveFocus(box, "a")).toBe(false);
  });
});

describe("mzizi-reading-page", () => {
  it("has one title, a way back that is a link, and named sections", () => {
    const { box } = render(
      <MziziReadingPage
        title="Install the app"
        intro={<p>Two steps.</p>}
        back={{ label: "Help", href: "/help" }}
        header={<div>Header</div>}
        nav={<nav>Menu</nav>}
      >
        <MziziPageSection title="On a phone">Open the shop.</MziziPageSection>
      </MziziReadingPage>,
    );
    expect(box.querySelectorAll("h1")).toHaveLength(1);
    expect(box.querySelector("main h1")!.textContent).toBe("Install the app");
    expect(
      box.querySelector('[data-slot="page-body-back"]')!.getAttribute("href"),
    ).toBe("/help");
    const section = box.querySelector("section")!;
    expect(
      box.querySelector(`[id="${section.getAttribute("aria-labelledby")}"]`)!
        .textContent,
    ).toBe("On a phone");
    expect(
      box.querySelector('[data-slot="mzizi-reading-page"][data-nav]'),
    ).not.toBeNull();
  });

  it("can go back with an action, and leaves room for no menu when there is none", () => {
    const onSelect = vi.fn();
    const { box } = render(
      <MziziReadingPage title="Privacy" back={{ label: "Back", onSelect }} />,
    );
    act(() =>
      box
        .querySelector<HTMLElement>('button[data-slot="page-body-back"]')!
        .click(),
    );
    expect(onSelect).toHaveBeenCalledTimes(1);
    expect(box.querySelector("[data-nav]")).toBeNull();
  });
});

describe("mzizi-tv-settings", () => {
  const onClose = vi.fn();
  const onTheme = vi.fn();
  function Settings({ start = "theme" }: { start?: string }) {
    const [section, setSection] = React.useState(start);
    return (
      <MziziTvSettings
        sections={[
          { id: "theme", label: "Theme", icon: Dot, description: "On this TV" },
          { id: "devices", label: "Devices", icon: Dot },
          { id: "interests", label: "Interests", icon: Dot },
        ]}
        activeSection={section}
        onSectionChange={setSection}
        onClose={onClose}
      >
        {section === "theme" && (
          <ThemeChoice value="light" onValueChange={onTheme} />
        )}
        {section === "devices" && (
          <DeviceList
            devices={[
              { id: "tv", name: "This TV", current: true },
              { id: "phone", name: "Phone" },
              { id: "tablet", name: "Tablet" },
            ]}
            onSignOut={() => {}}
          />
        )}
        {section === "interests" && (
          <div data-remote-row="">
            <InterestPicker
              interests={[
                { id: "a", label: "Farming" },
                { id: "b", label: "Music" },
              ]}
              onToggle={() => {}}
            />
            <button type="button">Done</button>
          </div>
        )}
      </MziziTvSettings>
    );
  }
  beforeEach(() => {
    onClose.mockClear();
    onTheme.mockClear();
  });
  const heading = (box: Element) => box.querySelector("h2")?.textContent;
  const label = () =>
    document.activeElement?.getAttribute("aria-label") ?? here();

  it("starts on the section shown, and shows each one on the way past it", () => {
    const { box } = render(<Settings start="devices" />);
    expect(here()).toBe("Devices");
    press("ArrowUp");
    expect(heading(box)).toBe("Theme");
    expect(box.textContent).toContain("On this TV");
    press("ArrowDown");
    press("ArrowDown");
    expect(heading(box)).toBe("Interests");
  });

  it("goes into a section row by row, and comes back to its name", () => {
    render(<Settings start="devices" />);
    press("ArrowRight");
    expect(label()).toBe("Sign out Phone");
    press("ArrowDown");
    expect(label()).toBe("Sign out Tablet");
    press("ArrowLeft");
    expect(here()).toBe("Devices");
  });

  it("reaches Close above the first section", () => {
    render(<Settings />);
    press("ArrowUp");
    expect(here()).toBe("Close");
    press("Enter");
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("chooses a theme with OK, which a browser does not do for a radio button", () => {
    render(<Settings />);
    press("ArrowRight");
    expect((document.activeElement as HTMLInputElement).value).toBe("light");
    press("ArrowRight");
    press("Enter");
    expect(onTheme.mock.calls).toEqual([["dark"]]);
  });

  it("closes with Back, and focus goes back to where it was", () => {
    const { rerender, box } = render(<button type="button">Open</button>);
    box.querySelector("button")!.focus();
    const page = render(<Settings />);
    expect(press("GoBack").defaultPrevented).toBe(true);
    expect(onClose).toHaveBeenCalledTimes(1);
    page.rerender(<></>);
    expect(here()).toBe("Open");
    rerender(<></>);
  });

  it("leaves the keys to a dialog that is open over it", () => {
    render(<Settings />);
    const { box } = render(<button type="button">Sure?</button>);
    box.querySelector("button")!.focus();
    press("GoBack");
    press("ArrowDown");
    expect(onClose).not.toHaveBeenCalled();
    expect(here()).toBe("Sure?");
  });

  it("shows the first section for an address that names none", () => {
    const { box } = render(<Settings start="nothing" />);
    expect(heading(box)).toBe("Theme");
    expect(here()).toBe("Theme");
  });

  it("is not held by a row that an app put around a part's own rows", () => {
    const { box } = render(
      <div>
        <div data-remote-row="">
          <DeviceList
            devices={[
              { id: "a", name: "A" },
              { id: "b", name: "B" },
            ]}
            onSignOut={() => {}}
          />
        </div>
        <button type="button" data-remote-row="">
          After
        </button>
      </div>,
    );
    const panel = box.firstElementChild as HTMLElement;
    panel.querySelector("button")!.focus();
    act(() => void moveFocus(panel, "ArrowDown"));
    expect(label()).toBe("Sign out B");
    act(() => void moveFocus(panel, "ArrowDown"));
    expect(here()).toBe("After");
  });
});
