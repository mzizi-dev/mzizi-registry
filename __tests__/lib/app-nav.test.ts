import { describe, expect, it } from "vitest";
import {
  currentHref,
  currentView,
  isCurrentHref,
} from "@/components/registry/n7-shell/app-nav";

describe("isCurrentHref", () => {
  it("matches the href and anything below it, ignoring query, hash and trailing slashes", () => {
    expect(isCurrentHref("/dashboard", "/dashboard")).toBe(true);
    expect(isCurrentHref("/dashboard/", "/dashboard")).toBe(true);
    expect(isCurrentHref("/dashboard/people?x=1#top", "/dashboard")).toBe(true);
    expect(isCurrentHref("/dashboard", "/dashboard/")).toBe(true);
    expect(isCurrentHref("/dashboardx", "/dashboard")).toBe(false);
    expect(isCurrentHref("/anything", "/")).toBe(false);
    expect(isCurrentHref("/", "/")).toBe(true);
  });

  it("treats a run of slashes as trailing slashes", () => {
    expect(isCurrentHref("/a///", "/a")).toBe(true);
    expect(isCurrentHref("//", "/")).toBe(false);
  });

  it("stays fast on a long run of slashes that does not end the path", () => {
    const evil = "/".repeat(200_000) + "x";
    const t = performance.now();
    expect(isCurrentHref(evil, "/a")).toBe(false);
    expect(performance.now() - t).toBeLessThan(1000);
  });
});

describe("which item is the current one (#866)", () => {
  it("a link to a part of a page is never the current page", () => {
    for (const href of ["#who", "/#who", "/docs#top"]) {
      expect(isCurrentHref("/", href)).toBe(false);
      expect(isCurrentHref("/docs", href)).toBe(false);
    }
    expect(isCurrentHref("/anything", "")).toBe(false);
  });

  it("an exact home is current on its own page only", () => {
    const groups = [
      {
        items: [
          { href: "/dashboard", label: "Home", exact: true },
          { href: "/dashboard/keys", label: "Keys" },
        ],
      },
    ];
    expect(currentHref("/dashboard", groups)).toBe("/dashboard");
    expect(currentHref("/dashboard/", groups)).toBe("/dashboard");
    expect(currentHref("/dashboard/settings", groups)).toBeNull();
    expect(currentHref("/dashboard/keys/7", groups)).toBe("/dashboard/keys");
  });

  it("a view is told by its query, whatever else the address carries", () => {
    const at = (path: string) =>
      currentView(new URL(path, "https://example.com"), [
        "/me",
        "/me?tab=apps",
        "/me?tab=apps&sort=name",
        "#x",
      ]);
    expect(at("/me")).toBe("/me");
    expect(at("/me/?page=2")).toBe("/me");
    expect(at("/me?page=2&tab=apps")).toBe("/me?tab=apps");
    expect(at("/me?sort=name&tab=apps")).toBe("/me?tab=apps&sort=name");
    expect(at("/me?tab=other")).toBe("/me");
    expect(at("/me/apps")).toBeNull();
    expect(
      currentView(new URL("https://example.com/me"), [
        "https://elsewhere.example/me",
      ]),
    ).toBeNull();
  });
});
