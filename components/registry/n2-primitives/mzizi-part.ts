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

/** The country the app sells in, where it said so (`setAppCountry` in `money`). A price with no currency takes that country's. */
const country = () => (globalThis as { [key: symbol]: unknown })[Symbol.for("mzizi.country")];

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
    country: country(),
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
  return call<{ tree: Drawn }>(parts, part, {
    as: "tree",
    props,
    slots,
    country: country(),
  }).tree;
}

/**
 * The HTML of each of these slots that an Astro page filled, by name, as `draw` takes them. A slot
 * that holds nothing but space is an empty one.
 */
export async function filled(
  slots: { has(name: string): boolean; render(name: string): Promise<string> },
  names: readonly string[],
): Promise<Record<string, string>> {
  const found: [string, string][] = [];
  for (const name of names) {
    const html = slots.has(name) ? await slots.render(name) : "";
    if (html?.trim()) found.push([name, html]);
  }
  return Object.fromEntries(found);
}

/** One thing to do in a menu or an action sheet: a link, a button the app listens for, or one that sends a form. */
export interface MenuItem {
  label: string;
  /** Where it goes. */
  href?: string;
  /** What the app listens for, as `data-action`. */
  action?: string;
  /** The id of the form that it sends. */
  form?: string;
  /** A quiet line under the label, such as why it can't be done now. */
  note?: string;
  icon?: string;
  /** The keys that do the same, to read. */
  shortcut?: string;
  /** It is a choice, and this says whether it is on. */
  checked?: boolean;
  disabled?: boolean;
  destructive?: boolean;
}
