/**
 * A Mzizi part in a page that is not Rust. The part is written once, in Rust
 * (`mzizi-rs/crates/mzizi-roots`), and this asks it for its markup: the props go in
 * by the names its contract gives them, and the finished HTML comes out. An `.astro`
 * file of a few lines puts that where the part belongs, so there is no second copy of
 * the markup to keep the same.
 *
 * It runs where the page is drawn (a build, or a server). Nothing of it is sent to a
 * browser.
 */
import { call } from "./mzizi-core";
import { parts } from "./mzizi-parts-server";

/** An element, by its tag, its attributes and what is in it; a text; a place for a slot; or several together. */
export type Drawn =
  | string
  | null
  | { slot: string }
  | [tag: string, attributes: Record<string, string>, children: Drawn[]]
  | { all: Drawn[] };

/**
 * A part as HTML. `slots` holds the HTML of each slot the page filled: the part says
 * where it goes, and only the part can, because every `<` in a text or an attribute
 * is escaped. It throws where a prop is wrong, and says which.
 */
export function draw(
  part: string,
  props: object,
  slots: Record<string, string> = {},
): string {
  const { html } = call<{ html: string }>(parts, part, {
    props,
    slots: Object.keys(slots),
  });
  return html.replace(
    /<!--mzizi-slot:([a-zA-Z0-9_-]+)-->/g,
    (_, name: string) => slots[name] ?? "",
  );
}

/** A part as elements, for a framework that builds them itself. */
export function drawTree(
  part: string,
  props: object,
  slots: string[] = [],
): Drawn {
  return call<{ tree: Drawn }>(parts, part, { as: "tree", props, slots }).tree;
}
