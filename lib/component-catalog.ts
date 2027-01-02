import { readComponents } from "./registry"
import index from "../contracts/index.json"
import { familyOf } from "./component-families"
import retired from "./retired-nodes.json"

const retiredNodes: Record<string, string[]> = retired

// A node is a source and distribution boundary. Purposes are many-to-many and
// can cross those boundaries. Never derive install paths or access from them.
export const purposes = {
  updates: ["mzizi-update-prompt", "changelog-entry", "deployment-status-card"],
  events: ["event-block", "event-rsvp-inline", "mzizi-event-card", "mzizi-registration-card", "mzizi-rsvp-button", "mzizi-ticket-card"],
  pricing: ["money", "app-money", "currency-input", "exchange-rate", "app-plan-summary", "mzizi-registration-card", "mzizi-rsvp-button", "mzizi-payment-summary"],
  navigation: ["app-nav", "app-side-nav", "app-tab-nav", "app-shell", "mzizi-bottom-nav", "mzizi-sidebar-nav", "mzizi-tv-nav", "discover-shell", "breadcrumb"],
  messaging: ["ai-chat", "chat-bubble", "chat-input", "chat-layout", "chat-list", "chat-page", "message-thread", "mzizi-message-bubble", "mzizi-conversation-row"],
  weather: ["mzizi-forecast-card", "mzizi-gauge-card", "arc-gauge", "time-series-chart", "mzizi-timeline-scrubber", "mzizi-map-sheet"],
  forms: ["app-input", "app-label", "mzizi-icon-picker", "address-input", "currency-input", "input", "label", "checkbox", "checklist", "combobox", "date-picker", "switch"],
  charts: ["canvas-chart", "arc-gauge", "time-series-chart", "app-bar-chart", "mzizi-gauge-card"],
}

const byName = new Map<string, string[]>()
for (const [purpose, names] of Object.entries(purposes)) {
  for (const name of names) {
    const tags = byName.get(name) ?? []
    tags.push(purpose)
    byName.set(name, tags)
  }
}

const contracts = new Map<string, Set<string>>()
for (const entry of index.contracts) {
  for (const name of [entry.tsx, entry.astro, entry.rs]) {
    if (!name) continue
    const refs = contracts.get(name) ?? new Set<string>()
    refs.add(entry.name)
    contracts.set(name, refs)
  }
}

/**
 * Whether an item answers to a node number.
 *
 * Nodes 9, 10, 11 and 13 hold no parts since version 5. Anyone who still asks for one gets the
 * parts it used to hold, wherever they are now, in place of an empty list.
 */
export function onNode(item: { name: string; node?: number | null }, node: number): boolean {
  return item.node === node || (retiredNodes[node]?.includes(item.name) ?? false)
}

export interface CatalogQuery {
  node?: number
  family?: string
  purpose?: string
  collection?: string
  source?: string
  contract?: string
}

/** Browse implementations by source extension, independent of contract coverage. */
export function componentCatalog(query: CatalogQuery = {}) {
  return readComponents().map((item) => {
    const tags = [...(byName.get(item.name) ?? [])]
    if (/^chart(?:-|$)/.test(item.name)) tags.push("charts")
    return {
      name: item.name,
      node: item.node ?? null,
      family: familyOf(item.name),
      collection: item.meta?.collection ?? null,
      purposes: tags,
      sources: Object.keys(item.sources ?? {}).sort(),
      contracts: [...(contracts.get(item.name) ?? [])].sort(),
    }
  }).filter((row) =>
    (query.node === undefined || onNode(row, query.node)) &&
    (query.family === undefined || row.family === query.family) &&
    (query.collection === undefined || row.collection === query.collection) &&
    (query.purpose === undefined || row.purposes.includes(query.purpose)) &&
    (query.source === undefined || row.sources.includes(query.source)) &&
    (query.contract === undefined || row.contracts.includes(query.contract))
  )
}
