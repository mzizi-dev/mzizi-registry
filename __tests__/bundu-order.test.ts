/**
 * The Bundu Order's number rule (owner, 2026-11-19; restated 2026-12-22: "The Bundu order and mzizi need to align",
 * "all of mzizi needs to adopt it"): every Mzizi spacing or size value is a multiple of 3, a multiple of 7 or a prime,
 * and page layout uses multiples of 7. `lib/tokens/roles.source.ts` (THE NUMBER RULE) is the record.
 *
 * This holds the token sources: the spacing ladder (canon and the CSS renderer, which must agree), the radii, every
 * size role and its desktop step, and the page-margin scale 21 / 28 / 35 / 42 (its phone step was 17 until 2026-12-29). Stage two (2026-12-22, #838): the type
 * scale and its density steps, content widths and chrome lengths (in 7s), shadow offsets and the component tokens.
 * Component class names (Tailwind's 4px steps) are stage three.
 */
import { describe, expect, it } from "vitest";
import { brandMeta, spacing } from "../lib/tokens/brand.source";
import { DESKTOP_SIZES, ROLES } from "../lib/tokens/roles.source";
import { componentTokens } from "../lib/tokens/index";
import { typography } from "../lib/tokens/brand.source";
import {
  CHROME,
  CONTAINERS,
  SHADOW,
  SHADOW_DARK,
  SPACING,
  TAILWIND_STEPS,
  SITE_HEADINGS,
  TYPE,
  TYPE_STEPS,
} from "../scripts/render-globals-css";

const isPrime = (n: number) => {
  if (n < 2) return false;
  for (let i = 2; i * i <= n; i++) if (n % i === 0) return false;
  return true;
};
/** On the Bundu Order: 0, a multiple of 3, a multiple of 7, or a prime. */
/** A size role's default in px, when it has one. */
const pxOf = (d: unknown) =>
  d && typeof d === "object" && "px" in d && typeof (d as { px: unknown }).px === "number"
    ? (d as { px: number }).px
    : undefined;
const onOrder = (n: number) =>
  n === 0 || n % 3 === 0 || n % 7 === 0 || isPrime(n);

