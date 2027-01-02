import ts from "typescript"

/**
 * What in a React part moves the page while it loads, read from its source (rule 15 of #995).
 *
 * - **picture**: an `<img>`, `<video>` or `<iframe>` with no height before it arrives. It needs
 *   `width` and `height`, an `aspect-*`, `h-*` or `size-*` class, or to fill a box that has one.
 * - **className**: the loading version leaves out the `className` that the app gave the part, so
 *   the width, the margin and the place in a grid all come only with the content.
 *
 * It does not measure: a loading version can keep the `className` and still be taller or shorter
 * than what follows. Look for that with a slow network (`docs/error-versions.md`, "Keep its size").
 */
export type Shift = "picture" | "className"

const WAITING = /\b(?:loading|isLoading|pending|isPending|fetching)\b/
const PICTURES = new Set(["img", "video", "iframe"])
const HOLDS_A_HEIGHT = /(?:^|[\s"'`])(?:[a-z-]+:)*(?:aspect-(?!auto)|size-|(?:min-)?h-(?!auto)|absolute\b|fixed\b|inset-0\b)/

type Opening = ts.JsxOpeningElement | ts.JsxSelfClosingElement

function attribute(element: Opening, name: string): string | undefined {
  for (const one of element.attributes.properties)
    if (ts.isJsxAttribute(one) && one.name.getText() === name) return one.initializer?.getText() ?? ""
  return undefined
}

function holdsSpace(element: Opening): boolean {
  if (attribute(element, "width") !== undefined && attribute(element, "height") !== undefined) return true
  if (HOLDS_A_HEIGHT.test(attribute(element, "className") ?? "")) return true
  return /\b(?:height|aspectRatio)\b/.test(attribute(element, "style") ?? "")
}

/** Whether `name` is used as a value somewhere under the node, and not only as an attribute's name. */
function uses(node: ts.Node, name: string): boolean {
  if (ts.isIdentifier(node) && node.text === name && !ts.isJsxAttribute(node.parent)) return true
  return ts.forEachChild(node, (child) => uses(child, name) || undefined) ?? false
}

/** Whether a branch returns something drawn: the whole loading version, and not a piece of the part. */
function returnsDrawing(node: ts.Node, returned = false): boolean {
  if (returned && (ts.isJsxElement(node) || ts.isJsxSelfClosingElement(node))) return true
  const inside = returned || ts.isReturnStatement(node)
  return ts.forEachChild(node, (child) => returnsDrawing(child, inside) || undefined) ?? false
}

function enclosingFunction(node: ts.Node): ts.SignatureDeclaration | undefined {
  let up: ts.Node | undefined = node.parent
  while (up && !ts.isFunctionLike(up)) up = up.parent
  return up as ts.SignatureDeclaration | undefined
}

/** What in the part's source can move the page. */
export function shiftsIn(source: string, name = "part.tsx"): Shift[] {
  const file = ts.createSourceFile(name, source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX)
  const found = new Set<Shift>()
  const visit = (node: ts.Node): void => {
    if ((ts.isJsxOpeningElement(node) || ts.isJsxSelfClosingElement(node)) && PICTURES.has(node.tagName.getText()) && !holdsSpace(node)) found.add("picture")
    if (ts.isIfStatement(node) && WAITING.test(node.expression.getText()) && returnsDrawing(node.thenStatement)) {
      const props = enclosingFunction(node)?.parameters[0]?.name
      if (props && uses(props, "className") && !uses(node.thenStatement, "className")) found.add("className")
    }
    ts.forEachChild(node, visit)
  }
  visit(file)
  return [...found].sort()
}
