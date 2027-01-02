/// <reference types="vite/client" />
/**
 * The Astro implementations (`components/registry/n<N>-*\/<name>.astro`) against
 * their component contracts (contracts/).
 *
 * Every contract names the registry item whose `.astro` implements it
 * (`implementations.astro.registry`). This renders that file in every named
 * state through Astro's container API, with NO framework renderer registered
 * (a component that reached for React would fail here), and evaluates the
 * `contract … end` clauses, the selector checks, the density table, the
 * brand-overlay rule and the no-JS rule, with contracts/runner.ts. A clause the
 * runner cannot evaluate fails (RFC-0006 FM-12).
 *
 * Coverage runs both ways: every contract has an `.astro`, and every `.astro`
 * in the registry implements exactly one contract.
 */
import { readFileSync, readdirSync } from "node:fs";
import path from "node:path";
import { experimental_AstroContainer as AstroContainer } from "astro/container";
import { beforeAll, describe, expect, test } from "vitest";

import {
  type Contract,
  type Rendered,
  declaredProps,
  declaredSlots,
  evaluateChecks,
  evaluateClauses,
  evaluateDensity,
  evaluateSpacing,
  evaluateTheming,
  hydrate,
} from "../../contracts/runner";
import {
  REGISTRY,
  REQUEST_URL,
  loadContracts,
} from "../contracts/contract-files";
import { dress } from "../contracts/sheet-heights";

const all: Contract[] = loadContracts();

/**
 * The contracts an `.astro` implements. A part built once, in Rust, names none (`implementations.astro`
 * is null), and its `.rs` is held to the contract by `mzizi-rs/crates/mzizi-roots/tests/contracts.rs`.
 */
const contracts = all.filter((c) => c.implementations.astro);

/** Every `.astro` in the registry, by component name → path under components/registry/. */
const astroFiles = new Map<string, string>();
for (const node of readdirSync(REGISTRY)) {
  if (!/^n\d+-/.test(node)) continue;
  for (const file of readdirSync(path.join(REGISTRY, node))) {
    if (file.endsWith(".astro"))
      astroFiles.set(file.slice(0, -".astro".length), `${node}/${file}`);
  }
}

const modules = import.meta.glob<{ default: unknown }>(
  "/components/registry/*/*.astro",
  {
    eager: true,
  },
);

let container: AstroContainer;
beforeAll(async () => {
  container = await AstroContainer.create();
});

type Component = Parameters<AstroContainer["renderToString"]>[0];

const registryOf = (c: Contract) => c.implementations.astro?.registry ?? "";

async function renderStates(c: Contract): Promise<Rendered> {
  const rel = astroFiles.get(registryOf(c));
  const mod = rel ? modules[`/components/registry/${rel}`] : undefined;
  if (!mod)
    throw new Error(
      `${c.name}: no components/registry/*/${registryOf(c)}.astro`,
    );
  const out: Rendered = {};
  for (const [name, state] of Object.entries(c.states)) {
    const html = await container.renderToString(mod.default as Component, {
      props: hydrate(state.props),
      slots: state.slots ?? {},
      request: new Request(REQUEST_URL),
    });
    out[name] = html.replace(/ data-astro-source-(?:file|loc)="[^"]*"/g, "");
  }
  return out;
}

/** Its markup is the Rust build's own. */
const drawsRust = (c: Contract) => {
  const rel = astroFiles.get(registryOf(c));
  return (
    !!rel &&
    readFileSync(path.join(REGISTRY, rel), "utf8").includes(
      'from "./mzizi-part"',
    )
  );
};

/** `.astro` files that are building blocks of others, not contracted components. */
const SUPPORT = new Set(["site-cta-button"]);

