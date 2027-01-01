#!/usr/bin/env node
/**
 * Builds the Rust core (`mzizi-rs/crates/mzizi-core`) for the hosts that are not Rust and not native.
 *
 * For each family it writes two files from one source:
 *
 * - `components/registry/assets/mzizi-core-<family>.wasm`: what a browser downloads, once, after the
 *   page is shown.
 * - `components/registry/n2-primitives/mzizi-core-<family>-server.ts`: the same module as plain JavaScript
 *   (binaryen's wasm2js), for the server that draws the page. Some servers refuse to compile
 *   WebAssembly while they run, and all of them run JavaScript. It is never sent to a browser.
 *
 * Both are committed, so nobody who installs a part needs Rust. They hold the digest of the source
 * they were built from: `--check` compares that, because two Rust releases do not write the same
 * bytes, and `__tests__/core/` holds both files to the answers the Rust tests are held to.
 *
 *   node scripts/build-core.mjs           build (needs cargo and the wasm32-unknown-unknown target)
 *   node scripts/build-core.mjs --check   fail if a file is not from this source, or is too large
 */
import { execFileSync } from "node:child_process"
import { createHash } from "node:crypto"
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs"
import { tmpdir } from "node:os"
import { join, relative } from "node:path"
import { fileURLToPath } from "node:url"
import { brotliCompressSync } from "node:zlib"

const ROOT = fileURLToPath(new URL("..", import.meta.url))
const RUST = join(ROOT, "mzizi-rs")
const REGISTRY = join(ROOT, "components", "registry")

/**
 * The families a page can load, and the most each may weigh over the wire, in bytes after brotli. A
 * family that reaches its limit is split or trimmed; the limit is not raised to fit it.
 */
const FAMILIES = { events: 16_384, feedback: 16_384, forms: 16_384 }

/** Every Rust file the built files are made from. */
const SOURCES = (() => {
  const found = []
  const walk = (dir) => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const path = join(dir, entry.name)
      if (entry.isDirectory()) walk(path)
      else if (entry.name.endsWith(".rs")) found.push(path)
    }
  }
  walk(join(RUST, "crates/mzizi-core/src"))
  walk(join(RUST, "crates/mzizi-core-host/src"))
  return found.sort().map((path) => [relative(ROOT, path).replaceAll("\\", "/"), readFileSync(path, "utf8")])
})()

/**
 * The digest of what one family is built from: the shared files and its own. What is behind another
 * family's feature is left out, so a change to one family does not make the others out of date, and
 * two people can work on two families at once.
 */
function sourceOf(family) {
  const others = Object.keys(FAMILIES).filter((name) => name !== family)
  const digest = createHash("sha256")
  for (const [path, text] of SOURCES) {
    if (others.some((name) => path.includes(`/src/${name}/`))) continue
    const own = others.reduce(
      (text, name) => text.replace(new RegExp(`^[ \\t]*#\\[cfg\\(feature = "${name}"\\)\\]\\n.*\\n`, "gm"), ""),
      text
    )
    digest.update(path).update("\0").update(own)
  }
  return digest.digest("hex").slice(0, 16)
}

const files = (family) => ({
  wasm: join(REGISTRY, "assets", `mzizi-core-${family}.wasm`),
  server: join(REGISTRY, "n2-primitives", `mzizi-core-${family}-server.ts`),
})

if (process.argv.includes("--check")) {
  let bad = false
  const fail = (text) => {
    console.error(`✗ ${text}`)
    bad = true
  }
  for (const [family, most] of Object.entries(FAMILIES)) {
    const { wasm, server } = files(family)
    const source = sourceOf(family)
    if (!readFileSync(server, "utf8").includes(`source ${source}`))
      fail(`${relative(ROOT, server)} is not built from this source. Run: pnpm core:build`)
    const module = readFileSync(wasm)
    const mark = WebAssembly.Module.customSections(new WebAssembly.Module(module), "source")[0]
    if (!mark || Buffer.from(mark).toString() !== source)
      fail(`${relative(ROOT, wasm)} is not built from this source. Run: pnpm core:build`)
    const weight = brotliCompressSync(module).length
    if (weight > most) fail(`the ${family} core is ${weight} bytes over the wire, and may be ${most}`)
    else console.log(`✓ ${family}: ${weight} of ${most} bytes over the wire`)
  }
  process.exit(bad ? 1 : 0)
}

