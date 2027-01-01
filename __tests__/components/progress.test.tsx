/** The progress bar's fill and reading (#718), held to the Rust build's rendered goldens. */
import { readFileSync } from "node:fs";
import path from "node:path";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";

import { Progress } from "@/components/registry/n2-primitives/progress";

const render = (value: number | null | undefined, max?: number) =>
  renderToStaticMarkup(<Progress value={value} max={max} />);
const shift = (html: string) =>
  Number(/translateX\(-([\d.]+)%\)/.exec(html)?.[1]);
const attr = (html: string, name: string) =>
  new RegExp(`${name}="([^"]*)"`).exec(html)?.[1];

describe("Progress", () => {
  it.each([
    [25, 50, 50],
    [3, 4, 25],
    [40, 100, 60],
    [40, undefined, 60],
    [80, 50, 0],
    [-5, 50, 100],
    [0, 0, 0],
    [null, 100, 100],
    [undefined, undefined, 100],
  ])("value %s of %s is shifted %s%%", (value, max, expected) => {
    expect(shift(render(value, max))).toBe(expected);
  });

  it("tells a screen reader the same reading the bar draws", () => {
    const half = render(25, 50);
    expect(attr(half, "aria-valuenow")).toBe("25");
    expect(attr(half, "aria-valuemax")).toBe("50");
    expect(attr(render(50, 50), "data-state")).toBe("complete");
    expect(attr(render(0, 0), "data-state")).toBe("complete");
    expect(attr(render(null), "data-state")).toBe("indeterminate");
    expect(render(null)).not.toContain("aria-valuenow");
  });

  it.each([
    ["default", 12, 30],
    ["done", 5, 0],
    ["over", 42, 30],
    ["under", -4, 100],
    ["unknown", null, 100],
  ])("reads what the Rust build reads: %s", (golden, value, max) => {
    const rust = readFileSync(
      path.resolve(
        __dirname,
        `../../mzizi-rs/crates/mzizi-roots/tests/goldens/progress/${golden}.html`,
      ),
      "utf8",
    );
    const bar = /<progress [^>]*>/.exec(rust)![0];
    const react = render(value, max);
    expect(attr(react, "aria-valuenow")).toBe(attr(bar, " value"));
    expect(attr(react, "aria-valuemax")).toBe(attr(bar, " max"));
  });
});
