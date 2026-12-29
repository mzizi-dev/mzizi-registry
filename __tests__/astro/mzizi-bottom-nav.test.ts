/**
 * The Astro phone menu marks its current place from the page's address, from
 * `current` on the menu, or from each item's own `current`, as a page built
 * once as a shell needs.
 */
import { experimental_AstroContainer as AstroContainer } from "astro/container";
import { beforeAll, describe, expect, it } from "vitest";

const mods = import.meta.glob<{ default: unknown }>(
  "../../components/registry/n7-shell/mzizi-bottom-nav.astro",
  { eager: true },
);
type Component = Parameters<AstroContainer["renderToString"]>[0];
const BottomNav = Object.values(mods)[0]!.default as Component;

let container: AstroContainer;
beforeAll(async () => {
  container = await AstroContainer.create();
});

const items = [
  { href: "/", label: "Home", icon: "home", exact: true },
  { href: "/events", label: "Events", icon: "calendar" },
  { href: "/news", label: "News", icon: "newspaper" },
];
const marks = (html: string) =>
  [...html.matchAll(/<a [^>]*data-slot="bottom-nav-item"[^>]*>/g)].map(
    (m) => /aria-current="([^"]*)"/.exec(m[0])?.[1] ?? null,
  );

describe("mzizi-bottom-nav.astro", () => {
  it("leaves out a locked place, with its address", async () => {
    const html = await container.renderToString(BottomNav, {
      props: {
        items: [
          ...items,
          {
            href: "/admin",
            label: "Admin",
            icon: "settings",
            locked: "Admins only",
          },
        ],
      },
    });
    expect(marks(html)).toHaveLength(3);
    expect(html).not.toContain("/admin");
  });

  it("marks the place the menu's current names", async () => {
    const html = await container.renderToString(BottomNav, {
      props: { items, current: "/events" },
    });
    expect(marks(html)).toEqual([null, "page", null]);
  });

  it("takes each item's own current: true, false, or a value a server fills in", async () => {
    const own = items.map((item, i) => ({
      ...item,
      current: [true, false, "{{news_current}}"][i],
    }));
    const html = await container.renderToString(BottomNav, {
      props: { items: own, current: "/news" },
    });
    expect(marks(html)).toEqual(["page", null, "{{news_current}}"]);
  });

  it("holds five places in the pill, and sets one apart only when it says aside", async () => {
    const five = ["a", "b", "c", "d", "e"].map((id) => ({
      href: `/${id}`,
      label: id,
    }));
    const inPill = (html: string) =>
      html.split("</div>")[0]!.match(/data-slot="bottom-nav-item"/g)!.length;
    const plain = await container.renderToString(BottomNav, {
      props: { items: five },
    });
    expect(inPill(plain)).toBe(5);
    expect(plain).not.toContain("data-aside");
    const apart = await container.renderToString(BottomNav, {
      props: {
        items: five.map((item) => ({ ...item, aside: item.label === "c" })),
      },
    });
    expect(inPill(apart)).toBe(4);
    expect(apart).toMatch(/href="\/c"[^>]*data-aside/);
  });
});
