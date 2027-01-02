/**
 * THE CRATES PUBLISH IN AN ORDER THAT WORKS (Refs #710).
 *
 * `publish-crates.yml` runs only on main, so a crate that gains a dependency used to break it after the
 * merge. This holds its list to the Cargo.toml files before one.
 */
import { existsSync, readFileSync, readdirSync } from "node:fs";
import path from "node:path";
import { expect, test } from "vitest";

const ROOT = path.resolve(__dirname, "..");
const CRATES = path.join(ROOT, "mzizi-rs/crates");

/** Every crate that is published, with its Cargo.toml. */
const crates = new Map(
  readdirSync(CRATES)
    .filter((name) => existsSync(path.join(CRATES, name, "Cargo.toml")))
    .map(
      (name) =>
        [
          name,
          readFileSync(path.join(CRATES, name, "Cargo.toml"), "utf8"),
        ] as const,
    )
    .filter(([, toml]) => !/^publish\s*=\s*false/m.test(toml)),
);

const order = readFileSync(
  path.join(ROOT, ".github/workflows/publish-crates.yml"),
  "utf8",
)
  .match(/^ +order=\(\n([\s\S]*?)\n +\)/m)![1]!
  .trim()
  .split(/\s+/);

test("the list names every published crate once", () => {
  expect([...order].sort()).toEqual([...crates.keys()].sort());
});

test.each(order)("%s comes after the crates it depends on", (name) => {
  const before = order.slice(0, order.indexOf(name));
  const needs = [
    ...crates
      .get(name)!
      .matchAll(/^([\w-]+)\s*=\s*\{[^}]*path\s*=\s*"\.\.\//gm),
  ].map((m) => m[1]!);
  expect(needs.filter((dep) => !before.includes(dep))).toEqual([]);
});