/** `module` with the digest of its source in a section of its own. */
function marked(module, source) {
  const text = (s) => Buffer.concat([Buffer.from([Buffer.byteLength(s)]), Buffer.from(s)])
  const body = Buffer.concat([text("source"), Buffer.from(source)])
  return Buffer.concat([module, Buffer.from([0, body.length]), body])
}

const tool = (name, ...args) =>
  execFileSync(process.execPath, [join(ROOT, "node_modules/binaryen/bin", name), ...args], {
    encoding: "utf8",
  })

/** The features rustc uses for this target; the first WebAssembly each browser since 2022 has. */
const FEATURES = [
  "--enable-bulk-memory",
  "--enable-sign-ext",
  "--enable-mutable-globals",
  "--enable-nontrapping-float-to-int",
  "--enable-multivalue",
  "--enable-reference-types",
]

const work = mkdtempSync(join(tmpdir(), "mzizi-core-"))
try {
  for (const family of Object.keys(FAMILIES)) {
    const build = (target, flags) => {
      execFileSync(
        "cargo",
        [
          "build", "--quiet", "--manifest-path", join(RUST, "Cargo.toml"), "-p", "mzizi-core-host",
          "--no-default-features", "--features", family, "--profile", "page",
          "--target", "wasm32-unknown-unknown", "--target-dir", target,
        ],
        { stdio: "inherit", env: { ...process.env, CARGO_TARGET_DIR: "", RUSTFLAGS: flags } }
      )
      return join(target, "wasm32-unknown-unknown/page/mzizi_core_host.wasm")
    }
    const { wasm, server } = files(family)
    const source = sourceOf(family)

    const small = join(work, "small.wasm")
    tool("wasm-opt", "-Oz", ...FEATURES, "--strip-debug", "--strip-producers", "--strip-target-features",
      build(join(work, "page"), ""), "-o", small)
    const module = marked(readFileSync(small), source)
    writeFileSync(wasm, module)

    // JavaScript has none of the newer instructions, so this one is built without them.
    const script = join(work, "server.js")
    tool("wasm2js", "-Oz", ...FEATURES, build(join(work, "server"), "-C target-cpu=mvp"), "-o", script)
    writeFileSync(server, serverModule(family, source, readFileSync(script, "utf8")))

    console.log(
      `✓ ${family}: ${module.length} bytes, ${brotliCompressSync(module).length} over the wire (may be ${FAMILIES[family]})`
    )
  }
} finally {
  rmSync(work, { recursive: true, force: true })
}

function serverModule(family, source, script) {
  return `/* eslint-disable */
// @ts-nocheck
// GENERATED by scripts/build-core.mjs from mzizi-rs/crates/mzizi-core, source ${source}. DO NOT EDIT.
//
// The rules under the ${family} parts, for the server that draws a page. A browser loads the same
// rules from ./assets/mzizi-core-${family}.wasm, so import this from a component's frontmatter and
// never from its <script>.

/** The rules of the ${family} family, as mzizi-core.ts calls them. */
export const core: {
  memory: { buffer: ArrayBuffer }
  alloc(len: number): number
  step(at: number, len: number, part: number): number
  done(): void
} = (() => {
${script
  .replace(/^export var (\w+) = (.+);$/gm, "  const $1 = $2;")
  .replace(/^export \{[^}]*\};?$/gm, "")
  .trim()}
  return { memory, alloc, step, done };
})()
`
}
