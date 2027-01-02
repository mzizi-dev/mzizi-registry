/**
 * The registry's `.mz` files, laid out as the Mzizi language reads them.
 *
 * `mz` finds what a file imports beside it, by the name it has in the language: `import site_icon` is
 * `site_icon.mz`. Here a part's file has the part's name (`site-icon.mz`) and stands in the directory of its
 * node. So every `.mz` is copied to one directory, with `_` for `-`, before `mz` sees it.
 */
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync } from "node:fs"
import { join, relative } from "node:path"

/** Every `.mz` in the registry: its name in the language, its path and its source, in order. */
export function sources(root) {
  const registry = join(root, "components", "registry")
  const found = new Map()
  for (const node of readdirSync(registry, { withFileTypes: true })) {
    if (!node.isDirectory()) continue
    for (const file of readdirSync(join(registry, node.name))) {
      if (!file.endsWith(".mz")) continue
      const name = file.slice(0, -3).replaceAll("-", "_")
      const path = join(registry, node.name, file)
      const twin = found.get(name)
      if (twin) throw new Error(`${relative(root, path)} and ${relative(root, twin.path)} have one name in Mzizi`)
      const source = readFileSync(path, "utf8")
      const rust = path.replace(/\.mz$/, ".rs")
      found.set(name, {
        name,
        path,
        source,
        component: /^component /m.test(source),
        // Its Rust build is the Mzizi one, where the `.rs` beside it says so.
        written: existsSync(rust) && readFileSync(rust, "utf8").includes(`mzizi_written::${name}`),
      })
    }
  }
  return [...found.values()].sort((a, b) => (a.name < b.name ? -1 : 1))
}

/** The files these components are made from: themselves, and everything they import. */
export function closure(all, names) {
  const byName = new Map(all.map((f) => [f.name, f]))
  const taken = new Map()
  const todo = [...names]
  while (todo.length) {
    const name = todo.pop()
    if (taken.has(name)) continue
    const file = byName.get(name)
    if (!file) throw new Error(`there is no ${name}.mz in the registry`)
    taken.set(name, file)
    for (const [, imported] of file.source.matchAll(/^\s*import (\w+)$/gm)) todo.push(imported)
  }
  return [...taken.values()].sort((a, b) => (a.name < b.name ? -1 : 1))
}

/** Copies these files to one directory, by their names in the language. */
export function stage(files, dir) {
  mkdirSync(dir, { recursive: true })
  for (const { name, path } of files) copyFileSync(path, join(dir, `${name}.mz`))
}
