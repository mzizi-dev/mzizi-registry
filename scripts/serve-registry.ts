/**
 * Serves this checkout the way api.mzizi.dev does, so `mz` can install from a branch.
 *
 *   pnpm registry:serve                                     # 127.0.0.1:8791
 *   MZ_REGISTRY_BASE=http://127.0.0.1:8791 mz add profile   # in an app
 *
 * It answers the three routes `mz add` and `mz update` read, and nothing else. It listens
 * on this machine only.
 */
import { createServer } from "node:http"
import { assetFile, astroDocument, importSpecifiers } from "@/lib/astro"
import { readComponent } from "@/lib/registry"
import { readComponentSource } from "@/lib/registry-source"
import { crateFor } from "@/lib/rust-crates"

/** What a route answers for a name, or null for a 404. */
export function documentFor(route: string, name: string): unknown {
  if (route === "astro") return astroDocument(name)
  const item = readComponent(name)
  if (!item) return null
  const { type, title, description, dependencies = [], registryDependencies = [], categories } = item
  if (route === "ui") {
    const content = readComponentSource(item.name) ?? ""
    const own = (item.files ?? []).map((f) => ({ ...f, content }))
    // The pictures a part imports come beside it, as they do on the Astro route.
    const pictures = importSpecifiers(content).flatMap((s) => assetFile(name, s, "components/ui") ?? [])
    const files = own.length ? [...own, ...pictures] : own
    return { name: item.name, type, title, description, categories, dependencies, registryDependencies, files }
  }
  const rs = item.sources?.rs
  const crate = rs ? crateFor(rs) : null
  if (route !== "rs" || !crate) return null
  return {
    name: item.name,
    type: "registry:ui",
    crate: { name: crate, registry: "crates.io" },
    files: [{ path: rs, type: "registry:rust", content: "" }],
  }
}

if (process.argv[1]?.endsWith("serve-registry.ts")) {
  const port = Number(process.env.PORT ?? 8791)
  createServer((req, res) => {
    const answer = (status: number, body: unknown) => {
      res.writeHead(status, { "content-type": "application/json" })
      res.end(JSON.stringify(body))
    }
    try {
      const [, route, name] = /^\/v1\/(ui|astro|rs)\/([a-z0-9-]+)(?:\?|$)/.exec(req.url ?? "") ?? []
      const body = route && name ? documentFor(route, name) : null
      answer(body ? 200 : 404, body ?? { error: "not found" })
    } catch (e) {
      console.error(e)
      answer(500, { error: "this registry could not make that part; its terminal says why" })
    }
  }).listen(port, "127.0.0.1", () => console.log(`serving this registry at http://127.0.0.1:${port}/v1`))
}
