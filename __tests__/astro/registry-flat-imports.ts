/**
 * The Vite plugin that lets a registry file import its neighbours by where they
 * install to. `vitest.astro.config.ts` says why; a built test site uses it too.
 */
import { existsSync, readdirSync } from "node:fs";
import path from "node:path";
import type { Plugin } from "vite";

const REGISTRY = path.resolve(import.meta.dirname, "../../components/registry");
const NODES = readdirSync(REGISTRY).filter((d) => /^n\d+-/.test(d));

export function registryFlatImports(): Plugin {
  return {
    name: "mzizi-registry-flat-imports",
    enforce: "pre",
    resolveId(source, importer) {
      if (!importer || !source.startsWith("./")) return null;
      const from = importer.split("?")[0];
      if (!from.startsWith(REGISTRY)) return null;
      if (existsSync(path.resolve(path.dirname(from), source))) return null;
      // A brand asset: `./assets/<file>` is `components/registry/assets/<file>`.
      if (source.startsWith("./assets/"))
        return path.join(REGISTRY, source.slice(2));
      const base = source.slice(2).replace(/\.js$/, "");
      const candidates = path.extname(base)
        ? [base]
        : [`${base}.ts`, `${base}.astro`];
      for (const node of NODES) {
        for (const file of candidates) {
          const p = path.join(REGISTRY, node, file);
          if (existsSync(p)) return p;
        }
      }
      return null;
    },
  };
}
