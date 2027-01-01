/**
 * Owner, 2026-12-22: a thick coloured side stripe on a row or banner is not Mzizi styling.
 * The listing card's row, the place card's row and the alert banner draw quiet rows with a
 * full 1px outline instead; the mineral stays in the badge, icon tile or label. The Rust
 * alert banner is held to the same in `mzizi-rs/crates/mzizi-brand/tests/contract.rs`.
 */
import { renderToStaticMarkup } from "react-dom/server";
import { beforeAll, describe, expect, it } from "vitest";

import { MziziWeatherAlert } from "@/components/registry/n3-brand/mzizi-alert-banner";
import { MziziListingCard } from "@/components/registry/n3-brand/mzizi-listing-card";
import { MziziPlaceCard } from "@/components/registry/n3-brand/mzizi-place-card";

// jsdom has no matchMedia; the harness asks it for prefers-reduced-motion.
beforeAll(() => {
  window.matchMedia ??= ((query: string) => ({
    matches: false,
    media: query,
    onchange: null,
    addListener: () => {},
    removeListener: () => {},
    addEventListener: () => {},
    removeEventListener: () => {},
    dispatchEvent: () => false,
  })) as typeof window.matchMedia;
});

const root = (html: string) => {
  const host = document.createElement("div");
  host.innerHTML = html;
  return host.firstElementChild as HTMLElement;
};

const expectNoSideStripe = (el: HTMLElement) => {
  expect(el.className).not.toMatch(/(^|\s)border-l(-|\s|$)/);
  expect(el.getAttribute("style") ?? "").not.toMatch(/border-left/i);
};

/** A row stands off the page by a lift or a thin edge all round, and keeps its words 14px from that edge. */
const expectCalmRow = (el: HTMLElement) => {
  expectNoSideStripe(el);
  expect(el.className).toMatch(/(^|\s)(shadow-(?!none)|ring-|border(\s|$))/);
  const inset = /(?:^|\s)px?-([\d.]+)(?:\s|$)/.exec(el.className)?.[1];
  expect(Number(inset) * 4).toBeGreaterThanOrEqual(14);
};

describe("no coloured side stripe", () => {
  it("mzizi-listing-card row: a lift or a thin edge, no side edge, mineral only in the category badge", () => {
    const el = root(
      renderToStaticMarkup(
        <MziziListingCard
          variant="row"
          title="Harare Jazz Night"
          category="Music"
          mineral="gold"
        />,
      ),
    );
    expectCalmRow(el);
    expect(el.innerHTML).toMatch(/\bgold\b/);
  });

  it("mzizi-place-card row: a lift or a thin edge, no side edge, mineral only in the icon tile", () => {
    const el = root(
      renderToStaticMarkup(
        <MziziPlaceCard name="Harare Gardens" mineral="malachite" />,
      ),
    );
    expectCalmRow(el);
  });

  it("mzizi-alert-banner: full 1px border in the border colour, tinted background kept", () => {
    const el = root(
      renderToStaticMarkup(
        <MziziWeatherAlert
          type="Thunderstorm"
          severity="severe"
          headline="Severe storms"
        />,
      ),
    );
    expectNoSideStripe(el);
    expect(el.className.split(/\s+/)).toEqual(
      expect.arrayContaining(["border", "border-border"]),
    );
    expect(el.getAttribute("style")).toContain("background-color");
  });
});
