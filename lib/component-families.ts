import data from "./component-families.json"

/**
 * What a component is for, in one word.
 *
 * A node says what a component may do and depend on, and is read from the directory its
 * files are in. A family says what a person would look for it under, and is written down in
 * `component-families.json`, because nothing about a file says that `split-bill` is about
 * money. Every registry item has exactly one of each, and the two are independent: the
 * commerce family has parts in N2, N3 and N6.
 *
 * `purposes` in `component-catalog.ts` is a third, looser label: an item can have several
 * purposes or none.
 */
export type ComponentGroup = "blocks" | "products" | "platform"

export interface ComponentFamily {
  id: string
  title: string
  group: ComponentGroup
  description: string
  components: string[]
}

/** The families in the order a catalogue shows them: building blocks, product parts, platform. */
export const componentFamilies = data.families as ComponentFamily[]

/** The three groups, in order, with the heading each one has. */
export const componentGroups = data.groups as { id: ComponentGroup; title: string }[]

/**
 * Names with a family chosen before they are in the registry, because the work that adds them
 * is still open. They keep their family once they arrive, so that work has nothing to change
 * here; move the name into its family's list afterwards.
 */
export const upcomingComponents = data.upcoming as Record<string, string>

const byName = new Map<string, string>(Object.entries(upcomingComponents))
for (const family of componentFamilies) {
  for (const name of family.components) byName.set(name, family.id)
}

/** The family a registry item belongs to, or null for a name that is not listed. */
export function familyOf(name: string): string | null {
  return byName.get(name) ?? null
}
