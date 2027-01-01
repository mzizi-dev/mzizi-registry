import { readdirSync, readFileSync } from "node:fs"
import { join } from "node:path"
import { describe, expect, it } from "vitest"

/**
 * Every component takes its colours from the shared roles (owner, 2027-01-01: "Surface colors etc primary colors apply
 * to every component").
 *
 * One setting, `--primary`, recolours an app, and light, dark and the device's contrast setting reach every part. A
 * colour kept inside a component gets none of that, so each rule below names the role to use instead.
 */

const ROOT = join(process.cwd(), "components/registry")
const MINERALS = "cobalt|tanzanite|malachite|gold|terracotta|sodalite|copper"

/** Files whose own colours are the point, each with the reason. A new entry needs one too. */
const OWN_COLOURS: Record<string, string> = {
  "n2-primitives/camera-viewfinder.tsx": "Controls over live video, which has no theme.",
  "n2-primitives/caption-editor.tsx": "The colours are the choices a person picks for a caption.",
  "n2-primitives/chart.tsx": "Selectors that find the chart library's own grey and repaint it with a role.",
  "n2-primitives/color-picker.tsx": "The colours are the choices a person picks.",
  "n2-primitives/device-code.rs": "A QR code is black on white in every theme, or a camera can't read it.",
  "n2-primitives/device-code-format.ts": "A QR code is black on white in every theme, or a camera can't read it.",
  "n2-primitives/font-settings-panel.tsx": "Swatches of the reader's own dark and sepia pages.",
  "n2-primitives/lightbox.tsx": "A photo on black, whatever the theme.",
  "n2-primitives/media-filter-strip.tsx": "Labels over a photo.",
  "n2-primitives/mobile-money-selector.tsx": "Each network's own brand colour, with its name beside it.",
  "n2-primitives/novel-cover.tsx": "A label over cover art.",
  "n2-primitives/recording-controls.tsx": "Controls over live video.",
  "n2-primitives/story-creator.tsx": "A canvas the person paints.",
  "n2-primitives/telemedicine-widget.tsx": "Controls over live video.",
  "n2-primitives/video-player.tsx": "Controls over video.",
  "n2-primitives/video-trimmer.tsx": "Controls over video.",
  "n3-brand/mzizi-article-card.tsx": "A headline over a photo.",
  "n3-brand/mzizi-cover-wash-header.tsx": "A title over a photo.",
  "n3-brand/mzizi-create-listing.tsx": "Cover backgrounds a person picks.",
  "n3-brand/mzizi-email-preview.tsx": "An email shows on white, as the mail app will show it.",
  "n3-brand/mzizi-listing-card.tsx": "A label over a photo.",
  "n3-brand/mzizi-media.tsx": "The reader's light, dark and sepia pages, and controls over media.",
  "n3-brand/mzizi-offer-card.tsx": "A label over a photo.",
  "n3-brand/mzizi-place-card.tsx": "A label over a photo.",
  "n4-safety/mzizi-chain-gate.tsx": "Another network's own brand colour.",
  "n6-pages/login-03.tsx": "Google's mark.",
  "n6-pages/mzizi-detail-layout.tsx": "Controls over a photo.",
  "n6-pages/signup-05.tsx": "Google's mark.",
}

/** Names a component sets for itself or a library gives it. Not colours. */
const LOCAL_NAMES =
  /^(?:color-(?:$|(?:cobalt|tanzanite|malachite|gold|terracotta|sodalite|copper)-(?:brand|on-brand)$)|anchor-width|available-height|app-|aspect-|focusRing-|radix-|strip-room|token-name)/

function files(dir = ROOT): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
    const path = join(dir, e.name)
    if (e.isDirectory()) return e.name === "n1-tokens" ? [] : files(path)
    return /\.(?:tsx|ts|astro|rs)$/.test(e.name) ? [path] : []
  })
}

const sources = files().map((path) => ({
  name: path.slice(ROOT.length + 1),
  lines: readFileSync(path, "utf8")
    .split("\n")
    .map((text, i) => ({ text, n: i + 1 }))
    .filter(({ text }) => !/^\s*(?:\/\/|\/?\*)/.test(text)),
}))

function offenders(pattern: RegExp, { own = true } = {}) {
  return sources
    .filter(({ name }) => !own || !(name in OWN_COLOURS))
    .flatMap(({ name, lines }) =>
      lines.filter(({ text }) => pattern.test(text)).map(({ text, n }) => `${name}:${n} ${text.trim().slice(0, 120)}`)
    )
}

