import { describe, expect, it } from "vitest";
import {
  CspError,
  buildCsp,
  type CspFeature,
} from "@/components/registry/n4-safety/server-csp";

/** The sources of each directive. */
const read = (csp: string) =>
  Object.fromEntries(
    csp.split("; ").map((line) => {
      const [directive, ...sources] = line.split(" ");
      return [directive, sources.join(" ")];
    }),
  );

describe("buildCsp", () => {
  it("allows this site and nobody else to start with", () => {
    const csp = buildCsp();
    expect(csp).not.toMatch(/https?:|\*|unsafe|[\r\n]/);
    expect(read(csp)).toMatchObject({
      "default-src": "'self'",
      "script-src": "'self'",
      "object-src": "'none'",
      "frame-ancestors": "'none'",
      "base-uri": "'self'",
      "form-action": "'self'",
      "upgrade-insecure-requests": "",
    });
  });

  it("adds what a feature names, once, and nothing to the rest", () => {
    const map: CspFeature = {
      "img-src": ["https://tiles.example.com"],
      "connect-src": ["https://tiles.example.com"],
    };
    const got = read(buildCsp({ allow: [map, map] }));
    expect(got["img-src"]).toBe("'self' data: https://tiles.example.com");
    expect(got["connect-src"]).toBe("'self' https://tiles.example.com");
    expect(got["script-src"]).toBe("'self'");
  });

  it("keeps what a directive had from the one it fell back to", () => {
    const got = read(
      buildCsp({
        allow: [
          { "media-src": ["https://media.example.com"] },
          { "worker-src": ["blob:"] },
          { "frame-src": ["https://pay.example.com"] },
        ],
      }),
    );
    expect(got["media-src"]).toBe("'self' https://media.example.com");
    expect(got["worker-src"]).toBe("'self' blob:");
    expect(got["frame-src"]).toBe("'self' https://pay.example.com");
  });

  it("gives each directive the same sources in any order of the features", () => {
    const pay: CspFeature = { "script-src": ["https://pay.example.com"] };
    const work: CspFeature = { "worker-src": ["blob:"] };
    const first = read(buildCsp({ allow: [pay, work] }));
    expect(first).toEqual(read(buildCsp({ allow: [work, pay] })));
    expect(first["worker-src"]).toBe("'self' blob:");
  });

  it("puts a source in the place of 'none'", () => {
    const got = read(
      buildCsp({
        base: { "font-src": [] },
        allow: [{ "font-src": ["https://fonts.example.com"] }],
      }),
    );
    expect(got["font-src"]).toBe("https://fonts.example.com");
    expect(read(buildCsp({ base: { "font-src": [] } }))["font-src"]).toBe(
      "'none'",
    );
    expect(() =>
      buildCsp({ base: { "img-src": ["'none'", "data:"] } }),
    ).toThrow("stands alone");
  });

  it("lets only the base say who may frame the page", () => {
    const feature = { "frame-ancestors": ["https://a.example"] } as CspFeature;
    expect(() => buildCsp({ allow: [feature] })).toThrow(
      "only the base may set this",
    );
    expect(
      read(buildCsp({ base: { "frame-ancestors": ["https://a.example"] } }))[
        "frame-ancestors"
      ],
    ).toBe("https://a.example");
  });

  it.each([
    ["script-src", "*"],
    ["script-src", "https:"],
    ["connect-src", "https://*"],
    ["connect-src", "*:443"],
    ["img-src", "*.com"],
    ["img-src", "http://images.example.com"],
    ["img-src", "http://localhost.example.com"],
    ["script-src", "'unsafe-inline'"],
    ["script-src", "'UNSAFE-EVAL'"],
    ["script-src", "data:"],
    ["default-src", "blob:"],
  ] as const)(
    "refuses %s %s until it is named as unsafe",
    (directive, source) => {
      const allow = [{ [directive]: [source] }] as CspFeature[];
      expect(() => buildCsp({ allow })).toThrow(CspError);
      const unsafe = [`${directive} ${source}`];
      expect(read(buildCsp({ allow, unsafe }))[directive]).toContain(source);
      expect(() =>
        buildCsp({ allow, unsafe: [`style-src ${source}`] }),
      ).toThrow(CspError);
    },
  );

  it("takes a wildcard inside one site, a nonce, and localhost", () => {
    expect(() =>
      buildCsp({
        allow: [
          { "connect-src": ["https://*.example.com", "ws://localhost:4321"] },
          { "script-src": ["'nonce-YWJj'", "'strict-dynamic'"] },
        ],
      }),
    ).not.toThrow();
  });

  it.each([
    "https://a.example; script-src *",
    "https://a.example https://b.example",
    "https://a.example,https://b.example",
    "https://a.example\r\nset-cookie:a",
    "",
  ])("never lets a source become another rule: %j", (source) => {
    expect(() =>
      buildCsp({ allow: [{ "img-src": [source] }], unsafe: [source] }),
    ).toThrow("is not one source");
  });

  it("refuses a directive it doesn't know", () => {
    expect(() =>
      buildCsp({ allow: [{ "image-src": ["'self'"] } as CspFeature] }),
    ).toThrow("is not a directive this knows");
  });
});
