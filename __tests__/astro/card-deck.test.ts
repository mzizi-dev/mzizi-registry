/// <reference types="vite/client" />
/** The card deck filled from a list, as an app fills it: a card for each, and no more than it holds. */
import { experimental_AstroContainer as AstroContainer } from "astro/container";
import { beforeAll, describe, expect, test } from "vitest";

type Component = Parameters<AstroContainer["renderToString"]>[0];
const modules = import.meta.glob<{ default: Component }>(
  [
    "/components/registry/n2-primitives/card-deck.astro",
    "/__tests__/astro/fixtures/deck-of-three.astro",
  ],
  { eager: true },
);
const CardDeck =
  modules["/components/registry/n2-primitives/card-deck.astro"]!.default;
const DeckOfThree =
  modules["/__tests__/astro/fixtures/deck-of-three.astro"]!.default;

let container: AstroContainer;
beforeAll(async () => {
  container = await AstroContainer.create();
});

describe("card-deck.astro", () => {
  test("a page's own list becomes its cards, in order", async () => {
    const html = await container.renderToString(DeckOfThree);
    const cards = [
      ...html.matchAll(/aria-label="(\d of \d)"[^>]*><p[^>]*>(\w+)<\/p>/g),
    ];
    expect(cards.map((m) => [m[1], m[2]])).toEqual([
      ["1 of 3", "Harare"],
      ["2 of 3", "Mutare"],
      ["3 of 3", "Gweru"],
    ]);
    expect(html).toMatch(/data-core-src="[^"]*mzizi-core-layout[^"]*"/);
  });

  test("a deck that is too long says so, in place of leaving cards out", async () => {
    const slots = Object.fromEntries(
      Array.from({ length: 25 }, (_, i) => [`card-${i + 1}`, `<p>${i}</p>`]),
    );
    await expect(
      container.renderToString(CardDeck, { props: { label: "Cities" }, slots }),
    ).rejects.toThrow(/24 cards at most/);
  });
});
