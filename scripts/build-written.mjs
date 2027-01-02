#!/usr/bin/env node
/**
 * Lowers the parts that are written in Mzizi to `mzizi-rs/crates/mzizi-written/src`, with `mz build --lib`.
 *
 * A part is one of them when the `.rs` beside its `.mz` re-exports `mzizi_written::<name>`. The result is
 * committed, so that nobody who uses a part needs `mz`.
 *
 *   MZ=/path/to/mz node scripts/build-written.mjs           write it (needs rustfmt)
 *   MZ=/path/to/mz node scripts/build-written.mjs --check   fail if it is not what the sources give
 */
import { execFileSync } from "node:child_process"
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs"
import { tmpdir } from "node:os"
import { join } from "node:path"
import { fileURLToPath } from "node:url"

import { closure, sources, stage } from "./mz-stage.mjs"

const ROOT = fileURLToPath(new URL("..", import.meta.url))
const TO = join(ROOT, "mzizi-rs", "crates", "mzizi-written", "src")
const MZ = process.env.MZ
if (!MZ || !existsSync(MZ)) {
  console.error("✖ set MZ to the `mz` that scripts/mz-commit names (see the header of scripts/check-mz.mjs).")
  process.exit(1)
}

const work = mkdtempSync(join(tmpdir(), "mzizi-written-"))
try {
  const all = sources(ROOT)
  const parts = all.filter((f) => f.component && f.written).map((f) => f.name)
  stage(closure(all, parts), join(work, "written"))
  const out = join(work, "out")
  process.stdout.write(
    execFileSync(MZ, ["build", "--lib", "written", "--out", out], { cwd: work, encoding: "utf8" })
  )
  execFileSync("rustfmt", ["--edition", "2024", join(out, "src", "lib.rs")], { stdio: "inherit" })
  const made = new Map(
    readdirSync(join(out, "src"))
      .sort()
      .map((file) => [file, readFileSync(join(out, "src", file), "utf8")])
  )
  const here = existsSync(TO) ? readdirSync(TO) : []
  const wrong = [
    ...here.filter((file) => !made.has(file)),
    ...[...made].filter(([file, text]) => !here.includes(file) || readFileSync(join(TO, file), "utf8") !== text).map(([file]) => file),
  ]
  if (process.argv.includes("--check")) {
    if (wrong.length) {
      console.error(`✖ not what the .mz files give: ${wrong.join(", ")}. Run: pnpm mz:build`)
      process.exitCode = 1
    } else console.log(`✓ mzizi-written is what its ${parts.length} parts give`)
  } else {
    mkdirSync(TO, { recursive: true })
    for (const file of here) if (!made.has(file)) rmSync(join(TO, file))
    for (const [file, text] of made) writeFileSync(join(TO, file), text)
    console.log(`✓ wrote ${made.size} files for ${parts.length} parts, ${wrong.length} changed`)
  }
} finally {
  rmSync(work, { recursive: true, force: true })
}
