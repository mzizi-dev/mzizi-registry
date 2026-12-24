// Tailwind's `outline-none` sets the outline STYLE to none for every state, so an element that also asks
// for `focus-visible:outline-2` gets a 2px ring that is never drawn. Someone using a keyboard or a TV
// remote then can't see where they are. Browsers draw no outline on a mouse press, so leave it out.
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { expect, it } from "vitest";

const REGISTRY = join(__dirname, "..", "..", "components", "registry");

function walk(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const full = join(dir, name);
    if (statSync(full).isDirectory()) return walk(full);
    return /\.(tsx|astro|rs)$/.test(name) ? [full] : [];
  });
}

it("never switches off the focus ring it asks for", () => {
  const hidden = walk(REGISTRY).filter((file) =>
    [...readFileSync(file, "utf8").matchAll(/"[^"]*"|`[^`]*`/g)].some(
      ([text]) =>
        /(^|[\s"`])outline-none\s/.test(text) &&
        /focus-visible:outline-2\b/.test(text),
    ),
  );
  expect(hidden.map((file) => relative(REGISTRY, file))).toEqual([]);
});
