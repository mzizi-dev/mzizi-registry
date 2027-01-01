import { describe, expect, it } from "vitest";

import next from "../../lib/mzizi-next.json";
import { note, parts } from "../../scripts/mzizi-next.mjs";

const names = Object.keys(next.names);

describe("the note on a Rust part that Mzizi will write", () => {
  it("has the one form everywhere, and names only what lib/mzizi-next.json has", () => {
    const all = parts();
    expect(all.filter((p) => "wrong" in p)).toEqual([]);
    expect(all.length).toBeGreaterThan(0);
  });

  it("is read from the last line of the opening comment", () => {
    const line = "//! Mzizi next, once the language has: handlers; state.";
    expect(note(`//! A part.\n//!\n${line}\n\nuse a;\n`, names)).toEqual({
      waits: ["handlers", "state"],
    });
    expect(note("//! A part.\n", names)).toBeNull();
    for (const wrong of [
      "//! Mzizi next: handlers.",
      "//! Mzizi next, once the language has: handlers",
      "//! Mzizi next, once the language has: magic.",
      "//! Mzizi next, once the language has: state; state.",
      `${line}\n//! More.`,
      `use a;\n${line}`,
      "// TODO: Mzizi next",
    ]) {
      expect(note(wrong, names), wrong).toHaveProperty("wrong");
    }
  });

  it("names a row of the language's tracker, and the release that closed it", () => {
    for (const [name, { row, since }] of Object.entries(next.names)) {
      expect(row, name).toMatch(/^[CKPU]\d+$/);
      if (since !== null) expect(since, name).toMatch(/^\d+\.\d+\.\d+$/);
    }
  });
});
