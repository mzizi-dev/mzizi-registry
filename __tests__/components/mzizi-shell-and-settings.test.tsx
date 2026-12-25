import * as React from "react";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

let path = "/events/42";
vi.mock("next/navigation", () => ({ usePathname: () => path }));

import {
  SettingsRow,
  SettingsSection,
  SettingsSwitchRow,
} from "@/components/registry/n2-primitives/settings-layout";
import {
  SidebarProvider,
  useSidebar,
} from "@/components/registry/n2-primitives/sidebar";
import { DashboardLayout } from "@/components/registry/n6-pages/mzizi-dashboard-layout";
import { MziziBottomNav } from "@/components/registry/n7-shell/mzizi-bottom-nav";
import { TooltipProvider } from "@/components/ui/tooltip";
import { MziziSidebar } from "@/components/registry/n7-shell/mzizi-sidebar";
import { MziziHeader } from "@/components/registry/n7-shell/mzizi-header";
import { Calendar, House } from "@/lib/icons";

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
const press = (el: Element) => act(() => (el as HTMLElement).click());
const byText = (box: Element, tag: string, text: string) =>
  [...box.querySelectorAll(tag)].find((e) => e.textContent === text)!;

beforeEach(() => {
  vi.stubGlobal("matchMedia", () => ({
    matches: false,
    addEventListener() {},
    removeEventListener() {},
  }));
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe() {}
      unobserve() {}
      disconnect() {}
    },
  );
});
afterEach(() => {
  for (const root of mounted.splice(0)) act(() => root.unmount());
  vi.unstubAllGlobals();
  document.body.innerHTML = "";
});

const icons = {
  search: { href: "/search" },
  action: { icon: Calendar, label: "Create event", href: "/new" },
  profile: { href: "/me", unread: 3 },
};
const items = [
  { id: "home", label: "Home", href: "/", icon: House },
  { id: "events", label: "Events", href: "/events", icon: Calendar },
];

describe("MziziHeader", () => {
  it("draws search, the product's own action and profile, in that order", () => {
    const { box } = render(
      <MziziHeader appName="Events" sidebarTrigger="never" icons={icons} />,
    );
    const group = box.querySelector('[data-slot="mzizi-header-icons"]')!;
    expect(
      [...group.children].map((e) => e.getAttribute("aria-label")),
    ).toEqual(["Search", "Create event", "Profile, 3 unread"]);
    expect(
      group.querySelectorAll('[data-slot="mzizi-header-unread"]'),
    ).toHaveLength(1);
  });

  it("has no built-in sections, and marks the one shown", () => {
    const { box, rerender } = render(
      <MziziHeader appName="Events" sidebarTrigger="never" />,
    );
    expect(box.querySelector("nav")).toBeNull();
    rerender(
      <MziziHeader
        sidebarTrigger="never"
        navItems={[
          { label: "Home", href: "/" },
          { label: "Events", href: "/events" },
        ]}
      />,
    );
    const current = box.querySelectorAll('[aria-current="page"]');
    expect([...current].map((e) => e.textContent)).toEqual(["Events"]);
  });

  it("draws the mineral strip only when asked", () => {
    const { box, rerender } = render(<MziziHeader sidebarTrigger="never" />);
    expect(box.querySelector('[data-slot="mineral-strip"]')).toBeNull();
    rerender(<MziziHeader sidebarTrigger="never" mineralStrip />);
    expect(box.querySelector('[data-slot="mineral-strip"]')).not.toBeNull();
  });

  it("shows the short name, and keeps the whole name on the home link", () => {
    const { box, rerender } = render(
      <MziziHeader
        appName="Bundu Family"
        shortName="Family"
        sidebarTrigger="never"
      />,
    );
    const home = box.querySelector("a")!;
    expect(home.textContent).toBe("Family");
    expect(home.getAttribute("aria-label")).toBe("Bundu Family home");
    rerender(<MziziHeader appName="Events" sidebarTrigger="never" />);
    expect(home.textContent).toBe("Events");
    expect(home.hasAttribute("aria-label")).toBe(false);
  });

  it("takes the page's surface once the page has scrolled", () => {
    const { box } = render(
      <MziziHeader
        appName="Events"
        scrollTitle="Today"
        sidebarTrigger="never"
      />,
    );
    const header = box.querySelector("header")!;
    expect(header.dataset.scrolled).toBeUndefined();
    vi.stubGlobal("scrollY", 100);
    act(() => void window.dispatchEvent(new Event("scroll")));
    expect(header.dataset.scrolled).toBe("true");
    expect(header.textContent).toContain("Today");
  });
});

