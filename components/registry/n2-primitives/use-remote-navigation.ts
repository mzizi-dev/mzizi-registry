"use client"

import { useEffect, type RefObject } from "react"

/* ═══════════════════════════════════════════════════════════════
   USE REMOTE NAVIGATION: move focus with the arrow keys, the way a
   TV remote expects. A browser only moves focus with Tab, and a
   remote has no Tab key.

   Mark the page, not the code:

   - `data-remote-row`: one control, or a wrapper around several. Up and
     down go from row to row, left and right move inside one.
   - `data-remote-grid`: around rows of equal items. Up and down then keep
     to the same spot.
   - `data-remote-column`: around rows that stand beside other rows. Up and
     down stay in it, and left and right cross to the next one. The value
     "alone" keeps up and down outside it from leading in.

   Moving into a row lands on its chosen control (`aria-current`,
   `aria-pressed`, `aria-checked` or `aria-selected`), else its first one.
   ═══════════════════════════════════════════════════════════════ */

const CONTROLS = [
  "button:not([disabled])",
  'input:not([disabled]):not([type="hidden"])',
  "select:not([disabled])",
  "textarea:not([disabled])",
  "a[href]",
  '[tabindex="0"]',
].join(",")
const CHOSEN = [
  '[aria-current]:not([aria-current="false"])',
  '[aria-pressed="true"]',
  '[aria-checked="true"]',
  '[aria-selected="true"]',
].join(",")
const ROW = "[data-remote-row]"
const COLUMN = "[data-remote-column]"
const GRID = "[data-remote-grid]"

const controlsIn = (row: HTMLElement) =>
  row.matches(CONTROLS) ? [row] : Array.from(row.querySelectorAll<HTMLElement>(CONTROLS))

const isAlone = (column?: HTMLElement) => column?.dataset.remoteColumn === "alone"

/** True where the arrow keys belong to what is typed or chosen in the control. */
function keepsKey(control: Element | null, key: string) {
  if (control instanceof HTMLSelectElement) return key === "ArrowUp" || key === "ArrowDown"
  const area = control instanceof HTMLTextAreaElement
  if (!area && !(control instanceof HTMLInputElement)) return false
  // A slider, a date and the like have no cursor, and use the arrows themselves.
  if (control.selectionStart === null)
    return !["checkbox", "radio", "button"].includes(control.type)
  const back = key === "ArrowLeft" || key === "ArrowUp"
  if (!area && (key === "ArrowUp" || key === "ArrowDown")) return false
  const edge = back ? 0 : control.value.length
  return control.selectionStart !== edge || control.selectionEnd !== edge
}

/** The chosen control of a row or column, or its first one. */
function landingIn(place: HTMLElement) {
  const controls = controlsIn(place)
  return controls.find((control) => control.matches(CHOSEN)) ?? controls[0]
}

/** Straight above or below, when both rows are in the same grid. */
function sameSpotIn(row: HTMLElement, target: HTMLElement, active: Element) {
  const grid = target.closest(GRID)
  if (!grid?.contains(row)) return undefined
  const controls = controlsIn(target)
  const spot = controlsIn(row).indexOf(active as HTMLElement)
  return controls[Math.min(Math.max(spot, 0), controls.length - 1)]
}

/** Moves focus inside `panel`. False when the key is not one it handles, so the page can. */
export function moveFocus(panel: HTMLElement, key: string): boolean {
  if (!["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"].includes(key)) return false
  const active = document.activeElement
  if (panel.contains(active) && keepsKey(active, key)) return false

  const columns = Array.from(panel.querySelectorAll<HTMLElement>(COLUMN))
  const inColumn = columns.findIndex((column) => column.contains(active))
  const here = columns[inColumn] ?? columns.find((column) => !isAlone(column))
  const rows = Array.from(panel.querySelectorAll<HTMLElement>(ROW)).filter((row) => {
    if (controlsIn(row).length === 0) return false
    const column = row.closest<HTMLElement>(COLUMN)
    return column && panel.contains(column) ? column === here : !isAlone(here)
  })
  const at = rows.findIndex((row) => row.contains(active))

  if (key === "ArrowUp" || key === "ArrowDown") {
    const to = at < 0 ? 0 : at + (key === "ArrowUp" ? -1 : 1)
    const target = rows[Math.min(Math.max(to, 0), rows.length - 1)]
    if (target && target !== rows[at]) {
      const spot = active && rows[at] && sameSpotIn(rows[at], target, active)
      ;(spot || landingIn(target))?.focus()
    }
    return true
  }

  if (at < 0) return true
  const rtl = getComputedStyle(panel).direction === "rtl"
  const step = (key === "ArrowLeft") === rtl ? 1 : -1
  const controls = controlsIn(rows[at])
  const beside = controls[controls.indexOf(active as HTMLElement) + step]
  const across = inColumn < 0 ? undefined : columns[inColumn + step]
  ;(beside ?? (across && landingIn(across)))?.focus()
  return true
}

/** Handles the arrow keys in a panel, such as a dialog, for as long as it is on the page. */
export function useRemoteNavigation(panelRef: RefObject<HTMLElement | null>, enabled = true) {
  useEffect(() => {
    if (!enabled) return
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.defaultPrevented || event.altKey || event.ctrlKey || event.metaKey) return
      if (panelRef.current && moveFocus(panelRef.current, event.key)) event.preventDefault()
    }
    window.addEventListener("keydown", onKeyDown)
    return () => window.removeEventListener("keydown", onKeyDown)
  }, [panelRef, enabled])
}
