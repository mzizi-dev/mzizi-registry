/**
 * A Mzizi part in a React app, drawn on the server by the same Rust as everywhere else
 * (`mzizi-part.ts`). The part comes back as elements, not as a text of HTML, so what is
 * put in its slots stays React: a button in a card still works.
 *
 *   <MziziPart name="card" props={{ edge: "line" }}>…</MziziPart>
 *   <MziziPart name="mzizi-registration-card" props={{ tiers, currency: "USD" }} />
 *
 * Use it in a server component. In one marked "use client" the whole of the parts
 * would go to the browser: draw it in the server component above, and hand it down as
 * a child. A part with rules also needs `<MziziCore />` once in the page.
 */
import { Fragment, createElement, type ReactNode } from "react"

import { type Drawn, drawTree } from "./mzizi-part"

/** The attributes React calls something else. `data-` and `aria-` ones keep their names. */
const NAMES: Record<string, string> = {
  autocomplete: "autoComplete",
  class: "className",
  colspan: "colSpan",
  datetime: "dateTime",
  enterkeyhint: "enterKeyHint",
  for: "htmlFor",
  inputmode: "inputMode",
  maxlength: "maxLength",
  minlength: "minLength",
  novalidate: "noValidate",
  popovertarget: "popoverTarget",
  readonly: "readOnly",
  rowspan: "rowSpan",
  srcset: "srcSet",
  tabindex: "tabIndex",
}

/** What the browser holds once a person has touched it, so React must not keep setting it. */
const STARTS: Record<string, string> = { checked: "defaultChecked", value: "defaultValue" }

function attributes(tag: string, given: Record<string, string>): Record<string, string | boolean> {
  const field = tag === "input" || tag === "select" || tag === "textarea"
  const kept = given.type === "radio" || given.type === "checkbox" || given.type === "hidden"
  return Object.fromEntries(
    Object.entries(given).map(([name, value]) => {
      if (name.startsWith("data-") || name.startsWith("aria-")) return [name, value]
      if (field && STARTS[name] && !(name === "value" && kept)) return [STARTS[name], value || true]
      // An attribute that is there with nothing in it is on: `disabled=""`.
      const known = NAMES[name] ?? name.replace(/-([a-z])/g, (_, letter: string) => letter.toUpperCase())
      return [known, value === "" && name !== "alt" ? true : value]
    })
  )
}

function element(drawn: Drawn, slots: Record<string, ReactNode>): ReactNode {
  if (drawn === null) return null
  if (typeof drawn === "string") return drawn
  const all = (list: Drawn[]) => list.map((child) => element(child, slots))
  if (Array.isArray(drawn)) {
    const [tag, given, children] = drawn
    return createElement(tag, attributes(tag, given), ...all(children))
  }
  return "slot" in drawn ? slots[drawn.slot] : createElement(Fragment, null, ...all(drawn.all))
}

export interface MziziPartProps {
  /** The part's name in the registry. */
  name: string
  /** Its props, by the names its contract gives them. */
  props?: object
  /** What goes in its slots, by name. `children` is the `default` one. */
  slots?: Record<string, ReactNode>
  children?: ReactNode
}

export function MziziPart({ name, props = {}, slots = {}, children }: MziziPartProps) {
  const all = children === undefined ? slots : { ...slots, default: children }
  return element(drawTree(name, props, Object.keys(all)), all)
}
