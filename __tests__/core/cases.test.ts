/**
 * The rules of each family as a browser runs them: the WebAssembly module, held to the cases the Rust tests are held to
 * (`mzizi-rs/crates/mzizi-core/tests/cases.rs` writes them).
 */
import { readFileSync } from "node:fs";
import path from "node:path";
import { describe, expect, test } from "vitest";

import {
  type Core,
  step,
} from "@/components/registry/n2-primitives/mzizi-core";

const ROOT = path.resolve(__dirname, "../..");
const PARTS: Record<string, string[]> = {
  feedback: ["notification", "toasts"],
  forms: ["calendar", "rating"],
  seating: ["seating"],
};

interface Case {
  say: string;
  input: { props: unknown };
  output: { error?: string };
}

for (const [family, parts] of Object.entries(PARTS)) {
  const bytes = readFileSync(
    path.join(ROOT, `components/registry/assets/mzizi-core-${family}.wasm`),
  );
  const browser = new WebAssembly.Instance(new WebAssembly.Module(bytes))
    .exports as unknown as Core;
  for (const part of parts) {
    const file = path.join(ROOT, `__tests__/fixtures/core/${part}.cases.json`);
    const { cases } = JSON.parse(readFileSync(file, "utf8")) as {
      cases: Case[];
    };
    describe(part, () => {
      test.each(cases.map((c) => [c.say, c] as const))("%s", (_name, c) => {
        const answer = () => step(browser, part, c.input);
        if (c.output.error) expect(answer).toThrow(c.output.error);
        else expect(answer()).toEqual(c.output);
      });
    });
  }
}
