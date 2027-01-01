#!/usr/bin/env node
// The Rust parts still to write in Mzizi, and what each waits for.
//
//   pnpm mzizi:next
//
// A part that is Rust only because the language could not say it yet ends its opening comment
// with one line (AGENTS.md, "The note to switch it"):
//
//   //! Mzizi next, once the language has: handlers; state.
//
// This reads those lines, so the list is never written down and never out of date.
// `lib/mzizi-next.json` has the names a line may use and the release of the language that
// brought each one. `__tests__/registry/mzizi-next.test.ts` holds every line to the form.

import { readFileSync, readdirSync } from "node:fs";
import { join, relative, sep } from "node:path";

const ROOT = process.cwd();
const PLACES = ["components/registry", "mzizi-rs/crates"];
const LINE = /^\/\/! Mzizi next, once the language has: (.+)\.$/;

/** Every `.rs` that is written by hand: a crate's `generated/` copies what is listed already. */
function files(dir) {
  return readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
    if (e.isDirectory()) {
      return ["generated", "target", "node_modules"].includes(e.name)
        ? []
        : files(join(dir, e.name));
    }
    return e.name.endsWith(".rs") ? [join(dir, e.name)] : [];
  });
}

/**
 * What a file's note says, `null` when it has none, or what is wrong with it.
 * @param {string} source
 * @param {string[]} names
 * @returns {null | { waits: string[] } | { wrong: string }}
 */
export function note(source, names) {
  const lines = source.split("\n");
  const at = lines.findIndex((l) => /mzizi next/i.test(l));
  if (at === -1) return null;
  const match = LINE.exec(lines[at]);
  if (!match)
    return {
      wrong: "write it as `//! Mzizi next, once the language has: a; b.`",
    };
  if (lines[at + 1]?.startsWith("//!")) {
    return { wrong: "it is the last line of the file's opening comment" };
  }
  if (lines.slice(0, at).some((l) => !l.startsWith("//!"))) {
    return { wrong: "it is in the file's opening comment" };
  }
  const waits = match[1].split("; ");
  const unknown = waits.filter((w) => !names.includes(w));
  if (unknown.length > 0) {
    return {
      wrong: `lib/mzizi-next.json has no name for ${unknown.join(", ")}`,
    };
  }
  if (new Set(waits).size < waits.length)
    return { wrong: "it names one thing twice" };
  return { waits };
}

/** Every part with a note: its file, and what it still waits for. */
export function parts() {
  const { names } = JSON.parse(
    readFileSync(join(ROOT, "lib/mzizi-next.json"), "utf8"),
  );
  const known = Object.keys(names);
  return PLACES.flatMap((p) => files(join(ROOT, p)))
    .sort()
    .flatMap((path) => {
      const found = note(readFileSync(path, "utf8"), known);
      if (!found) return [];
      const file = relative(ROOT, path).split(sep).join("/");
      if ("wrong" in found) return [{ file, wrong: found.wrong, waits: [] }];
      return [{ file, waits: found.waits.filter((w) => !names[w].since) }];
    });
}

if (process.argv[1]?.endsWith("mzizi-next.mjs")) {
  const all = parts();
  const wrong = all.filter((p) => p.wrong);
  const ready = all.filter((p) => !p.wrong && p.waits.length === 0);
  const waiting = all.filter((p) => p.waits.length > 0);
  console.log(`${all.length} Rust parts are to be written in Mzizi.`);
  console.log(
    `\n${ready.length} wait for nothing in their note, so they can be tried now:`,
  );
  for (const p of ready) console.log(`  ${p.file}`);
  const count = new Map();
  for (const w of waiting.flatMap((p) => p.waits))
    count.set(w, (count.get(w) ?? 0) + 1);
  console.log(`\n${waiting.length} wait for the language:`);
  for (const [w, n] of [...count].sort((a, b) => b[1] - a[1]))
    console.log(`  ${n}  ${w}`);
  for (const p of waiting) console.log(`  ${p.file}: ${p.waits.join("; ")}`);
  for (const p of wrong) console.error(`✖ ${p.file}: ${p.wrong}`);
  process.exitCode = wrong.length > 0 ? 1 : 0;
}
