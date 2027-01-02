import { describe, expect, it } from "vitest";
import {
  DomainError,
  defineDomains,
  defineRoster,
  isExternalFrom,
} from "@/components/registry/n4-safety/server-domains";

describe("defineDomains", () => {
  const { domains, url } = defineDomains({
    main: "https://www.example.org",
    code: "https://code.example.net/family",
  });

  it("joins a path to an address, with one slash", () => {
    expect(url("main")).toBe("https://www.example.org");
    expect(url("main", "/about?from=a#b")).toBe(
      "https://www.example.org/about?from=a#b",
    );
    expect(url("code", "part")).toBe("https://code.example.net/family/part");
  });

  it("keeps a path that looks like another site on this one", () => {
    for (const path of ["//evil.example", "@evil.example", ".evil.example"])
      expect(new URL(url("main", path)).host).toBe("www.example.org");
  });

  it("takes a key of the list and no other", () => {
    // @ts-expect-error: not in the list
    expect(() => url("shop", "/")).toThrow(DomainError);
    // @ts-expect-error: every object has one, and it is no address
    expect(() => url("toString")).toThrow(DomainError);
    expect(Object.isFrozen(domains)).toBe(true);
  });

  it.each([
    ["http://example.org", "must use https"],
    ["https://example.org/", "ends in a slash"],
    ["https://example.org/a?b=1", "has a query or a fragment"],
    ["https://me@example.org", "holds a user name"],
    ["example.org", "is not an address"],
    ["https://Example.org", "is written https://example.org in full"],
    [" https://example.org", "is written https://example.org in full"],
  ])("stops at %s", (value, why) => {
    expect(() => defineDomains({ main: value })).toThrow(`main: ${why}`);
  });

  it("stops at one address under two names", () => {
    expect(() =>
      defineDomains({ a: "https://example.org", b: "https://example.org" }),
    ).toThrow("b: is the same address as a");
  });
});

describe("defineRoster", () => {
  const roster = defineRoster([
    { slug: "house", kind: "top", name: "The house" },
    { slug: "shop", kind: "brand", parent: "house", name: "The shop" },
    { slug: "stall", kind: "project", parent: "shop", name: "The stall" },
  ]);

  it("finds who is in it, in the order of the list", () => {
    expect(roster.find("shop")?.name).toBe("The shop");
    expect(roster.find("nobody")).toBeUndefined();
    expect(roster.ofKind("brand").map((m) => m.slug)).toEqual(["shop"]);
    expect(roster.under("shop").map((m) => m.slug)).toEqual(["stall"]);
  });

  it("stops at a slug twice, a parent that isn't there, and a circle", () => {
    const a = { slug: "a", kind: "x" };
    expect(() => defineRoster([a, a])).toThrow("a: is in the list twice");
    expect(() => defineRoster([{ ...a, parent: "b" }])).toThrow(
      "a: its parent b is not listed",
    );
    expect(() =>
      defineRoster([
        { ...a, parent: "b" },
        { slug: "b", kind: "x", parent: "a" },
      ]),
    ).toThrow("a: belongs to itself");
  });

  it("says whether a link leaves the site", () => {
    const shop = roster.find("shop")!;
    expect(isExternalFrom(shop, "shop")).toBe(false);
    expect(isExternalFrom(shop, "house")).toBe(true);
  });
});
