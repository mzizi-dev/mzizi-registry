// `mz add <set>` (lib/sets.json, scripts/generate-sets.mjs). Each test installs the way `mz` does: it
// follows the documents that api.mzizi.dev serves and looks at the files an app would get.
import { existsSync, readFileSync } from "node:fs"
import { join } from "node:path"
import { describe, expect, test } from "vitest"
import { readComponents } from "@/lib/registry"
import { documentFor } from "@/scripts/serve-registry"
import registry from "@/registry.json"
import { componentFamilies, familyOf } from "@/lib/component-families"
import setsJson from "@/lib/sets.json"

const { $comment: _, ...sets } = setsJson
const items = new Map(registry.items.map((i) => [i.name, i]))
type Doc = { registryDependencies?: string[]; files: { target?: string; content: string }[] }

/** Every file an app gets for a name on a route, by where it lands. */
function install(route: "ui" | "astro", names: string[]): Map<string, string> {
  const files = new Map<string, string>()
  const seen = new Set<string>()
  const queue = names.map((n) => `https://api.mzizi.dev/v1/${route}/${n}`)
  for (let url = queue.pop(); url; url = queue.pop()) {
    if (seen.has(url)) continue
    seen.add(url)
    const [, r, name] = /\/v1\/([^/]+)\/([^/]+)$/.exec(url) ?? []
    const doc = documentFor(r ?? "", name ?? "") as Doc | null
    expect(doc, `${url} answers`).not.toBeNull()
    for (const f of doc?.files ?? []) files.set(f.target ?? "", f.content)
    queue.push(...(doc?.registryDependencies ?? []))
  }
  return files
}

const SHEET = /styles\/pattern\/([a-z0-9-]+\.css)/g
const unmet = (files: Map<string, string>, dir: string) =>
  [...files].flatMap(([path, text]) =>
    /\.(tsx?|astro)$/.test(path)
      ? [...text.matchAll(SHEET)].filter((m) => !files.has(`${dir}/${m[1]}`)).map((m) => `${path} needs ${m[1]}`)
      : []
  )

describe.each(Object.entries(sets))("mz add %s", (name, set) => {
  test("is one item that lists exactly the parts in lib/sets.json", () => {
    const item = items.get(name)
    expect(item?.type).toBe("registry:block")
    expect(item?.registryDependencies).toEqual(set.parts.map((p) => `https://api.mzizi.dev/v1/ui/${p}`))
    expect(readComponents().find((c) => c.name === name)?.node).toBe(set.node)
  })

  test("brings React parts that have every stylesheet they name", () => {
    const files = install("ui", [name])
    for (const part of set.parts) {
      const target = (items.get(part) as { files?: { target: string }[] })?.files?.[0]?.target
      expect([...files.keys()]).toContain(target)
    }
    expect(unmet(files, "styles/mzizi")).toEqual([])
  })

  test("brings Astro parts that have every stylesheet they name", () => {
    const astro = set.parts.filter((p) => documentFor("astro", p))
    expect(unmet(install("astro", astro), "src/styles/mzizi")).toEqual([])
  })
})

test("every stylesheet an app installs is the one in styles/pattern", () => {
  for (const item of registry.items) {
    const path = item.files?.[0]?.path ?? ""
    if (!/n1-tokens\/.*-styles\.css$/.test(path) || item.name === "mzizi-tailwind-styles") continue
    const file = item.files?.[0]?.target?.split("/").pop() ?? ""
    const source = join(process.cwd(), "styles", "pattern", file)
    expect(existsSync(source), path).toBe(true)
    expect(readFileSync(join(process.cwd(), path), "utf8").split("\n").slice(1).join("\n")).toBe(readFileSync(source, "utf8"))
  }
})

describe("what an installer gets", () => {
  test("has one Tailwind stylesheet, which brings no second copy of the values", () => {
    const astro = documentFor("astro", "mzizi-tailwind-styles") as { registryDependencies?: string[] }
    expect(astro.registryDependencies ?? []).toEqual([])
    const source = readFileSync("components/registry/n1-tokens/mzizi-tailwind-styles.css", "utf8")
    expect(source).toContain("@theme inline")
    expect(source).not.toContain('@import "tailwindcss"')
  })

  test("sends the pictures a React part imports beside it", () => {
    const doc = documentFor("ui", "app-brand-mark") as { files: { target: string; encoding?: string }[] }
    const pictures = doc.files.filter((f) => f.encoding === "base64")
    expect(pictures.length).toBeGreaterThan(0)
    for (const p of pictures) expect(p.target).toMatch(/^components\/ui\/assets\/.+\.png$/)
  })

  test("does not read an import in a comment as a dependency", () => {
    const doc = documentFor("astro", "ui-variants") as { dependencies?: string[] }
    expect(doc.dependencies ?? []).not.toContain("@bundu/ui")
  })
})

test("a set is the starter list of one family, and is filed there", () => {
  for (const [name, set] of Object.entries(sets)) {
    expect(familyOf(name), name).toBe(set.family)
    expect(componentFamilies.some((f) => f.id === set.family)).toBe(true)
  }
})
