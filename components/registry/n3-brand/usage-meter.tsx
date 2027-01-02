/**
 * UsageMeter (React) — how much of something a plan includes has been used:
 * messages, members, storage. The words are the app's ("4 of 5 members"), so any
 * unit and any language work, and the bar is the browser's own <meter>. When the
 * limit is close, reached or passed it says so in words, not in colour alone.
 *
 * With no `max` there is no limit, so there is no bar: only the words.
 *
 * It carries no class: the look is in `styles/pattern/mzizi-payment.css`, which
 * an app loads once.
 *
 * Implements contract `ui/usage-meter` beside `usage-meter.astro`, with the same
 * markup.
 */
import type { ReactNode } from "react"

import { USAGE_WORDS, usageState, type UsageState } from "@/lib/payment-parts"

interface UsageMeterProps {
  /** What is measured. */
  label: string
  /** How much is used, in any unit. */
  value: number
  /** The limit, in the same unit. Without it there is none. */
  max?: number
  /** The amount in words, in the reader's language ("4 of 5 members"). */
  text: string
  /** More about it, such as when it starts again. */
  note?: string
  /** The words for a limit that is close, reached or passed. Without them, English. */
  words?: Partial<Record<UsageState, string>>
  /** The id the label's is built from. Each meter on a page needs its own. */
  id: string
  /** What a person can do about it. */
  actions?: ReactNode
}

function UsageMeter({
  label,
  value,
  max,
  text,
  note,
  words = {},
  id,
  actions,
}: UsageMeterProps) {
  const state = usageState(value, max)
  const said = words[state] ?? USAGE_WORDS[state]
  const limited = max !== undefined && max >= 0
  return (
    <div data-slot="usage-meter" data-state={state}>
      <div data-slot="usage-meter-head">
        <span data-slot="usage-meter-label" id={`${id}-label`}>
          {label}
        </span>
        <span data-slot="usage-meter-text">{text}</span>
      </div>
      {limited && (
        <meter
          data-slot="usage-meter-bar"
          min="0"
          max={max || 1}
          value={max ? value : 1}
          aria-labelledby={`${id}-label`}
          aria-valuetext={text}
        >
          {text}
        </meter>
      )}
      {said && <p data-slot="usage-meter-state">{said}</p>}
      {note && <p data-slot="usage-meter-note">{note}</p>}
      {actions !== undefined && actions !== null && actions !== false && (
        <div data-slot="usage-meter-actions">{actions}</div>
      )}
    </div>
  )
}

export { UsageMeter, type UsageMeterProps }
