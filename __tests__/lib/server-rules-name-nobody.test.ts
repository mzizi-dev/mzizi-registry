import { readFileSync } from "node:fs";
import { expect, it } from "vitest";

/**
 * These four are rules that an app fills in. Mzizi is public, so none of them may hold an address, a
 * key or a name of ours, or allow a service before the app names it (#960).
 */
it.each(["server-domains", "server-csp", "server-sentry", "server-blog"])(
  "%s holds the rules and nobody's settings",
  (name) => {
    const text = readFileSync(
      `components/registry/n4-safety/${name}.ts`,
      "utf8",
    );
    expect(text).not.toMatch(/bundu|nyuchi|mukoko|shamwari|kweli/i);
    for (const [address] of text.matchAll(/https?:\/\/[\w*-]+(?:\.[\w-]+)+/g))
      expect(address).toMatch(/example\.(?:org|com|net)$/);
    expect(text).not.toMatch(/\b[0-9a-f]{32}\b/);
  },
);
