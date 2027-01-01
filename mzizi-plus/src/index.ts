/**
 * `plus.mzizi.dev` — the toolchain: safety, resilience, assurance, fundi and
 * discovery, packaged apart from the viewable primitives on `ui.mzizi.dev`.
 * See `lib/domain-proxy.ts` for what this is and, more importantly, what it
 * deliberately is not.
 *
 * `n12` (the skills rung) has no `components/registry/` directory, so it can't
 * be gated per-item the way `/components` is. `/skills` is listed as a static
 * prefix instead: every skill is n12/toolchain content by construction, so it
 * needs no per-item lookup.
 */

import { createDomainProxyHandler } from "@/lib/domain-proxy"

const handle = createDomainProxyHandler({
  domain: "plus.mzizi.dev",
  // N4 safety, N5 resilience and N8 assurance, the logic-only nodes. The rungs
  // (N9 to N13) hold no components; see the module comment above for skills.
  allowedNodes: new Set(["n4", "n5", "n8"]),
  gatedPrefixes: ["/components", "/playground", "/source"],
  staticPrefixes: ["/tools", "/observability", "/skills", "/cli", "/architecture"],
})

export default {
  fetch: handle,
}