describe("coverage", () => {
  test("every contract names a registry .astro that exists, or a Rust build", () => {
    const missing = contracts
      .filter((c) => !astroFiles.has(registryOf(c)))
      .map((c) => c.name);
    expect(missing).toEqual([]);
    const unbuilt = all
      .filter((c) => !c.implementations.astro && !c.implementations.rs)
      .map((c) => c.name);
    expect(unbuilt).toEqual([]);
  });

  test("every registry .astro implements exactly one contract", () => {
    const claimed = contracts.map(registryOf);
    expect(new Set(claimed).size).toBe(claimed.length);
    const unclaimed = [...astroFiles.keys()].filter(
      (n) => !claimed.includes(n) && !SUPPORT.has(n),
    );
    expect(unclaimed).toEqual([]);
  });

  test("every .astro is filed under its contract's node", () => {
    for (const c of contracts) {
      const rel = astroFiles.get(registryOf(c)) ?? "";
      expect(rel.split("-")[0], c.name).toBe(
        `n${(c as unknown as { node: number }).node}`,
      );
    }
  });
});

/**
 * What a contract asks of a build that carries no class. An `.astro` that draws the Rust build has its
 * look in styles/pattern/ (#708), so a clause, a check or a height that reads a class is held against the
 * build that still writes them, as `mzizi-rs/crates/mzizi-roots/tests/contracts.rs` does for the Rust.
 */
function unstyled(c: Contract): Contract {
  const reads = /\bclass (has|contains|not contains) /;
  const lines = c.contract.split("\n");
  if (!lines.some((line) => reads.test(line))) return c;
  return {
    ...c,
    contract: lines
      .filter((line) => !reads.test(line) && !/ min_height /.test(line))
      .join("\n"),
    checks: c.checks.filter(
      (check) => !/\.[a-z]/i.test(check.select.replace(/"[^"]*"/g, "")),
    ),
    density: [],
  };
}

describe.each(contracts.map((c) => [c.name, c] as const))(
  "%s (.astro) keeps its contract",
  (_name, written) => {
    const c = drawsRust(written) ? unstyled(written) : written;
    const rel = astroFiles.get(registryOf(c)) ?? "";
    const source = rel ? readFileSync(path.join(REGISTRY, rel), "utf8") : "";
    let rendered: Rendered;
    beforeAll(async () => {
      rendered = await renderStates(c);
    });

    test("its props are the contract's props", () => {
      const declared = declaredProps(source);
      const named = c.props.map((p) => p.name);
      if (declared === null) expect(named).toEqual(["...attributes"]);
      else expect([...declared].sort()).toEqual([...named].sort());
    });

    test("its slots are the contract's slots", () => {
      expect(declaredSlots(source)).toEqual(c.slots.map((s) => s.name).sort());
    });

    test("every clause holds", () => {
      // A build with no class gets its heights from styles/pattern/, so those count.
      const dressed = Object.fromEntries(
        Object.entries(rendered).map(([state, html]) => [state, dress(html)]),
      );
      expect(evaluateClauses(c, dressed)).toEqual([]);
    });

    test("every check holds", () => {
      expect(evaluateChecks(c, rendered)).toEqual([]);
    });

    test("density: fine and coarse pointer heights", () => {
      expect(evaluateDensity(c, rendered)).toEqual([]);
    });

    test("spacing: nothing under the 14px inset, the 7px gap or the 1.5 body leading", () => {
      expect(evaluateSpacing(c, rendered)).toEqual([]);
    });

    test("brand overlay and CSP: no colour values, minerals only as status colours, no inline style", () => {
      expect(evaluateTheming(c, rendered)).toEqual([]);
    });

    test("no-JS: the script the contract allows, no islands, no framework", () => {
      const scripts =
        source.match(/<script\b(?![^>]*application\/ld\+json)/g) ?? [];
      expect(scripts.length).toBe(c.noJs.script === "none" ? 0 : 1);
      for (const html of Object.values(rendered))
        expect(html).not.toMatch(/<astro-island/i);
      expect(source).not.toMatch(/client:(load|idle|visible|media|only)/);
      expect(source).not.toMatch(
        /from\s+["'](react|react-dom|preact|svelte|vue)(\/[^"']*)?["']/,
      );
    });
  },
);