describe("MziziBottomNav", () => {
  it("floats by default, on a solid strip, and marks the current page", () => {
    const { box, rerender } = render(<MziziBottomNav items={items} />);
    const nav = () => box.querySelector("nav")!;
    expect(nav().dataset.variant).toBe("floating");
    // No fade: a solid strip in the page's own colour, drawn by the nav itself.
    expect(box.querySelector('[data-slot="mzizi-bottom-nav-fade"]')).toBeNull();
    expect(nav().classList.contains("before:bg-background")).toBe(true);
    expect(nav().querySelector('[aria-current="page"]')!.textContent).toBe(
      "Events",
    );
    rerender(<MziziBottomNav items={items} variant="docked" />);
    expect(nav().dataset.variant).toBe("docked");
    expect(nav().classList.contains("before:bg-background")).toBe(false);
  });

  it("marks no item while the page has no address yet", () => {
    path = null as unknown as string;
    const { box } = render(<MziziBottomNav items={items} />);
    expect(box.querySelectorAll("nav a")).toHaveLength(items.length);
    expect(box.querySelector("[aria-current]")).toBeNull();
  });

  it("stands in the page's flow when asked, with no fade over the page", () => {
    const { box } = render(<MziziBottomNav items={items} inFlow />);
    const nav = box.querySelector("nav")!;
    expect(nav.classList.contains("fixed")).toBe(false);
    expect(nav.classList.contains("relative")).toBe(true);
    expect(box.querySelector('[data-slot="mzizi-bottom-nav-fade"]')).toBeNull();
  });

  it("keeps each item's name when its label is hidden", () => {
    const { box } = render(
      <MziziBottomNav
        items={items}
        showLabels={false}
        middle={<b>Harare</b>}
      />,
    );
    const nav = box.querySelector("nav")!;
    expect(
      [...nav.querySelectorAll("a")].map((a) => a.getAttribute("aria-label")),
    ).toEqual(["Home", "Events"]);
    const pill = nav.querySelector('[data-slot="mzizi-bottom-nav-group"]')!;
    expect(pill.children[1].textContent).toBe("Harare");
    // Beside the page's own controls, an item keeps to its own width.
    expect(nav.querySelector("a")!.classList.contains("flex-1")).toBe(false);
  });

  it("gives up to four items equal slots, and on the floating bar puts a fifth outside the pill", () => {
    const five = ["a", "b", "c", "d", "e"].map((id) => ({
      ...items[0],
      id,
      href: `/${id}`,
    }));
    for (const n of [2, 3, 4, 5])
      for (const variant of ["floating", "docked"] as const) {
        const { box } = render(
          <MziziBottomNav items={five.slice(0, n)} variant={variant} />,
        );
        const links = [...box.querySelectorAll("nav a")];
        expect(links).toHaveLength(n);
        const outside = variant === "floating" && n === 5;
        const shared = outside ? links.slice(0, 4) : links;
        expect(shared.every((a) => a.classList.contains("flex-1"))).toBe(true);
        // A long name widens its own slot a little; the others give way.
        expect(shared.every((a) => a.classList.contains("min-w-fit"))).toBe(true);
        if (outside) {
          const fifth = links[4]!;
          expect(fifth.hasAttribute("data-aside")).toBe(true);
          expect(fifth.closest('[data-slot="mzizi-bottom-nav-group"]')).toBeNull();
          // Its icon only; its name stays in the link for a screen reader.
          expect(fifth.querySelector("span")!.classList.contains("sr-only")).toBe(true);
        } else {
          expect(box.querySelector("[data-aside]")).toBeNull();
        }
      }
  });

  it("fills the fifth place with the muted disc when it is the current page", () => {
    const five = ["a", "b", "c", "d", "e"].map((id) => ({
      ...items[0],
      id,
      href: `/${id}`,
    }));
    const fifth = (activeId: string) =>
      render(
        <MziziBottomNav items={five} activeId={activeId} />,
      ).box.querySelector("[data-aside]")!;
    const current = fifth("e");
    expect(current.getAttribute("aria-current")).toBe("page");
    expect(current.classList.contains("bg-muted")).toBe(true);
    expect(current.classList.contains("bg-card")).toBe(false);
    expect(current.className).toContain("shadow-[inset_");
    expect(fifth("a").classList.contains("bg-card")).toBe(true);
  });
});

describe("DashboardLayout", () => {
  it("has one main landmark, and keeps the page clear of the bottom menu", () => {
    const { box } = render(
      <DashboardLayout
        appName="Events"
        icons={icons}
        bottomNav={items}
        sidebarSections={[{ label: "Your day", items }]}
      >
        <p>Page</p>
      </DashboardLayout>,
    );
    expect(box.querySelectorAll("main, [role=main]")).toHaveLength(1);
    const target = box.querySelector("#main-content")!;
    expect(box.querySelector("main")!.contains(target)).toBe(true);
    expect(target.className).toContain("6rem");
    expect(box.textContent).not.toContain("v4.0.1");
  });
});

