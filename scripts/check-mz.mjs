#!/usr/bin/env node
// Check every `.mz` in the registry: `mz check`, and `mz contract` for each component.
//
// A component written in Mzizi is the source its Rust build is made of (scripts/build-written.mjs), or,
// where the `.rs` beside it is still written by hand, a third build of the same contract. Either way a
// `.mz` that nothing checks is bytes no toolchain verifies, so this runs in CI.
//
// `mz` is the Mzizi language's own command, built at the commit in `scripts/mz-commit`. Point MZ at it:
//
//   cargo install --locked --root /tmp/mz --git https://github.com/mzizi-dev/mzizi \
//     --rev "$(cat scripts/mz-commit)" --features driver --bin mz-driver mzizi-lang-compiler
//   MZ=/tmp/mz/bin/mz-driver pnpm mz:check
//
// An import names a file beside the one that asks, and the registry keeps a file for each node, so they
// are laid out side by side first (scripts/mz-stage.mjs).

import { execFileSync } from "node:child_process"
import { existsSync, mkdtempSync, rmSync } from "node:fs"
import { tmpdir } from "node:os"
import { join, relative } from "node:path"

import { sources, stage } from "./mz-stage.mjs"

const ROOT = process.cwd()
const MZ = process.env.MZ

if (!MZ || !existsSync(MZ)) {
  console.error("✖ set MZ to the `mz` at the commit in scripts/mz-commit (see the header of scripts/check-mz.mjs).")
  process.exit(1)
}

const files = sources(ROOT)
const dir = mkdtempSync(join(tmpdir(), "mz-check-"))
let failed = 0
let clauses = 0
try {
  stage(files, dir)
  for (const { name, path, component } of files) {
    const rel = relative(ROOT, path)
    // A module has no contract of its own: the components that use it have.
    for (const command of component ? ["check", "contract"] : ["check"]) {
      let out
      try {
        out = execFileSync(MZ, [command, "--agent", join(dir, `${name}.mz`)], { encoding: "utf8" })
      } catch (e) {
        failed++
        console.error(`✖ mz ${command} ${rel}\n${e.stdout ?? ""}${e.stderr ?? ""}`)
        continue
      }
      const summary = out
        .trim()
        .split("\n")
        .map((l) => JSON.parse(l))
        .find((d) => d.summary)
      if (summary?.warnings) {
        failed++
        console.error(`✖ mz ${command} ${rel}: ${summary.warnings} warning(s)\n${out}`)
      }
      if (command === "contract") clauses += summary?.contract_clauses ?? 0
    }
  }
} finally {
  rmSync(dir, { recursive: true, force: true })
}

if (failed) process.exit(1)
console.log(`✓ ${files.length} Mzizi file(s) check clean; ${clauses} contract clause(s) hold.`)
