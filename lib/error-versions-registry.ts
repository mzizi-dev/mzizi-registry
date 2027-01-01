import { readFileSync } from "node:fs"
import path from "node:path"

import { componentFamilies, familyOf } from "./component-families"
import { type Notes, type PartSource, type Version, versionsMissing } from "./error-versions"
import notes from "./error-versions.json"

interface RegistryItem {
  name: string
  files?: { path: string }[]
}

/** Every registry part that has a React build, with its source. */
export function readPartSources(root = process.cwd()): PartSource[] {
  const { items } = JSON.parse(readFileSync(path.join(root, "registry.json"), "utf8")) as { items: RegistryItem[] }
  return items.flatMap((item) => {
    const file = item.files?.find((one) => one.path.startsWith("components/registry/") && one.path.endsWith(".tsx"))
    return file ? [{ name: item.name, source: readFileSync(path.join(root, file.path), "utf8") }] : []
  })
}

/** The versions that are missing, by family and then by part, in the order of the families. */
export function lackingByFamily(parts: PartSource[]): Record<string, Record<string, Version[]>> {
  const missing = versionsMissing(parts, notes as unknown as Notes)
  const out: Record<string, Record<string, Version[]>> = {}
  for (const family of componentFamilies) {
    const names = [...missing.keys()].filter((name) => familyOf(name) === family.id).sort()
    if (names.length > 0) out[family.id] = Object.fromEntries(names.map((name) => [name, missing.get(name) ?? []]))
  }
  return out
}
