/**
 * EVERY CLASS-FREE RUST PART HAS A LOOK (Refs #708, #973).
 *
 * A Mzizi Roots component that writes no class is drawn only by `styles/pattern/`, which finds it by its
 * `data-slot`. One that no sheet names shows as plain browser text and boxes, and nothing else says so:
 * beta.mzizi.dev found it by looking. This list does it here, before a release, and may only shrink.
 *
 * A component still listed in contracts/unstyled-baseline.json carries classes of its own, so it is left out.
 */
import { existsSync, readFileSync, readdirSync } from "node:fs";
import path from "node:path";
import { describe, expect, test } from "vitest";

const ROOT = path.resolve(__dirname, "../..");
const read = (f: string) => readFileSync(path.join(ROOT, f), "utf8");

/** No sheet names these yet. Give one its rules in its family's sheet, then take it off. Never add one. */
const WAITING = ["chart"];

/** These look right with no rule of their own. */
const NEEDS_NONE: Record<string, string> = {
  "app-money": "an amount in a run of text, which takes the text's own style",
  "job-board-page": "a page whose search, list and cards bring their own look",
  "site-head-meta": "what belongs in a page's head, which nobody sees",
  "discover-meta": "the same, for a Discover page",
  "site-icon": "an SVG that carries its size and stroke as attributes",
};

/** `record::card("article", …)` is the frame that `mzizi-records.css` draws, whatever is in it. */
const FRAMED = /\bcard\(\s*"[a-z]+",\s*"[\w-]+"/;

/** What the crate compiles: a committed copy of each component's registry file, held by `rust:generate:check`. */
const GENERATED = "mzizi-rs/crates/mzizi-roots/src/generated";
const styled = new Set(
  (
    JSON.parse(read("contracts/unstyled-baseline.json")) as { files: string[] }
  ).files.map((f) => path.basename(f)),
);

/** The slots every pattern sheet names, comments removed. */
const named = new Set(
  readdirSync(path.join(ROOT, "styles/pattern"))
    .filter((f) => f.endsWith(".css"))
    .flatMap((f) => [
      ...read(`styles/pattern/${f}`)
        .replace(/\/\*[\s\S]*?\*\//g, "")
        .matchAll(/\[data-slot="([\w-]+)"/g),
    ])
    .map((m) => m[1]!),
);

/** The `.mz` that a copied `.rs` is written in, from its own node. */
function mzizi(file: string): string {
  const name = file.replace(/\.rs$/, ".mz");
  const node = readdirSync(path.join(ROOT, "components/registry")).find((n) =>
    existsSync(path.join(ROOT, "components/registry", n, name)),
  );
  return read(`components/registry/${node}/${name}`);
}

/** Class-free Roots components that write at least one `data-slot`, with the slots they write. */
const parts = readdirSync(path.join(ROOT, GENERATED))
  .filter((file) => file.endsWith(".rs") && !styled.has(file))
  .map((file) => {
    const code = read(`${GENERATED}/${file}`).split("#[cfg(test)]")[0]!;
    const slots = new Set(
      [...code.matchAll(/"data-slot",\s*"([\w-]+)"/g)].map((m) => m[1]!),
    );
    // `slot("card", …)`: a component's own helper for an element with a slot.
    for (const m of code.matchAll(/\bslot\(\s*"([\w-]+)"/g)) slots.add(m[1]!);
    // One that is written in Mzizi has its markup in its `.mz`.
    if (code.includes("mzizi_written::"))
      for (const m of mzizi(file).matchAll(/^ +slot = "([\w-]+)"$/gm))
        slots.add(m[1]!);
    // `card("article", "…")` and `page.node("…", …)`: the frames of `mzizi-roots/src/record.rs`.
    for (const m of code.matchAll(
      /\bcard\(\s*"[a-z]+",\s*"([\w-]+)"|\bpage\s*\.node\(\s*"([\w-]+)"/g,
    ))
      slots.add((m[1] ?? m[2])!);
    return {
      name: path.basename(file, ".rs"),
      slots: [...slots],
      framed: FRAMED.test(code),
    };
  })
  .filter((p) => p.slots.length > 0);

describe("every class-free Rust part has a look", () => {
  test("the scan reads the components", () => {
    expect(parts.length).toBeGreaterThan(10);
    expect(parts.find((p) => p.name === "payment-status")?.slots).toContain(
      "payment-status",
    );
  });

  test("the parts no sheet names are the ones listed here", () => {
    const bare = parts
      .filter(
        (p) =>
          !(p.name in NEEDS_NONE) &&
          !p.framed &&
          !p.slots.some((s) => named.has(s)),
      )
      .map((p) => p.name)
      .sort();
    expect(
      bare,
      "a part with no look gets rules in its family's sheet; one that has them leaves WAITING",
    ).toEqual(WAITING);
  });

  test("no exception is out of date", () => {
    for (const name of Object.keys(NEEDS_NONE)) {
      const part = parts.find((p) => p.name === name);
      expect(part, `${name} is gone: remove its exception`).toBeDefined();
      expect(
        part!.slots.some((s) => named.has(s)),
        `${name} has a look now: remove its exception`,
      ).toBe(false);
    }
  });
});
