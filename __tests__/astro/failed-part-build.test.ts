/**
 * A page built ahead of time with a part that fails: the build stops, so a page
 * with a hole in it is never published. This runs a real `astro build`, because
 * only a build sets `Astro.isPrerendered`.
 */
import { execFile } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import path from "node:path";
import { promisify } from "node:util";
import { afterAll, expect, it } from "vitest";

// Inside the repository, so that the site finds `astro` and the registry's own packages.
const sites = path.resolve(__dirname, "../../node_modules/.cache");
mkdirSync(sites, { recursive: true });
const root = mkdtempSync(path.join(sites, "failed-part-"));
afterAll(() => rmSync(root, { recursive: true, force: true }));

const astro = path.resolve(__dirname, "../../node_modules/astro/bin/astro.mjs");
const plugin = path.resolve(__dirname, "registry-flat-imports.ts");
const fixture = path.resolve(__dirname, "fixtures/discover-shell-parts.astro");

const site = (fails?: string) => {
  const dir = path.join(root, fails ?? "whole");
  mkdirSync(path.join(dir, "src/pages"), { recursive: true });
  writeFileSync(
    path.join(dir, "src/pages/index.astro"),
    `---\nimport Shell from ${JSON.stringify(fixture)};\n---\n<html lang="en"><head><title>Events</title></head><body><Shell${fails ? ` fails="${fails}"` : ""} /></body></html>\n`,
  );
  writeFileSync(
    path.join(dir, "astro.config.ts"),
    `import { registryFlatImports } from ${JSON.stringify(plugin)};\nexport default { vite: { plugins: [registryFlatImports()] } };\n`,
  );
  return {
    page: path.join(dir, "dist/index.html"),
    built: promisify(execFile)(
      process.execPath,
      [astro, "build", "--root", dir],
      {
        env: {
          ...process.env,
          ASTRO_TELEMETRY_DISABLED: "1",
          NODE_ENV: "production",
        },
      },
    ),
  };
};

it(
  "builds a page whose parts all work, and publishes nothing where a part fails",
  { timeout: 90_000 },
  async () => {
    const whole = site();
    const broken = site("footer");
    const [works, fails] = await Promise.allSettled([
      whole.built,
      broken.built,
    ]);
    expect(works).toMatchObject({ status: "fulfilled" });
    expect(existsSync(whole.page)).toBe(true);
    expect(fails.status).toBe("rejected");
    expect(String((fails as PromiseRejectedResult).reason.stderr)).toContain(
      "connect postgres",
    );
    expect(existsSync(broken.page)).toBe(false);
  },
);
