import { readdirSync } from "node:fs"
import path from "node:path"

const REGISTRY = path.resolve(__dirname, "../../components/registry")

/**
 * Where a registry file is, from its name alone ("button.tsx").
 *
 * A file's directory says which node it is in, and a node can change. A test about what a file
 * says should not also fix where the file is kept, so it asks for the file by name.
 */
export function registryFile(file: string): string {
  const found = readdirSync(REGISTRY, { withFileTypes: true })
    .filter((entry) => entry.isDirectory() && readdirSync(path.join(REGISTRY, entry.name)).includes(file))
    .map((entry) => path.join(REGISTRY, entry.name, file))
  if (found.length !== 1) throw new Error(`${file}: expected one file in components/registry, found ${found.length}`)
  return found[0]!
}
