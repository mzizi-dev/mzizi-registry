/**
 * Puts a Content-Security-Policy together from a strict start and what the app
 * allows by name. This file allows nobody: each service an app uses is a
 * feature the app writes, so a page with private messages never gets what a
 * marketing page needs.
 *
 * ```ts
 * const map: CspFeature = {
 *   "img-src": ["https://tiles.example.com"],
 *   "connect-src": ["https://tiles.example.com"],
 * };
 * buildCsp({ allow: [map] });
 * ```
 *
 * Send it with `withSecurityHeaders(response, { csp })` from `server-security`.
 */

const DIRECTIVES = [
  "default-src",
  "script-src",
  "script-src-elem",
  "script-src-attr",
  "style-src",
  "style-src-elem",
  "style-src-attr",
  "img-src",
  "font-src",
  "connect-src",
  "media-src",
  "object-src",
  "manifest-src",
  "worker-src",
  "child-src",
  "frame-src",
  "frame-ancestors",
  "base-uri",
  "form-action",
] as const;

export type CspDirective = (typeof DIRECTIVES)[number];
export type CspSources = Readonly<
  Partial<Record<CspDirective, readonly string[]>>
>;

/** Set by the page's own base only. A feature that needs one of these asks for too much. */
const FIXED = ["object-src", "frame-ancestors", "base-uri"] as const;
type Fixed = (typeof FIXED)[number];

/** What one service needs, and nothing else. */
export type CspFeature = Omit<CspSources, Fixed>;

/** The start: this site only, no plugins, in nobody's frame. */
export const CSP_BASE = {
  "default-src": ["'self'"],
  "script-src": ["'self'"],
  "style-src": ["'self'"],
  "img-src": ["'self'", "data:"],
  "font-src": ["'self'"],
  "connect-src": ["'self'"],
  "object-src": ["'none'"],
  "frame-ancestors": ["'none'"],
  "base-uri": ["'self'"],
  "form-action": ["'self'"],
} as const satisfies CspSources;

export class CspError extends Error {
  constructor(directive: string, source: string, reason: string) {
    super(`${directive} ${source}: ${reason}`);
    this.name = "CspError";
  }
}

export interface CspOptions {
  /** Replaces a directive of {@link CSP_BASE}. */
  base?: CspSources;
  /** What the app allows, one feature for each service. */
  allow?: readonly CspFeature[];
  /**
   * Sources that undo much of what a policy is for, each written out with its
   * directive: `"script-src 'unsafe-inline'"`. One that isn't here is refused.
   */
  unsafe?: readonly string[];
  /** Adds `upgrade-insecure-requests` (default true). */
  upgradeInsecureRequests?: boolean;
}

/** Where code comes from: a whole scheme here lets any site run a script. */
const RUNS_CODE = new Set<string>([
  "default-src",
  "script-src",
  "script-src-elem",
  "script-src-attr",
  "object-src",
  "worker-src",
  "child-src",
  "base-uri",
]);

/** Why a source is too wide for its directive, or null. */
function tooWide(directive: string, source: string): string | null {
  // `*`, `https:`, `https://*:443`, and `*.com`.
  if (
    /^(?:(?:https?|wss?):(?:\/\/)?)?(?:\*(?::[\d*]+)?)?$/i.test(source) ||
    /^(?:\w+:\/\/)?\*\.[^./:]+(?:[:/]|$)/.test(source)
  )
    return "allows every site";
  if (
    /^(?:http|ws):\/\//i.test(source) &&
    !/^\w+:\/\/localhost(?:[:/]|$)/i.test(source)
  )
    return "is not encrypted";
  if (!RUNS_CODE.has(directive)) return null;
  if (/^'unsafe-(?:inline|eval|hashes)'$/i.test(source))
    return "lets code written into a page run";
  if (/^(?:data|blob|filesystem):$/i.test(source) && directive !== "worker-src")
    return "lets code written into an address run";
  return null;
}

function check(
  directive: string,
  source: string,
  unsafe: ReadonlySet<string>,
): void {
  if (!(DIRECTIVES as readonly string[]).includes(directive))
    throw new CspError(directive, source, "is not a directive this knows");
  // A space, a comma or a semicolon would start another source, policy or directive.
  if (!/^[^\s;,]+$/.test(source) || /[^\x21-\x7e]/.test(source))
    throw new CspError(directive, JSON.stringify(source), "is not one source");
  const wide = tooWide(directive, source);
  if (wide && !unsafe.has(`${directive} ${source}`))
    throw new CspError(directive, source, `${wide}. Name it in \`unsafe\``);
}

/** The policy as one header line. Each source is there once, in the order it was given. */
export function buildCsp(options: CspOptions = {}): string {
  const { base = {}, allow = [], upgradeInsecureRequests = true } = options;
  const unsafe = new Set(options.unsafe);
  const policy = new Map<string, string[]>();

  const start: CspSources = { ...CSP_BASE, ...base };
  for (const [directive, sources] of Object.entries(start)) {
    if (!sources) throw new CspError(directive, "", "has no list");
    for (const source of sources) check(directive, source, unsafe);
    policy.set(directive, sources.length ? [...new Set(sources)] : ["'none'"]);
  }

  const begun = new Map(policy);
  for (const feature of allow)
    for (const [directive, sources] of Object.entries(feature)) {
      if ((FIXED as readonly string[]).includes(directive))
        throw new CspError(
          directive,
          (sources ?? []).join(" "),
          "only the base may set this",
        );
      if (!sources?.length) continue;
      // A directive that isn't there falls back to another one. Named for the first time, it stops
      // doing so, and would lose even this site. It takes what the base had for it, and not what
      // other features added, so the order of the features changes nothing.
      const had = policy.get(directive) ?? fallback(directive, begun);
      const now = new Set(had.filter((s) => s !== "'none'"));
      for (const source of sources) {
        check(directive, source, unsafe);
        now.add(source);
      }
      policy.set(directive, [...now]);
    }

  for (const [directive, sources] of policy)
    if (sources.length > 1 && sources.includes("'none'"))
      throw new CspError(directive, "'none'", "stands alone");

  const lines = [...policy].map(([d, sources]) => `${d} ${sources.join(" ")}`);
  if (upgradeInsecureRequests) lines.push("upgrade-insecure-requests");
  return lines.join("; ");
}

/** What a browser reads for a directive that isn't in the policy. */
function fallback(
  directive: string,
  policy: ReadonlyMap<string, string[]>,
): string[] {
  const chain: Record<string, readonly string[]> = {
    "script-src-elem": ["script-src"],
    "script-src-attr": ["script-src"],
    "style-src-elem": ["style-src"],
    "style-src-attr": ["style-src"],
    "worker-src": ["child-src", "script-src"],
    "frame-src": ["child-src"],
  };
  for (const next of [...(chain[directive] ?? []), "default-src"]) {
    const sources = policy.get(next);
    if (sources) return sources;
  }
  return [];
}