describe("every component's colours come from the shared roles", () => {
  it("finds the components", () => expect(sources.length).toBeGreaterThan(700))

  it("no colour carries a private fallback: write var(--status-success), not var(--status-success, #22C55E)", () => {
    expect(offenders(/var\(--[\w-]+,\s*(?:var\([^)]*,\s*)?#[0-9a-f]{3,8}/i, { own: false })).toEqual([])
  })

  it("no role is spelled out in brackets: write bg-primary, text-status-success-text or border-gold", () => {
    expect(
      offenders(/-\[(?:color:)?var\(--(?:color|status|brand|mineral|heritage|severity|connection)-[\w-]+\)\]/, {
        own: false,
      })
    ).toEqual([])
  })

  it("no stock palette colour: a status is text-status-*-text, an error text-destructive-text", () => {
    expect(
      offenders(
        /(?:text|bg|border|ring|fill|stroke|from|to|via)-(?:red|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose|slate|gray|zinc|neutral|stone)-\d{2,3}\b/,
        { own: false }
      )
    ).toEqual([])
  })

  it("no raw hex, and no white or black: text on a fill is its -foreground or -on-container role", () => {
    expect(offenders(/["'`(\s[]#(?:[0-9a-f]{6}|(?=\d*[a-f])[0-9a-f]{3})["'`)\s\]]/i)).toEqual([])
    expect(offenders(/(?<![\w-])(?:text|bg|border|ring|outline|fill|stroke)-(?:white|black)\b/)).toEqual([])
  })

  it("no colour name the stylesheet doesn't have: it would paint nothing, or its fallback, in every theme", () => {
    const css = readFileSync(join(ROOT, "n1-tokens/mzizi-tokens-globals.css"), "utf8")
    const known = new Set([...css.matchAll(/--([\w-]+)\s*:/g)].map((m) => m[1]))
    const missing = sources.flatMap(({ name, lines }) => {
      const own = new Set(
        lines.flatMap(({ text }) => [...text.matchAll(/--([\w-]+)["'\]]*(?:\s+as\s+\w+\])?\s*:/g)].map((m) => m[1]))
      )
      return lines.flatMap(({ text, n }) =>
        [...text.matchAll(/var\(\s*--([\w-]+)/g)]
          .map((m) => m[1])
          .filter((v) => v && !known.has(v) && !own.has(v) && !LOCAL_NAMES.test(v))
          // A chart names a colour for each of its own series.
          .filter((v) => !(/\/chart-/.test(name) && v.startsWith("color-")))
          .map((v) => `${name}:${n} --${v}`)
      )
    })
    expect(missing).toEqual([])
  })

  it("an action is filled by --primary, never by a mineral or a status", () => {
    const filled = new RegExp(`(?<![\\w:/-])bg-(?:${MINERALS}|status-\\w+)(?![\\w/-])`)
    const found = sources.flatMap(({ name, lines }) => {
      const source = lines.map(({ text }) => text).join("\n")
      return [...source.matchAll(/<button\b[\s\S]*?>\s*\n/g)]
        .filter((m) => filled.test(m[0]))
        .map((m) => `${name} ${filled.exec(m[0])?.[0]}`)
    })
    expect(found).toEqual([])
  })

  it("text on a tint of --primary is --foreground: the brand's own colour on its tint drops to 3.7:1 in light", () => {
    const found = sources.flatMap(({ name, lines }) =>
      lines.flatMap(({ text, n }) =>
        [...text.matchAll(/"[^"]*"/g)]
          .map((m) => m[0])
          .filter((c) => /(?<![:\w-])bg-primary\/(?:10|15|20)\b/.test(c) && /(?<![:\w-])text-primary(?![\w-])/.test(c))
          // A glyph alone needs 3:1, which every brand clears.
          .filter((c) => !/\bsize-10\b/.test(c))
          .map(() => `${name}:${n}`)
      )
    )
    // The tint on an element and the text inside it, under the same condition.
    const split = sources.flatMap(({ name, lines }) => {
      const by = new Map<string, string>()
      for (const { text } of lines) {
        const m = /^\s*([\w!. &|()]+?)\s*&&\s*"([^"]*)"/.exec(text)
        if (m?.[1]) by.set(m[1], `${by.get(m[1]) ?? ""} ${m[2]}`)
      }
      return [...by]
        .filter(([, c]) => /(?<![:\w-])bg-primary\/(?:10|15|20)\b/.test(c) && /(?<![:\w-])text-primary(?![\w-])/.test(c))
        .map(([when]) => `${name} when ${when}`)
    })
    expect([...found, ...split]).toEqual([])
  })

  it("every exception still needs its reason", () => {
    const pattern = /#[0-9a-f]{3,6}\b|-(?:white|black)\b/i
    const stale = Object.keys(OWN_COLOURS).filter((name) => {
      const file = sources.find((s) => s.name === name)
      return !file?.lines.some(({ text }) => pattern.test(text))
    })
    expect(stale).toEqual([])
  })
})
