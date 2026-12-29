/**
 * On a phone the page's edge is clear on both sides (#948): the parts that draw it read
 * `--space-page-x`, and the page starts after the mineral strip.
 */
import { describe, expect, it } from "vitest";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const read = (path: string) => readFileSync(join(process.cwd(), path), "utf8");
const EDGE = "px-[min(var(--space-page-x,1.3125rem),21px)]";

describe("the page's edge on a phone", () => {
  it.each([
    "n7-shell/mzizi-header.tsx",
    "n7-shell/mzizi-footer.tsx",
    "n7-shell/mzizi-footer.rs",
    "n7-shell/app-shell.tsx",
    "n7-shell/app-shell.astro",
    "n6-pages/mzizi-page.tsx",
    "n6-pages/mzizi-feed-page.tsx",
    "n6-pages/mzizi-create-page.tsx",
    "n6-pages/mzizi-detail-page.tsx",
    "n6-pages/mzizi-detail-layout.tsx",
  ])("%s reads the page-edge token", (file) => {
    expect(read(`components/registry/${file}`)).toContain(EDGE);
  });

  it.each(["tsx", "astro"])(
    "the strip (%s) makes its own room, and only on a phone",
    (ext) => {
      const css = read(
        `components/registry/n3-brand/site-mineral-strip.${ext}`,
      ).replace(/\s+/g, "");
      expect(css).toMatch(
        /@media\(width<48rem\)\{(:global\()?body:has\(\.mineral-strip:not\(/,
      );
      expect(css).toContain("--strip-room:6px;padding-left:var(--strip-room)");
    },
  );

  it.each(["tsx", "rs"])(
    "the phone menu (%s) stands clear of the strip",
    (ext) => {
      const nav = read(`components/registry/n7-shell/mzizi-bottom-nav.${ext}`);
      expect(nav).toContain(
        "left-[calc(min(var(--space-page-x,1.3125rem),21px)+var(--strip-room,0px))]",
      );
    },
  );
});
