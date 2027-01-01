import ts from "typescript"

/**
 * Which versions of itself a part needs for when things go wrong, read from its source.
 *
 * - **holds**: it draws something that the app works out for it (`renderItem`), or it opens or
 *   switches to something of the app's (a dialog, a tab). That can fail, so it stands in a
 *   SectionErrorBoundary.
 * - **empty**: it draws a list that it can't do without, and a list can have nothing in it.
 * - **failed**: it knows about waiting (`loading`), or asks for its data itself. What is
 *   waited for can also fail to come.
 *
 * A part that only draws what it is given, such as an icon or a button, needs none.
 * `docs/error-versions.md` shows how to write each one, and `lib/error-versions.json` lists the
 * parts that hold something without a `render` prop, and those a rule here reads wrongly.
 */
export type Version = "holds" | "empty" | "failed"

const WAITING = /^(loading|isLoading|pending|isPending|fetching)$/
const BOUNDARY = /["'](?:@\/components\/ui|\.)\/section-error-boundary(?:\.astro)?["']/

interface Props {
  /** Every prop, by the name that the component uses for it. */
  names: Map<string, { optional: boolean }>
}

/** The members of every type in the file whose name ends in `Props`, and of inline prop types. */
function optionalMembers(file: ts.SourceFile): Map<string, boolean> {
  const members = new Map<string, boolean>()
  const visit = (node: ts.Node): void => {
    if (ts.isPropertySignature(node) && ts.isIdentifier(node.name)) {
      // A name can be in two types of one file: it is needed only when every one needs it.
      members.set(node.name.text, (members.get(node.name.text) ?? false) || !!node.questionToken)
    }
    ts.forEachChild(node, visit)
  }
  visit(file)
  return members
}

/** The props that the file's own components take apart in their first parameter. */
function componentProps(file: ts.SourceFile): Props {
  const optional = optionalMembers(file)
  const names: Props["names"] = new Map()
  const visit = (node: ts.Node): void => {
    if (ts.isFunctionLike(node) && node.parameters[0] && ts.isObjectBindingPattern(node.parameters[0].name)) {
      for (const element of node.parameters[0].name.elements) {
        if (!ts.isIdentifier(element.name) || element.dotDotDotToken) continue
        const given = element.propertyName && ts.isIdentifier(element.propertyName) ? element.propertyName.text : element.name.text
        names.set(element.name.text, { optional: !!element.initializer || (optional.get(given) ?? true) })
      }
    }
    ts.forEachChild(node, visit)
  }
  visit(file)
  return { names }
}

/** The name at the start of `items`, `props.items` or `items.filter(…)`. */
function rootOf(node: ts.Expression): string | null {
  if (ts.isIdentifier(node)) return node.text
  if (ts.isCallExpression(node) && ts.isPropertyAccessExpression(node.expression)) return rootOf(node.expression.expression)
  if (ts.isNonNullExpression(node) || ts.isParenthesizedExpression(node)) return rootOf(node.expression)
  return null
}

/** The versions that a React part needs, by what its source does. */
export function versionsNeeded(source: string, name = "part.tsx"): Set<Version> {
  const file = ts.createSourceFile(name, source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX)
  const { names } = componentProps(file)
  const needed = new Set<Version>()
  for (const prop of names.keys()) if (WAITING.test(prop)) needed.add("failed")
  const visit = (node: ts.Node): void => {
    if (ts.isCallExpression(node)) {
      const { expression } = node
      if (ts.isIdentifier(expression)) {
        if (expression.text === "fetch") needed.add("failed")
        if (/^render[A-Z]/.test(expression.text) && names.has(expression.text)) needed.add("holds")
      }
      if (ts.isPropertyAccessExpression(expression) && expression.name.text === "map") {
        const root = rootOf(expression.expression)
        if (root && names.get(root)?.optional === false) needed.add("empty")
      }
    }
    ts.forEachChild(node, visit)
  }
  visit(file)
  return needed
}

/** The versions that a part has, by what its source says. It reads a `.tsx` and an `.astro`. */
export function versionsHeld(source: string): Set<Version> {
  const held = new Set<Version>()
  if (BOUNDARY.test(source)) {
    held.add("holds")
    held.add("failed")
  }
  if (/\b(onRetry|errorMessage|errorTitle|loadError)\b|state\??: [^\n]*"(failed|error)"/.test(source)) held.add("failed")
  if (/EmptyState|\bempty(?:[A-Z]\w*)?\b|\.length === 0|\.length > 0 \?|!\w+\.length|\.length \? /.test(source)) held.add("empty")
  return held
}

/** The `@/components/ui/…` parts that a source hands `loading` on to. */
export function handsLoadingTo(source: string): string[] {
  const file = ts.createSourceFile("part.tsx", source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX)
  const from = new Map<string, string>()
  const parts = new Set<string>()
  const visit = (node: ts.Node): void => {
    if (ts.isImportDeclaration(node) && ts.isStringLiteral(node.moduleSpecifier)) {
      const part = /^@\/components\/ui\/(.+)$/.exec(node.moduleSpecifier.text)?.[1]
      const bindings = node.importClause?.namedBindings
      if (part && bindings && ts.isNamedImports(bindings)) for (const one of bindings.elements) from.set(one.name.text, part)
    }
    if (ts.isJsxOpeningLikeElement(node) && ts.isIdentifier(node.tagName)) {
      const part = from.get(node.tagName.text)
      const hands = node.attributes.properties.some((one) => ts.isJsxAttribute(one) && one.name.getText() === "loading")
      if (part && hands) parts.add(part)
    }
    ts.forEachChild(node, visit)
  }
  visit(file)
  return [...parts]
}

export interface PartSource {
  name: string
  source: string
}

/** What is written down beside the rules, in `lib/error-versions.json`. */
export interface Notes {
  /** Parts that open or switch to something of the app's, so they hold it. */
  holds: string[]
  /** Parts that need less than the rules here say, each with the reason. */
  needsNo: Record<string, { versions: Version[]; because: string }>
}

/** Every part that lacks a version it needs, with the ones it lacks. */
export function versionsMissing(parts: PartSource[], notes: Notes): Map<string, Version[]> {
  const sources = new Map(parts.map((part) => [part.name, part.source]))
  const fails = (name: string, seen = new Set<string>()): boolean => {
    const source = sources.get(name)
    if (!source || seen.has(name)) return false
    seen.add(name)
    return versionsHeld(source).has("failed") || handsLoadingTo(source).some((part) => fails(part, seen))
  }
  const missing = new Map<string, Version[]>()
  for (const { name, source } of parts) {
    const needed = versionsNeeded(source)
    if (notes.holds.includes(name)) needed.add("holds")
    for (const version of notes.needsNo[name]?.versions ?? []) needed.delete(version)
    const held = versionsHeld(source)
    if (fails(name)) held.add("failed")
    const lacks = (["holds", "empty", "failed"] as const).filter((version) => needed.has(version) && !held.has(version))
    if (lacks.length > 0) missing.set(name, lacks)
  }
  return missing
}
