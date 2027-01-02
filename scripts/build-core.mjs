#!/usr/bin/env node
/**
 * Builds the Rust under the parts for the hosts that are not Rust and not native.
 *
 * - `components/registry/assets/mzizi-core-<family>.wasm`, for each family of parts with rules: the
 *   rules (`mzizi-rs/crates/mzizi-core`), which a browser downloads once, after the page is shown. A
 *   family of parts that are written in Mzizi comes from their `.mz` files.
 * - `components/registry/n2-primitives/mzizi-parts-server.ts`: every part, drawn
 *   (`mzizi-rs/crates/mzizi-roots`), for the server of an Astro or a React app. It is JavaScript
 *   (binaryen's wasm2js), because some servers refuse to compile WebAssembly while they run and all
 *   of them run JavaScript. It is never sent to a browser.
 *
 * Both are committed, so nobody who installs a part needs Rust. They hold the digest of the source
 * they were built from: `--check` compares that, because two Rust releases do not write the same
 * bytes, and the tests hold both files to what the Rust tests are held to.
 *
 *   node scripts/build-core.mjs           build (needs cargo and the wasm32-unknown-unknown target, and
 *                                         MZ, as scripts/check-mz.mjs does)
 *   node scripts/build-core.mjs --check   fail if a file is not from this source, or is too large
 */
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  mkdtempSync,
  readFileSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { brotliCompressSync } from "node:zlib";

import { minifySync } from "vite";

import { closure, sources, stage } from "./mz-stage.mjs";

const ROOT = fileURLToPath(new URL("..", import.meta.url));
const RUST = join(ROOT, "mzizi-rs");
const REGISTRY = join(ROOT, "components", "registry");

/**
 * The families a page can load, and the most each may weigh over the wire, in bytes after brotli. A
 * family that reaches its limit is split or trimmed; the limit is not raised to fit it.
 */
const FAMILIES = {
  events: 16_384,
  feedback: 16_384,
  forms: 16_384,
  layout: 16_384,
  tickets: 16_384,
};

/** The families whose parts are written in Mzizi, and the parts, by their names there. */
const WRITTEN = { tickets: ["mzizi_registration_card"] };
const written = (family) => closure(sources(ROOT), WRITTEN[family]);
const PIN = join(ROOT, "scripts", "mz-commit");

/** What the built files are made from, in these crates, each text as `read` gives it. */
function digestOf(crates, read = (path) => readFileSync(path)) {
  const found = [];
  const walk = (dir) => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const path = join(dir, entry.name);
      // `mzizi-roots/src/styles` is the stylesheets a Rust app serves. Drawing a part never reads them.
      if (entry.isDirectory()) entry.name === "styles" || walk(path);
      else if (entry.name.endsWith(".rs")) found.push(path);
    }
  };
  for (const crate of crates) walk(join(RUST, "crates", crate, "src"));
  const digest = createHash("sha256");
  for (const path of found.sort()) {
    const text = read(path);
    if (text === null) continue;
    digest
      .update(relative(ROOT, path).replaceAll("\\", "/"))
      .update("\0")
      .update(text);
  }
  return digest.digest("hex").slice(0, 16);
}

/**
 * The digest of what one family is built from: the shared files and its own. What is behind another
 * family's feature is left out, so a change to one family does not make the others out of date, and
 * two people can work on two families at once.
 */
function sourceOf(family) {
  if (WRITTEN[family]) {
    const digest = createHash("sha256").update(
      readFileSync(PIN, "utf8").trim(),
    );
    for (const { name, source } of written(family))
      digest.update(`\0${name}\0${source}`);
    return digest.digest("hex").slice(0, 16);
  }
  const others = Object.keys(FAMILIES).filter(
    (name) => name !== family && !WRITTEN[name],
  );
  return digestOf(["mzizi-core", "mzizi-core-host"], (path) =>
    others.some((name) => path.replaceAll("\\", "/").includes(`/src/${name}/`))
      ? null
      : others.reduce(
          (text, name) =>
            text.replace(
              new RegExp(
                `^[ \\t]*#\\[cfg\\(feature = "${name}"\\)\\]\\n.*\\n`,
                "gm",
              ),
              "",
            ),
          readFileSync(path, "utf8"),
        ),
  );
}

const partsSource = digestOf([
  "mzizi-core",
  "mzizi-core-host",
  "mzizi-roots",
  "mzizi-written",
]);
const PARTS = join(REGISTRY, "n2-primitives", "mzizi-parts-server.ts");

const wasmOf = (family) =>
  join(REGISTRY, "assets", `mzizi-core-${family}.wasm`);

/** Whether a family's module is built from its source as it is now. */
function isCurrent(family) {
  const module = new WebAssembly.Module(readFileSync(wasmOf(family)));
  const [mark] = WebAssembly.Module.customSections(module, "source");
  return !!mark && Buffer.from(mark).toString() === sourceOf(family);
}

if (process.argv.includes("--check")) {
  let bad = false;
  const fail = (text) => {
    console.error(`✗ ${text}`);
    bad = true;
  };
  for (const [family, most] of Object.entries(FAMILIES)) {
    const wasm = wasmOf(family);
    const module = readFileSync(wasm);
    if (!isCurrent(family))
      fail(
        `${relative(ROOT, wasm)} is not built from this source. Run: pnpm core:build`,
      );
    const weight = brotliCompressSync(module).length;
    if (weight > most)
      fail(
        `the ${family} core is ${weight} bytes over the wire, and may be ${most}`,
      );
    else console.log(`✓ ${family}: ${weight} of ${most} bytes over the wire`);
  }
  if (!readFileSync(PARTS, "utf8").includes(`source ${partsSource}`))
    fail(
      `${relative(ROOT, PARTS)} is not built from this source. Run: pnpm core:build`,
    );
  process.exit(bad ? 1 : 0);
}