describe("brand and sidebar", () => {
  const sections = [
    { label: "Main", items: [{ label: "Today", href: "/today", icon: House }] },
  ];
  const layout = (extra = {}) => (
    <DashboardLayout appName="News" sidebarSections={sections} {...extra}>
      Hello
    </DashboardLayout>
  );
  const drawer = () => document.querySelector('[data-mobile="true"]');

  it("draws the brand's own mark in the header and the sidebar", () => {
    const { box } = render(layout({ brand: "mukoko" }));
    for (const slot of ["mzizi-header-logo", "mzizi-sidebar-logo"]) {
      const src = box
        .querySelector(`[data-slot="${slot}"] img`)!
        .getAttribute("src");
      expect(src).toContain("mukoko-icon");
    }
  });

  it("slides over the page when asked, and closes on moving to another page", () => {
    path = "/events";
    const { box, rerender } = render(layout({ sidebar: "over" }));
    expect(drawer()).toBeNull();
    press(box.querySelector('[data-slot="sidebar-trigger"]')!);
    expect(drawer()!.textContent).toContain("Today");
    path = "/today";
    rerender(layout({ sidebar: "over", version: "2" }));
    expect(drawer()?.getAttribute("data-state") ?? "closed").toBe("closed");
  });

  it("lets only the inner of two sidebars answer the shortcut, every time", () => {
    const State = ({ id }: { id: string }) => (
      <i id={id}>{String(useSidebar().open)}</i>
    );
    render(
      <SidebarProvider>
        <State id="outer" />
        <SidebarProvider>
          <State id="inner" />
        </SidebarProvider>
      </SidebarProvider>,
    );
    const read = () =>
      ["outer", "inner"].map((id) => document.getElementById(id)!.textContent);
    for (const inner of ["false", "true", "false"]) {
      act(() => {
        window.dispatchEvent(
          new KeyboardEvent("keydown", {
            key: "b",
            ctrlKey: true,
            cancelable: true,
          }),
        );
      });
      expect(read()).toEqual(["true", inner]);
    }
  });

  it("stays open when it is first loaded by opening the menu", () => {
    path = "/events";
    const Late = () => {
      const { openMobile, setOpenMobile } = useSidebar();
      return (
        <>
          <button onClick={() => setOpenMobile(true)}>Menu</button>
          {openMobile && (
            <TooltipProvider>
              <MziziSidebar sections={sections} />
            </TooltipProvider>
          )}
        </>
      );
    };
    const page = (key: number) => (
      <SidebarProvider data-key={key}>
        <Late />
      </SidebarProvider>
    );
    vi.stubGlobal("innerWidth", 390);
    const { box, rerender } = render(page(1));
    press(byText(box, "button", "Menu"));
    expect(drawer()!.textContent).toContain("Today");
    path = "/today";
    rerender(page(2));
    expect(drawer()?.getAttribute("data-state") ?? "closed").toBe("closed");
  });

  it("has a close button when it is over the page", () => {
    const { box } = render(layout({ sidebar: "over" }));
    press(box.querySelector('[data-slot="sidebar-trigger"]')!);
    press(drawer()!.querySelector('[aria-label="Close menu"]')!);
    expect(drawer()?.getAttribute("data-state") ?? "closed").toBe("closed");
  });

  it("closes when the place chosen is the page already shown", () => {
    path = "/today";
    const { box } = render(layout({ sidebar: "over" }));
    press(box.querySelector('[data-slot="sidebar-trigger"]')!);
    const link = byText(drawer()!, "a", "Today");
    link.addEventListener("click", (event) => event.preventDefault());
    press(link);
    expect(drawer()?.getAttribute("data-state") ?? "closed").toBe("closed");
  });
});

describe("settings rows", () => {
  it("names a switch by its label, describes it, and changes from anywhere on the row", () => {
    const onCheckedChange = vi.fn();
    const { box } = render(
      <SettingsSection title="Alerts" rows>
        <SettingsSwitchRow
          label="Storms"
          description="Near you."
          note="Always on"
          onCheckedChange={onCheckedChange}
        />
      </SettingsSection>,
    );
    const control = box.querySelector('[role="switch"]')!;
    const words = (ids: string | null) =>
      ids!.split(" ").map((id) => document.getElementById(id)!.textContent);
    expect(words(control.getAttribute("aria-labelledby"))).toEqual(["Storms"]);
    expect(words(control.getAttribute("aria-describedby"))).toEqual([
      "Near you.",
      "Always on",
    ]);
    press(byText(box, "span", "Near you."));
    expect(onCheckedChange).toHaveBeenCalledWith(true);
  });

  it("groups a row's control under the setting's name", () => {
    const { box } = render(
      <SettingsRow label="Quiet hours">
        <button type="button">Change</button>
      </SettingsRow>,
    );
    const row = box.querySelector('[role="group"]')!;
    expect(
      document.getElementById(row.getAttribute("aria-labelledby")!)!
        .textContent,
    ).toBe("Quiet hours");
  });
});
