/**
 * The least heights that `styles/pattern/` gives, by selector, so that a build with no class is held
 * to the same `min_height` clause as one that carries classes. The Rust suite does the same
 * (`mzizi-rs/crates/mzizi-roots/src/contract.rs`, `sheet_min_heights` and `dress`).
 */
import { readFileSync, readdirSync } from "node:fs";
import path from "node:path";
import { selectAll } from "css-select";
import { getOuterHTML } from "domutils";
import type { Element } from "domhandler";
import { parseDocument } from "htmlparser2";

const SHEETS = path.resolve(__dirname, "../../styles/pattern");

/** A rule of its own, not one inside a query or another rule: a height that only some screens get is no floor. */
function topRules(css: string): { selector: string; body: string }[] {
  const out: { selector: string; body: string }[] = [];
  let depth = 0;
  let selector = "";
  let body = "";
  for (const c of css.replace(/\/\*[\s\S]*?\*\//g, "")) {
    if (c === "{") depth += 1;
    else if (c === "}") {
      depth -= 1;
      if (depth > 0) continue;
      if (!selector.trim().startsWith("@"))
        out.push({ selector: selector.trim(), body });
      selector = body = "";
    } else if (depth === 0) selector += c;
    else if (depth === 1) body += c;
  }
  return out;
}

const heights = readdirSync(SHEETS)
  .filter((f) => f.endsWith(".css"))
  .sort()
  .flatMap((f) => topRules(readFileSync(path.join(SHEETS, f), "utf8")))
  .flatMap(({ selector, body }) => {
    const rem = [...body.matchAll(/(?:^|;)\s*min-height:\s*([\d.]+)rem/g)].at(
      -1,
    )?.[1];
    return rem ? [{ selector, px: Math.round(Number(rem) * 16) }] : [];
  });

/** The markup with each height a sheet gives written as the class the runner reads, on what has no class. */
export function dress(html: string): string {
  const page = parseDocument(html);
  const bare = new Set<unknown>(selectAll(":not([class])", page));
  for (const { selector, px } of heights) {
    // A selector for a state of the page (`:focus-visible`) is no height of the part.
    if (/::|:(?:hover|focus|active|has)/.test(selector)) continue;
    for (const el of selectAll(selector, page) as unknown as Element[]) {
      if (bare.has(el) && "attribs" in el)
        (el as Element).attribs.class = `min-h-[${px}px]`;
    }
  }
  return getOuterHTML(page);
}
