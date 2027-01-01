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
} from "@/components/registry/n3-brand/settings-layout";
import {
  SidebarProvider,
  useSidebar,
} from "@/components/registry/n2-primitives/sidebar";
import { DashboardLayout } from "@/components/registry/n7-shell/mzizi-dashboard-layout";
import { MziziBottomNav } from "@/components/registry/n7-shell/mzizi-bottom-nav";
import { TooltipProvider } from "@/components/ui/tooltip";
import { MziziSidebar } from "@/components/registry/n7-shell/mzizi-sidebar";
import { MziziHeader } from "@/components/registry/n7-shell/mzizi-header";
import { MziziSettingsPage } from "@/components/registry/n6-pages/mzizi-settings-page";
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

/** An app's own link component, as Next.js's `Link` is. */
const AppLink = (props: React.ComponentProps<"a">) => (
  <a {...props} data-app-link="" />
);
const appLinks = (box: Element) =>
  [...box.querySelectorAll("[data-app-link]")].map((a) =>
    a.getAttribute("href"),
  );

describe("MziziHeader", () => {
  it("draws the app's own pages with its link component, and another site with a plain link", () => {
    const { box, rerender } = render(
      <MziziHeader
        appName="Events"
        sidebarTrigger="never"
        icons={icons}
        navItems={[
          { label: "Events", href: "/events" },
          { label: "Docs", href: "https://docs.example.org", external: true },
        ]}
        linkAs={AppLink}
      />,
    );
    expect(appLinks(box)).toEqual(["/", "/events", "/search", "/new", "/me"]);
    rerender(<MziziHeader appName="Events" sidebarTrigger="never" />);
    expect(appLinks(box)).toEqual([]);
    expect(box.querySelector("a")!.getAttribute("href")).toBe("/");
  });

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

  it("draws only the icons the product has, on plain buttons", () => {
    const { box } = render(
      <MziziHeader
        appName="Travel guide"
        sidebarTrigger="never"
        icons={{ search: icons.search, action: icons.action }}
        logo={<svg data-own-mark />}
      />,
    );
    const group = box.querySelector('[data-slot="mzizi-header-icons"]')!;
    expect(
      [...group.children].map((e) => e.getAttribute("aria-label")),
    ).toEqual(["Search", "Create event"]);
    expect(
      [...group.children].every((e) => !/(^| )bg-/.test(e.className)),
    ).toBe(true);
    expect(
      box.querySelector('[data-slot="mzizi-header-logo"] [data-own-mark]'),
    ).not.toBeNull();
    expect(box.querySelector('[data-slot="mzizi-header-logo"] img')).toBeNull();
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
  it("draws its items with the app's own link component", () => {
    const { box } = render(<MziziBottomNav items={items} linkAs={AppLink} />);
    expect(appLinks(box)).toEqual(["/", "/events"]);
    expect(box.querySelector('[aria-current="page"]')!.textContent).toBe(
      "Events",
    );
  });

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
    expect(nav.querySelector("a")!.className).not.toContain("cqi");
  });

  const places = (n: number, apart = -1) =>
    ["a", "b", "c", "d", "e"].slice(0, n).map((id, i) => ({
      ...items[0],
      id,
      href: `/${id}`,
      aside: i === apart,
    }));

  it("gives up to five items an equal share of the pill, however many there are", () => {
    for (const n of [2, 3, 4, 5]) {
      const { box } = render(<MziziBottomNav items={places(n)} />);
      const pill = box.querySelector('[data-slot="mzizi-bottom-nav-group"]')!;
      const links = [...pill.querySelectorAll("a")];
      expect(links).toHaveLength(n);
      expect(box.querySelector("[data-aside]")).toBeNull();
      const share = { 2: "50cqi", 3: "33.33cqi", 4: "25cqi", 5: "20cqi" }[n]!;
      expect(
        links.every((a) => a.classList.contains(`before:w-[${share}]`)),
      ).toBe(true);
      // A long name takes a little from the others, and none runs past the pill.
      expect(links.every((a) => a.classList.contains("min-w-0"))).toBe(true);
    }
  });

  it("sets an item with aside outside the pill, as a round button with its icon only", () => {
    const { box } = render(<MziziBottomNav items={places(5, 4)} />);
    const pill = box.querySelector('[data-slot="mzizi-bottom-nav-group"]')!;
    expect(pill.querySelectorAll("a")).toHaveLength(4);
    const apart = box.querySelector("[data-aside]")!;
    expect(apart.closest('[data-slot="mzizi-bottom-nav-group"]')).toBeNull();
    // Its name stays in the link for a screen reader.
    expect(apart.querySelector("span")!.classList.contains("sr-only")).toBe(
      true,
    );
  });

  it("keeps every item in the docked bar", () => {
    const { box } = render(
      <MziziBottomNav items={places(5, 4)} variant="docked" />,
    );
    const links = [...box.querySelectorAll("nav a")];
    expect(links).toHaveLength(5);
    expect(links.every((a) => a.classList.contains("flex-1"))).toBe(true);
    expect(box.querySelector("[data-aside]")).toBeNull();
  });

  it("marks the round button when it is the current page, and not by colour alone", () => {
    const apart = (activeId: string) =>
      render(
        <MziziBottomNav items={places(5, 4)} activeId={activeId} />,
      ).box.querySelector("[data-aside]")!;
    const current = apart("e");
    expect(current.getAttribute("aria-current")).toBe("page");
    // It differs in its fill, and in an edge too, so the fill's colour is never the only sign.
    const other = apart("a");
    const fill = (el: Element) => [...el.classList].filter((c) => /^bg-/.test(c));
    expect(fill(current)).not.toEqual(fill(other));
    const edge = /shadow-\[inset_|(?:^|\s)(?:ring|border)-/;
    expect(current.className).toMatch(edge);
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
    expect(target.className).toContain("6.5625rem");
    expect(box.textContent).not.toContain("v4.0.1");
  });

  it("gives the app's own link to the header, the sidebar and the bottom menu", () => {
    const { box } = render(
      <DashboardLayout
        appName="Events"
        icons={icons}
        navItems={[{ label: "Venues", href: "/venues" }]}
        bottomNav={items}
        linkAs={AppLink}
        sidebarSections={[{ label: "Your day", items }]}
      >
        <p>Page</p>
      </DashboardLayout>,
    );
    const links = [...box.querySelectorAll("a[href^='/']")];
    expect(links.length).toBeGreaterThan(3);
    for (const link of links)
      expect(link.hasAttribute("data-app-link")).toBe(true);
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

  const sidebar = (extra: Partial<React.ComponentProps<typeof MziziSidebar>>) =>
    render(
      <TooltipProvider>
        <SidebarProvider>
          <MziziSidebar sections={sections} {...extra} />
        </SidebarProvider>
      </TooltipProvider>,
    ).box;
  const locked = [
    {
      items: [
        {
          label: "Admin",
          href: "/admin",
          icon: House,
          locked: "Super admins only",
          children: [{ label: "Keys", href: "/admin/keys" }],
        },
        {
          label: "Today",
          href: "/today",
          children: [
            { label: "Notes", href: "/today/notes" },
            { label: "Pay", href: "/today/pay", locked: "Ask an owner" },
          ],
        },
      ],
    },
  ];

  it("draws every link with the app's own link component", () => {
    expect(appLinks(sidebar({ sections: locked, linkAs: AppLink }))).toEqual([
      "/",
      "/today",
      "/today/notes",
    ]);
    expect(appLinks(sidebar({}))).toEqual([]);
  });

  it("says why a locked place can't be opened, and gives no address", () => {
    path = "/admin";
    const box = sidebar({ sections: locked });
    const rows = [...box.querySelectorAll('[aria-disabled="true"]')];
    const words = (row: Element, name: string) =>
      document.getElementById(row.getAttribute(name)!)!.textContent;
    expect(
      rows.map((row) => [
        words(row, "aria-labelledby"),
        words(row, "aria-describedby"),
      ]),
    ).toEqual([
      ["Admin", "Super admins only"],
      ["Pay", "Ask an owner"],
    ]);
    for (const row of rows) {
      expect(row.hasAttribute("href")).toBe(false);
      expect(row.getAttribute("tabindex")).toBe("0");
      expect(
        row.querySelector('[data-slot="mzizi-sidebar-lock"]'),
      ).not.toBeNull();
      // Read as well as any other row: the padlock and the words tell, not a faded row.
      expect(row.classList.contains("aria-disabled:opacity-50")).toBe(false);
    }
    expect(box.innerHTML).not.toContain("/admin");
    expect(box.textContent).not.toContain("Keys");
    expect(box.querySelector("[aria-current]")).toBeNull();
  });

  it("folds a place's own pages, and starts open on the place that holds the page shown", () => {
    const folding = [
      {
        items: [
          {
            label: "Today",
            href: "/today",
            badge: 3,
            children: [{ label: "Notes", href: "/today/notes" }],
          },
          {
            label: "Team",
            href: "/team",
            children: [{ label: "Roles", href: "/team/roles" }],
          },
          { label: "Help", href: "/help" },
        ],
      },
    ];
    path = "/team/roles";
    const box = sidebar({ sections: folding, nested: "fold" });
    const folds = [...box.querySelectorAll('[data-slot="mzizi-sidebar-fold"]')];
    const state = () =>
      folds.map((b) => [
        b.getAttribute("aria-label"),
        b.getAttribute("aria-expanded"),
        document.getElementById(b.getAttribute("aria-controls")!)!.hidden,
      ]);
    expect(state()).toEqual([
      ["Pages in Today", "false", true],
      ["Pages in Team", "true", false],
    ]);
    press(folds[0]!);
    press(folds[1]!);
    expect(state()).toEqual([
      ["Pages in Today", "true", false],
      ["Pages in Team", "false", true],
    ]);
    // Without it nothing changes: every page is listed.
    const open = sidebar({ sections: folding });
    expect(open.querySelector('[data-slot="mzizi-sidebar-fold"]')).toBeNull();
    expect(byText(open, "a", "Notes").closest("[hidden]")).toBeNull();
  });

  it("stays open when a locked place is pressed", () => {
    path = "/today";
    const { box } = render(
      layout({ sidebar: "over", sidebarSections: locked }),
    );
    press(box.querySelector('[data-slot="sidebar-trigger"]')!);
    press(drawer()!.querySelector('[aria-disabled="true"]')!);
    expect(drawer()!.getAttribute("data-state")).toBe("open");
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

describe("MziziSettingsPage", () => {
  const page = (
    extra: Partial<React.ComponentProps<typeof MziziSettingsPage>> = {},
  ) => (
    <MziziSettingsPage
      sections={[
        { id: "account", label: "Account" },
        { id: "alerts", label: "Alerts" },
      ]}
      {...extra}
    >
      <p>Rows</p>
    </MziziSettingsPage>
  );
  const shown = (box: Element) =>
    [...box.querySelectorAll("nav button")]
      .filter((b) => b.classList.contains("text-foreground"))
      .map((b) => b.textContent);

  it("follows a changed activeSection, and still moves on a press", () => {
    const { box, rerender } = render(page({ activeSection: "account" }));
    expect(shown(box)).toEqual(["Account"]);
    rerender(page({ activeSection: "alerts" }));
    expect(shown(box)).toEqual(["Alerts"]);
    press(byText(box, "button", "Account"));
    expect(shown(box)).toEqual(["Account"]);
  });

  it("is the main landmark, unless the shell round it is", () => {
    const { box, rerender } = render(page({ title: "Preferences" }));
    const main = box.querySelector("[role=main]")!;
    expect(main.getAttribute("aria-label")).toBe("Preferences");
    rerender(<main>{page({ landmark: false })}</main>);
    expect(box.querySelectorAll("main, [role=main]")).toHaveLength(1);
  });
});
