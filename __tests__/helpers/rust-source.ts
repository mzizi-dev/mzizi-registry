import { readFileSync } from "node:fs";

/**
 * What a Rust part is written in. One that is written in the Mzizi language has its markup in the `.mz`
 * beside it, and its `.rs` only gives it the names the other parts have, so its source is both.
 */
export function rustSource(file: string): string {
  const source = readFileSync(file, "utf8");
  if (!file.endsWith(".rs") || !source.includes("mzizi_written::"))
    return source;
  return `${source}\n${readFileSync(file.replace(/\.rs$/, ".mz"), "utf8")}`;
}