/** `module` with the digest of its source in a section of its own. */
function marked(module, source) {
  const text = (s) =>
    Buffer.concat([Buffer.from([Buffer.byteLength(s)]), Buffer.from(s)]);
  const body = Buffer.concat([text("source"), Buffer.from(source)]);
  return Buffer.concat([module, Buffer.from([0, body.length]), body]);
}

const tool = (name, ...args) =>
  execFileSync(
    process.execPath,
    [join(ROOT, "node_modules/binaryen/bin", name), ...args],
    {
      encoding: "utf8",
    },
  );

/** The features rustc uses for this target; the first WebAssembly each browser since 2022 has. */
const FEATURES = [
  "--enable-bulk-memory",
  "--enable-sign-ext",
  "--enable-mutable-globals",
  "--enable-nontrapping-float-to-int",
  "--enable-multivalue",
  "--enable-reference-types",
];

const work = mkdtempSync(join(tmpdir(), "mzizi-core-"));

function build(feature, target, flags) {
  execFileSync(
    "cargo",
    [
      "build",
      "--quiet",
      "--manifest-path",
      join(RUST, "Cargo.toml"),
      "-p",
      "mzizi-core-host",
      "--no-default-features",
      "--features",
      feature,
      "--profile",
      "page",
      "--target",
      "wasm32-unknown-unknown",
      "--target-dir",
      target,
    ],
    {
      stdio: "inherit",
      env: { ...process.env, CARGO_TARGET_DIR: "", RUSTFLAGS: flags },
    },
  );
  return join(target, "wasm32-unknown-unknown/page/mzizi_core_host.wasm");
}

/** The module `mz` makes of these parts, whose crate says how to build it for a page. */
function buildWritten(family) {
  const { MZ } = process.env;
  if (!MZ)
    throw new Error(
      `a part of ${family} changed, and it is written in Mzizi: set MZ to the \`mz\` at scripts/mz-commit (see the header of scripts/check-mz.mjs)`,
    );
  const from = join(work, "mz", family);
  const crate = join(work, "mz", `${family}-lib`);
  stage(written(family), from);
  execFileSync(MZ, ["build", "--lib", from, "--out", crate]);
  const page = [
    "--features",
    "page",
    "--crate-type",
    "cdylib",
    "--target",
    "wasm32-unknown-unknown",
  ];
  execFileSync(
    "cargo",
    ["rustc", "--quiet", "--release", "--offline", ...page],
    {
      cwd: crate,
      stdio: "inherit",
      env: {
        ...process.env,
        CARGO_TARGET_DIR: join(crate, "target"),
        RUSTFLAGS: "",
      },
    },
  );
  return join(
    crate,
    "target/wasm32-unknown-unknown/release",
    `mz_${family}.wasm`,
  );
}

try {
  for (const family of Object.keys(FAMILIES)) {
    // Somebody who changed nothing in Mzizi needs no `mz`.
    if (WRITTEN[family] && !process.env.MZ && isCurrent(family)) {
      console.log(`✓ ${family}: as it was, with nothing in Mzizi changed`);
      continue;
    }
    const small = join(work, "small.wasm");
    tool(
      "wasm-opt",
      "-Oz",
      ...FEATURES,
      "--strip-debug",
      "--strip-producers",
      "--strip-target-features",
      WRITTEN[family]
        ? buildWritten(family)
        : build(family, join(work, "page"), ""),
      "-o",
      small,
    );
    const module = marked(readFileSync(small), sourceOf(family));
    writeFileSync(wasmOf(family), module);

    console.log(
      `✓ ${family}: ${module.length} bytes, ${brotliCompressSync(module).length} over the wire (may be ${FAMILIES[family]})`,
    );
  }

  // JavaScript has none of the newer instructions, so this one is built without them.
  const script = join(work, "parts.js");
  tool(
    "wasm2js",
    "-Oz",
    ...FEATURES,
    build("parts", join(work, "server"), "-C target-cpu=mvp"),
    "-o",
    script,
  );
  const { code: small, errors } = minifySync(
    "parts.js",
    readFileSync(script, "utf8"),
    {
      module: true,
      // Folding statements into one expression nests them deeper than ESLint can read.
      compress: false,
      // A short name can be one the style checks look for, such as `cn`.
      mangle: false,
    },
  );
  if (errors.length) throw new Error(errors[0].message);
  writeFileSync(PARTS, partsModule(small));
  console.log(`✓ parts: ${small.length} bytes, on the server only`);
} finally {
  rmSync(work, { recursive: true, force: true });
}

function partsModule(script) {
  return `/* eslint-disable */
// @ts-nocheck
// GENERATED by scripts/build-core.mjs from mzizi-rs/crates/mzizi-roots, source ${partsSource}. DO NOT EDIT.
//
// Every Mzizi part, drawn by the Rust that a Rust app calls. It is for the server that draws a page:
// import it through mzizi-part.ts, from a component's frontmatter and never from its <script>.

/** The parts, as mzizi-part.ts calls them. */
export const parts: {
  memory: { buffer: ArrayBuffer }
  alloc(len: number): number
  step(at: number, len: number, part: number): number
  done(): void
} = (() => {
${script
  .replace(/export\s*(?:var|const|let)\s+/g, "const ")
  .replace(/export\s*\{[^}]*\};?/g, "")
  .trim()}
return { memory, alloc, step, done };
})()
`;
}