describe("the Bundu Order", () => {
  it("knows its own numbers", () => {
    expect([2, 5, 9, 11, 17, 21, 35, 45].every(onOrder)).toBe(true);
    expect([4, 8, 10, 16, 20, 32, 40, 64, 80, 128].some(onOrder)).toBe(false);
  });

  it("puts every rung of the spacing ladder on the Order, page rungs in 7s", () => {
    for (const [name, rem, px] of SPACING) {
      expect(onOrder(px), `--space-${name} is ${px}px`).toBe(true);
      expect(parseFloat(rem) * 16, `--space-${name} rem`).toBe(px);
    }
    // xl and up are page layout ("Page margins", "Section margins", hero spacing): multiples of 7.
    const page = SPACING.slice(SPACING.findIndex(([n]) => n === "xl"));
    for (const [name, , px] of page)
      expect(px % 7, `--space-${name} is ${px}px, page layout`).toBe(0);
  });

  it("keeps the ladder rising, and canon and the CSS renderer on one ladder", () => {
    const px = SPACING.map(([, , p]) => p);
    expect([...px].sort((a, b) => a - b)).toEqual(px);
    expect(new Set(px).size).toBe(px.length);
    expect(spacing.map((s) => [s.name, s.px])).toEqual(
      SPACING.map(([n, , p]) => [n, p]),
    );
  });

  it("puts every radius on the Order (5/7/12/14/17 and a pill)", () => {
    for (const [name, v] of Object.entries(brandMeta.radii)) {
      if (typeof v !== "string" || !v.endsWith("px")) continue;
      const px = parseFloat(v);
      if (px >= 1000) continue; // the pill
      expect(onOrder(px), `radius ${name} is ${px}px`).toBe(true);
    }
  });

  it("puts every size role, and its desktop step, on the Order", () => {
    for (const r of ROLES) {
      const px = pxOf(r.default);
      if (r.kind !== "size" || px === undefined) continue;
      expect(onOrder(px), `${r.name} is ${px}px`).toBe(true);
    }
    for (const [name, px] of Object.entries(DESKTOP_SIZES))
      expect(onOrder(px), `${name} on a desktop is ${px}px`).toBe(true);
  });

  it("has one page-margin scale, 21 / 28 / 35 / 42", () => {
    const px = (n: string) => pxOf(ROLES.find((r) => r.name === n)?.default);
    expect(
      [
        "spacing-page-x",
        "spacing-page-x-wide",
        "spacing-page-x-lg",
        "spacing-page-x-xl",
      ].map(px),
    ).toEqual([21, 28, 35, 42]);
  });

  it("puts every type size and density step on the Order (stage two, 2026-12-22)", () => {
    for (const [name, rem, px] of TYPE) {
      expect(onOrder(px), `--fs-${name} is ${px}px`).toBe(true);
      expect(parseFloat(rem) * 16, `--fs-${name} rem`).toBe(px);
    }
    for (const [layer, steps] of Object.entries(TYPE_STEPS))
      for (const [name, [rem, px]] of Object.entries(steps)) {
        expect(onOrder(px), `${layer} --fs-${name} is ${px}px`).toBe(true);
        expect(parseFloat(rem) * 16, `${layer} --fs-${name} rem`).toBe(px);
      }
    for (const t of typography)
      for (const v of [t.sizePx, t.fluidMinPx, t.fluidMaxPx])
        if (typeof v === "number")
          expect(onOrder(v), `typography ${t.name} has ${v}px`).toBe(true);
  });

  it("keeps the website headings on the Order and never smaller than the sites drew before (owner 2026-12-22)", () => {
    // What bundu.org, nyuchi.com and mukoko.com drew on @bundu/ui 0.20.0: the smallest step of each clamp() on a
    // phone, and its largest from a tablet up. The wordmarks are h4 (nyuchi.com) and h5 (bundu.org, mukoko.com).
    const before = {
      phone: { display: 32, "display-sm": 30, h1: 32, h2: 28, h3: 24, h4: 24, h5: 20, h6: 16 },
      tablet: { display: 56, "display-sm": 48, h1: 48, h2: 36, h3: 30, h4: 24, h5: 20 },
    } as const;
    for (const [layer, steps] of Object.entries(SITE_HEADINGS))
      for (const [name, [rem, px]] of Object.entries(steps)) {
        expect(onOrder(px), `site ${layer} --fs-${name} is ${px}px`).toBe(true);
        expect(parseFloat(rem) * 16, `site ${layer} --fs-${name} rem`).toBe(px);
        const was = (before[layer as keyof typeof before] as Record<string, number>)[name];
        expect(px, `site ${layer} --fs-${name} shrank from ${was}px`).toBeGreaterThanOrEqual(was);
      }
  });

  it("puts the content widths and chrome lengths in 7s", () => {
    for (const [name, v] of [...CONTAINERS.map(([n, w]) => [n, w] as const), ...CHROME.filter(([, v]) => v.endsWith("rem") && !v.startsWith("-"))]) {
      const px = parseFloat(v) * 16;
      expect(px % 7, `${name} is ${px}px, page layout`).toBe(0);
    }
  });

  it("puts every shadow offset and blur on the Order", () => {
    for (const [name, v] of [...SHADOW, ...SHADOW_DARK])
      for (const m of v.matchAll(/(\d+(?:\.\d+)?)px/g))
        expect(Number(m[1]) === 1 || onOrder(Number(m[1])), `--elevation-${name} has ${m[1]}px`).toBe(true); // 1px: the hairline exception
  });

  it("puts every px length in the component tokens on the Order", () => {
    const walk = (o: unknown, path: string) => {
      if (typeof o === "string")
        for (const m of o.matchAll(/(\d+(?:\.\d+)?)px/g))
          expect(Number(m[1]) === 1 || onOrder(Number(m[1])), `${path} has ${m[1]}px`).toBe(true);
      else if (o && typeof o === "object")
        for (const [k, v] of Object.entries(o)) walk(v, `${path}.${k}`);
    };
    walk(componentTokens, "componentTokens");
  });

  it("names every off-Order Tailwind spacing step up to 96, rounded up onto the Order (stage three)", () => {
    const named = new Map(TAILWIND_STEPS.map(([s, px]) => [Number(s), px]));
    for (const [step, px] of named) {
      expect(onOrder(px), `Tailwind ${step} is ${px}px`).toBe(true);
      expect(px, `Tailwind ${step} rounds up`).toBeGreaterThan(step * 4);
      for (let n = step * 4 + 1; n < px; n++)
        expect(onOrder(n), `Tailwind ${step}: ${n}px is nearer`).toBe(false);
    }
    const steps = [0.5, 1, 1.5, 2, 2.5, 3, 3.5, 4, 5, 6, 7, 8, 9, 10, 11, 12, 14, 16, 20, 24, 28, 32, 36, 40, 44, 48, 52, 56, 60, 64, 72, 80, 96];
    for (const s of steps)
      expect(onOrder(s * 4) || named.has(s), `Tailwind ${s} (${s * 4}px)`).toBe(true);
  });
});

describe("spacing rungs and Tailwind's container sizes", () => {
  it("never registers a rung under a container size name, which would shrink max-w-* boxes", async () => {
    const { readFileSync } = await import("node:fs");
    const css = readFileSync("components/registry/n1-tokens/mzizi-tokens-globals.css", "utf8");
    for (const n of ["xs", "sm", "md", "lg", "xl", "2xl", "3xl", "4xl", "5xl", "6xl"]) {
      expect(css).not.toMatch(new RegExp(`--spacing-${n}:`));
      expect(css).toMatch(new RegExp(`--space-${n}:`));
    }
  });
});
