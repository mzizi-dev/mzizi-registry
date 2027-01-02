/// <reference types="vite/client" />
/**
 * One part fails, and the page stays up, in the Astro builds: the twin of
 * `__tests__/components/one-part-fails.test.tsx`. Each shell is drawn once whole
 * and once more for each of its places with a part in it that throws.
 */
import { experimental_AstroContainer as AstroContainer } from "astro/container";
import {
  afterEach,
  beforeAll,
  beforeEach,
  describe,
  expect,
  it,
  vi,
} from "vitest";

import { log } from "../../components/registry/n8-assurance/observability";
import {
  onSectionError,
  type SectionErrorReport,
} from "../../components/registry/n5-resilience/section-error";

type Component = Parameters<AstroContainer["renderToString"]>[0];

const fixtures = import.meta.glob<{ default: Component }>(
  "./fixtures/*-parts.astro",
  { eager: true },
);
const fixture = (name: string) =>
  fixtures[`./fixtures/${name}-parts.astro`].default;
const AppShell = fixture("app-shell");
const DiscoverShell = fixture("discover-shell");
const ProfilePage = fixture("profile-page");
const Heroes = fixture("heroes");

const SHELLS: [
  name: string,
  component: Component,
  props: Record<string, unknown>,
  places: string[],
  stays: string[],
][] = [
  [
    "the top of a page",
    Heroes,
    {},
    ["date", "aside", "map"],
    ["Today in Harare", "Mbira night", 'id="list-action"', 'id="item-action"'],
  ],
  [
    "app-shell with its top bar",
    AppShell,
    {},
    [
      "workspace",
      "sidebar-actions",
      "search",
      "nav",
      "sidebar-footer",
      "brand",
      "actions",
      "account",
      "footer",
      "overlay",
      "gone",
    ],
    ['data-slot="topbar-menu"', 'id="main"'],
  ],
  [
    "app-shell with the app's header",
    AppShell,
    { header: true },
    ["header", "nav", "page"],
    ['id="main"'],
  ],
  [
    "discover-shell",
    DiscoverShell,
    {},
    ["brand", "action", "footer", "page"],
    ['data-slot="discover-home"', 'id="main"'],
  ],
  [
    "mzizi-profile-page-layout",
    ProfilePage,
    {},
    ["card", "page"],
    ['href="/me"'],
  ],
];

let container: AstroContainer;
let reports: SectionErrorReport[];
let stop: () => void;

beforeAll(async () => {
  container = await AstroContainer.create();
});
beforeEach(() => {
  reports = [];
  stop = onSectionError((report) => reports.push(report));
  vi.spyOn(log, "error").mockImplementation(() => {});
});
afterEach(() => {
  stop();
  vi.restoreAllMocks();
});

const draw = (
  component: Component,
  props: Record<string, unknown>,
  url = "https://example.com/events?when=today",
) => container.renderToString(component, { props, request: new Request(url) });

describe.each(SHELLS)("%s", (_name, component, props, places, stays) => {
  it("draws every place, and no failure, while nothing fails", async () => {
    const html = await draw(component, props);
    for (const place of places) expect(html).toContain(`data-part="${place}"`);
    for (const what of stays) expect(html).toContain(what);
    expect(html, "a part's own script still loads").toMatch(
      /<script[^>]*part\.astro/,
    );
    expect(html).not.toContain('data-slot="section-error-boundary"');
    expect(reports).toEqual([]);
  });

  it.each(places)("stays up when its %s fails", async (place) => {
    const html = await draw(component, { ...props, fails: place });
    for (const other of places) {
      if (other === place)
        expect(html, "nothing half drawn").not.toContain(
          `data-part="${other}"`,
        );
      else expect(html).toContain(`data-part="${other}"`);
    }
    for (const what of stays) expect(html).toContain(what);
    expect(reports).toHaveLength(1);
    expect(reports[0].where).toBe("server");
    expect(html).not.toContain("postgres");
  });
});

describe("the failed part", () => {
  it("draws the top bar where the app's header failed, so the menu opens", async () => {
    const html = await draw(AppShell, { header: true, fails: "header" });
    const menu =
      /<button[^>]*popovertarget="([^"]+)"[^>]*data-slot="topbar-menu"/.exec(
        html,
      );
    expect(menu?.[1]).toBeTruthy();
    expect(html).toMatch(new RegExp(`<aside id="${menu?.[1]}"`));
  });

  it("keeps the home link's words where the mark failed", async () => {
    const html = await draw(DiscoverShell, { fails: "brand" });
    expect(html).toMatch(
      /data-slot="discover-home"[^>]*>(?:<script[^>]*><\/script>|\s)*Mukoko Circles, home/,
    );
  });

  it("says that the menu still works, and tries the same address again", async () => {
    const html = await draw(DiscoverShell, { fails: "page" });
    expect(html).toContain("This page couldn&#39;t load");
    expect(html).toContain("The menu still works.");
    expect(html).toContain('href="/events?when=today"');
  });

  it("never makes the address of another site out of the page's own", async () => {
    const html = await draw(
      DiscoverShell,
      { fails: "page" },
      "https://example.com//evil.example/events",
    );
    expect(html).toContain('href="/evil.example/events"');
    expect(html).not.toContain('href="//evil.example');
  });

  it("sends the scripts of the working parts that went with the page", async () => {
    // "gone" works inside its own boundary, and the page around it fails: the overlay after it has the same script.
    const html = await draw(AppShell, { fails: "page" });
    expect(html).not.toContain('data-part="gone"');
    expect(html).toContain('data-part="overlay"');
    expect(html).toMatch(/<script[^>]*part\.astro/);
    const alone = await draw(fixture("nested"), {});
    expect(alone.match(/<script[^>]*part\.astro/g)).toHaveLength(1);
    expect(alone).toContain('data-part="after"');
    expect(alone).not.toContain('data-part="inside"');
  });

  it("leads back to the page, and not to the piece, where a server island failed", async () => {
    const url = "https://example.com/_server-islands/Feed?p=secret";
    const island = (referer?: string) =>
      container.renderToString(DiscoverShell, {
        props: { fails: "page" },
        request: new Request(url, { headers: referer ? { referer } : {} }),
      });
    expect(await island("https://example.com/events?when=today")).toContain(
      'href="/events?when=today"',
    );
    expect(await island("https://evil.example/events")).toMatch(
      /href="\/"[^>]*>\s*Try again/,
    );
  });

  it("says that a thing isn't there for an error with status 404", async () => {
    const html = await draw(AppShell, { fails: "gone" });
    expect(html).toContain("Ticket can&#39;t be found");
    expect(html).toContain('data-state="missing"');
  });
});
