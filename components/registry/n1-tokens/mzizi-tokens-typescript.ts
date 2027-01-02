/**
 * NYUCHI DESIGN TOKENS — N1: The Mathematical Substrate
 *
 * Canonical source: mzizi.dev
 * W3C Design Tokens Specification (2025.10) compliant
 * Nyuchi Frontend Architecture — Vertical Node N1
 *
 * THREE-TIER TOKEN ARCHITECTURE:
 *   1. Primitive: Raw values — never change regardless of theme or brand
 *   2. Semantic: Purpose-mapped aliases that adapt per theme (light/dark/high-contrast)
 *   3. Component: Scoped tokens for specific brand components
 *
 * WHERE THE COLOURS COME FROM:
 *   `lib/tokens/palette.source.ts` in the mzizi-registry repo is the canonical
 *   palette, and the only place a colour is authored. `pnpm tokens:sync`
 *   projects it into globals.css, into the Swift, Kotlin, ArkTS, React Native,
 *   Python and Rust token files, and into THE PALETTE REGION OF THIS FILE —
 *   everything between the `tokens:generated:ts-palette` markers in
 *   `paletteColors` below. Do not
 *   hand-edit a hex there; `pnpm tokens:verify` fails the build when it drifts,
 *   and `__tests__/tokens-surface-parity.test.ts` checks the families AND the
 *   hexes of all seven emitters against the source.
 *
 *   The rest of the file — the semantic tier, listing themes, brand overrides,
 *   component tokens, the status/severity systems — is hand-written, because
 *   none of it is in the palette. Where those tiers need a palette colour they
 *   REFERENCE the palette (`paletteColors.cobalt.value`, or `paletteVar()` for
 *   a `var(--color-…)` with the right fallback) rather than restating a hex.
 *
 *   This header used to read "This file is the source of truth. Platform
 *   generators read from it." That has not been true since the generator was
 *   written, and believing it is how this file drifted twice. First the
 *   five-name arrays in `generateCSSVariables()` outlived the five-and-five
 *   palette by two whole expansions, so a consumer got ten families of
 *   twenty-one. Then, with the families restored, six of them — terracotta,
 *   indigo, savanna, baobab, sunset and river — were still carrying their
 *   pre-Seven hexes: baobab was `#A5D6A7`, a green, where the palette says
 *   `#A1887F`, a brown. Both defects had the same cause and the same shape. A
 *   hand-maintained copy of generated data is invisible to the gate that
 *   guards the generated data, so it drifts and reports green while it does.
 *   Generating the region is the fix; retyping the six correct hexes would
 *   have rebuilt the trap with fresher numbers in it.
 *
 * TWENTY-ONE FAMILIES:
 *   Seven African Minerals (geological) + Seven Heritage Colors (atmospheric) +
 *   Seven Experimental tones (the heptagon). The same twenty-one that
 *   `/v1/brand` and the Mzizi MCP serve.
 *
 * "Thou hast ordered all things in measure, and number, and weight."
 * — The Bundu Order, v4.0.2
 */

// ═══════════════════════════════════════════════════════════════
// TIER 1 — PRIMITIVE TOKENS
// These are absolute values. They never change.
// ═══════════════════════════════════════════════════════════════

/**
 * THE PALETTE — GENERATED, NOT AUTHORED.
 *
 * Everything between the markers is emitted by `scripts/sync-tokens.ts` from
 * `lib/tokens/palette.source.ts`, the one file in the mzizi-registry repo where
 * a colour is authored. Run `pnpm tokens:sync` to regenerate it;
 * `pnpm tokens:verify` fails the build if it drifts, and
 * `__tests__/tokens-surface-parity.test.ts` fails if any of the seven emitters
 * disagrees with the palette on a family or a hex.
 *
 * DO NOT EDIT A HEX HERE. The edit is reverted by the next sync, and until then
 * this published registry item disagrees with globals.css, /v1/brand, the MCP
 * and the six other emitters — which is exactly the state terracotta, indigo,
 * savanna, baobab, sunset and river were in while this block was hand-kept.
 *
 * It is a declaration of its own rather than an inline block inside
 * `primitives` so that the rest of the token system can REFERENCE a palette
 * value (`paletteColors.cobalt.value`) instead of restating the hex. All 21
 * families: seven minerals (geological), seven heritage tones (atmospheric),
 * seven experimental (the heptagon). Each carries a dark-theme value and a
 * `<name>Light` counterpart; minerals additionally carry container and
 * on-container tiers.
 */
const paletteColors = {
  /* tokens:generated:ts-palette:start */
  // ─── SEVEN AFRICAN MINERALS (geological, from underground) ───────────────────
  // Dark-theme value first, then the light-theme counterpart as
  // `<name>Light` — the convention generateCSSVariables() relies on.
  cobalt: {
    value: "#00B0FF",
    description: "Primary blue, links, CTAs",
    family: "mineral",
  },
  cobaltLight: { value: "#0047AB", description: "Cobalt on light backgrounds" },
  tanzanite: {
    value: "#B388FF",
    description: "Purple accent, brand/logo, social features",
    family: "mineral",
  },
  tanzaniteLight: {
    value: "#4B0082",
    description: "Tanzanite on light backgrounds",
  },
  malachite: {
    value: "#64FFDA",
    description: "Success states, positive actions",
    family: "mineral",
  },
  malachiteLight: {
    value: "#004D40",
    description: "Malachite on light backgrounds",
  },
  gold: {
    value: "#FFD740",
    description: "Achievements, rewards, highlights",
    family: "mineral",
  },
  goldLight: { value: "#5D4037", description: "Gold on light backgrounds" },
  terracotta: {
    value: "#E1B07E",
    description: "Community features, warmth",
    family: "mineral",
  },
  terracottaLight: {
    value: "#A0522D",
    description: "Terracotta on light backgrounds",
  },
  sodalite: {
    value: "#3D5AFE",
    description: "AI/Shamwari surfaces, deep-reasoning states",
    family: "mineral",
  },
  sodaliteLight: {
    value: "#283593",
    description: "Sodalite on light backgrounds",
  },
  copper: {
    value: "#FF8A65",
    description: "Bundu ecosystem identity, the commons",
    family: "mineral",
  },
  copperLight: { value: "#BF5A36", description: "Copper on light backgrounds" },

  // ─── MINERAL CONTAINER COLORS ────────────────────────────────────────────────
  // Subtle background surfaces when a mineral is an area fill —
  // cards, banners, alerts, category-tinted sections.
  cobaltContainer: {
    value: "#E3F2FD",
    description: "Cobalt-tinted surface (light)",
  },
  cobaltContainerDark: {
    value: "#001F3F",
    description: "Cobalt-tinted surface (dark)",
  },
  tanzaniteContainer: {
    value: "#F3E5F5",
    description: "Tanzanite-tinted surface (light)",
  },
  tanzaniteContainerDark: {
    value: "#1A0033",
    description: "Tanzanite-tinted surface (dark)",
  },
  malachiteContainer: {
    value: "#E0F2F1",
    description: "Malachite-tinted surface (light)",
  },
  malachiteContainerDark: {
    value: "#00251A",
    description: "Malachite-tinted surface (dark)",
  },
  goldContainer: {
    value: "#FFF8E1",
    description: "Gold-tinted surface (light)",
  },
  goldContainerDark: {
    value: "#332200",
    description: "Gold-tinted surface (dark)",
  },
  terracottaContainer: {
    value: "#F5E6D3",
    description: "Terracotta-tinted surface (light)",
  },
  terracottaContainerDark: {
    value: "#3E2817",
    description: "Terracotta-tinted surface (dark)",
  },
  sodaliteContainer: {
    value: "#E8EAF6",
    description: "Sodalite-tinted surface (light)",
  },
  sodaliteContainerDark: {
    value: "#0D1442",
    description: "Sodalite-tinted surface (dark)",
  },
  copperContainer: {
    value: "#FBE4DA",
    description: "Copper-tinted surface (light)",
  },
  copperContainerDark: {
    value: "#3A1A0E",
    description: "Copper-tinted surface (dark)",
  },

  // ─── ON-CONTAINER COLORS (text/icons on container surfaces) ──────────────────
  cobaltOnContainer: {
    value: "#002966",
    description: "Text on cobalt container (light)",
  },
  cobaltOnContainerDark: {
    value: "#B3E5FC",
    description: "Text on cobalt container (dark)",
  },
  tanzaniteOnContainer: {
    value: "#2E004D",
    description: "Text on tanzanite container (light)",
  },
  tanzaniteOnContainerDark: {
    value: "#E1BEE7",
    description: "Text on tanzanite container (dark)",
  },
  malachiteOnContainer: {
    value: "#00332B",
    description: "Text on malachite container (light)",
  },
  malachiteOnContainerDark: {
    value: "#A7FFEB",
    description: "Text on malachite container (dark)",
  },
  goldOnContainer: {
    value: "#3E2723",
    description: "Text on gold container (light)",
  },
  goldOnContainerDark: {
    value: "#FFECB3",
    description: "Text on gold container (dark)",
  },
  terracottaOnContainer: {
    value: "#5D2906",
    description: "Text on terracotta container (light)",
  },
  terracottaOnContainerDark: {
    value: "#F5E6D3",
    description: "Text on terracotta container (dark)",
  },
  sodaliteOnContainer: {
    value: "#141A5C",
    description: "Text on sodalite container (light)",
  },
  sodaliteOnContainerDark: {
    value: "#C5CAE9",
    description: "Text on sodalite container (dark)",
  },
  copperOnContainer: {
    value: "#5C2410",
    description: "Text on copper container (light)",
  },
  copperOnContainerDark: {
    value: "#FFD3C2",
    description: "Text on copper container (dark)",
  },

  // ─── SEVEN HERITAGE COLORS (atmospheric, from above ground) ──────────────────
  indigo: {
    value: "#7986CB",
    description: "Twilight surfaces, deep atmosphere, mini-app moods",
    family: "heritage",
  },
  indigoLight: { value: "#4527A0", description: "Indigo on light backgrounds" },
  savanna: {
    value: "#E5C158",
    description: "Warm grassland surfaces, daylight atmosphere",
    family: "heritage",
  },
  savannaLight: {
    value: "#8D6E1A",
    description: "Savanna on light backgrounds",
  },
  baobab: {
    value: "#A1887F",
    description: "Earthy surfaces, grounded atmosphere, bark tones",
    family: "heritage",
  },
  baobabLight: { value: "#4E342E", description: "Baobab on light backgrounds" },
  sunset: {
    value: "#FF7043",
    description: "Warm accent surfaces, golden-hour atmosphere",
    family: "heritage",
  },
  sunsetLight: { value: "#D84315", description: "Sunset on light backgrounds" },
  river: {
    value: "#4DD0E1",
    description: "Cool surfaces, flowing atmosphere, water tones",
    family: "heritage",
  },
  riverLight: { value: "#006064", description: "River on light backgrounds" },
  hematite: {
    value: "#90A4AE",
    description: "Neutral anchor, mini-app surfaces, atmosphere",
    family: "heritage",
  },
  hematiteLight: {
    value: "#546E7A",
    description: "Hematite on light backgrounds",
  },
  kalahari: {
    value: "#E8D9B5",
    description: "Light anchor, warm backgrounds, mini-app surfaces",
    family: "heritage",
  },
  kalahariLight: {
    value: "#C9B589",
    description: "Kalahari on light backgrounds",
  },

  // ─── SEVEN EXPERIMENTAL TONES (the heptagon) ─────────────────────────────────
  // Hues offset 17 degrees apart, prime saturations, foregrounds
  // solved to P7. `--exp-*` in globals.css, `experimental` in
  // /v1/brand and the MCP.
  ember: {
    value: "#DA8766",
    description: "Ember — heptagon position 0",
    family: "experimental",
  },
  emberLight: { value: "#843D20", description: "Ember on light backgrounds" },
  acacia: {
    value: "#93A528",
    description: "Acacia — heptagon position 1",
    family: "experimental",
  },
  acaciaLight: { value: "#4D5615", description: "Acacia on light backgrounds" },
  fern: {
    value: "#2CB42B",
    description: "Fern — heptagon position 2",
    family: "experimental",
  },
  fernLight: { value: "#175E17", description: "Fern on light backgrounds" },
  lagoon: {
    value: "#2AAE9B",
    description: "Lagoon — heptagon position 3",
    family: "experimental",
  },
  lagoonLight: { value: "#165B51", description: "Lagoon on light backgrounds" },
  storm: {
    value: "#7E9BE0",
    description: "Storm — heptagon position 4",
    family: "experimental",
  },
  stormLight: { value: "#284CA6", description: "Storm on light backgrounds" },
  dusk: {
    value: "#BA87E2",
    description: "Dusk — heptagon position 5",
    family: "experimental",
  },
  duskLight: { value: "#742AAD", description: "Dusk on light backgrounds" },
  protea: {
    value: "#DF7BB4",
    description: "Protea — heptagon position 6",
    family: "experimental",
  },
  proteaLight: { value: "#932464", description: "Protea on light backgrounds" },
  /* tokens:generated:ts-palette:end */
} as const;

export const primitives = {
  color: {
    ...paletteColors,

    // Neutrals — warm stone palette (April 2026, AAA-optimised)
    // Named by role, not arbitrary grey percentage.
    white: { value: "#FAFAFA" },
    cream: {
      value: "#FAF9F5",
      description: "Light mode muted fill / warm cream",
    },
    warmGrey: {
      value: "#F3F3F1",
      description: "Light mode ambient background",
    },
    stone68: {
      value: "#B2AFA8",
      description: "Dark mode muted-foreground (AAA on all surfaces)",
    },
    stone27: {
      value: "#494840",
      description: "Light mode muted-foreground (AAA on all surfaces)",
    },
    overlay: {
      value: "#252421",
      description: "Dark mode modal/sheet surface (L14%)",
    },
    ambient: {
      value: "#0E0D0C",
      description: "Dark mode page background (L10%, warm stone)",
    },
    surface: { value: "#100F0E", description: "Dark mode card surface (L6%)" },
    deep: {
      value: "#050504",
      description: "Dark mode deepest fill (L2%, max text contrast)",
    },
    black: { value: "#000000" },

    // Semantic raw values
    success: { value: "#4ADE80" },
    warning: { value: "#FBBF24" },
    error: { value: "#F87171" },
    // `info` IS cobalt — the informational state and the primary blue are one
    // decision, not two that happen to agree. Read, not retyped.
    info: { value: paletteColors.cobalt.value },
  },

  // ─── SPACING SCALE (Nyuchi Design canonical) ───────────────
  spacing: {
    "0": { value: "0px" },
    xs: { value: "5px", description: "Tight gaps, icon padding" },
    sm: { value: "9px", description: "Compact spacing, inline gaps" },
    md: { value: "12px", description: "Default component padding" },
    base: { value: "17px", description: "Standard spacing" },
    lg: { value: "24px", description: "Section padding, card gaps" },
    xl: { value: "35px", description: "Page margins, large gaps" },
    "2xl": { value: "49px", description: "Section margins" },
    "3xl": { value: "70px", description: "Page section spacing" },
  },

  // ─── BORDER RADIUS (Nyuchi Design canonical) ──────────────
  // Base unit: 7px (--radius-unit). Ecosystem numbers: 5, 7, 12, 14, 17, all on the Bundu Order.
  // Buttons are ALWAYS pill (rounded-full, 9999px).
  radius: {
    none: { value: "0px" },
    xs: {
      value: "5px",
      description:
        "5px, a prime (owner 2026-12-22; was 4). The smallest marks: legend swatches, kbd keys, inline tags",
    },
    sm: {
      value: "7px",
      description: "Subtle rounding, checkboxes, small elements",
    },
    md: { value: "12px", description: "Cards, inputs, containers" },
    lg: { value: "14px", description: "Default radius, medium containers" },
    xl: {
      value: "17px",
      description: "Large cards, dialogs, prominent surfaces",
    },
    full: {
      value: "9999px",
      description: "Buttons, badges, pills, avatars — ALWAYS pill",
    },
    circle: { value: "50%", description: "Perfect circles" },
  },

  // ─── TYPOGRAPHY (Nyuchi Design canonical) ─────────────────
  // Noto Sans/Serif chosen for cross-language compatibility
  // (800+ languages including African languages and diacritics)
  fontFamily: {
    sans: {
      value: '"Noto Sans", system-ui, -apple-system, sans-serif',
      description: "Body/UI — all text, labels, descriptions",
    },
    serif: {
      value: '"Noto Serif", Georgia, "Times New Roman", serif',
      description: "Display — page titles, hero text, H1-H3",
    },
    mono: {
      value: '"JetBrains Mono", "Fira Code", monospace',
      description: "Code — blocks, terminal, technical",
    },
  },

  // Type scale (Nyuchi Design canonical)
  fontSize: {
    caption: {
      value: "14px",
      description:
        "0.875rem — Labels, metadata, timestamps: the Bundu caption floor",
    },
    bodySmall: {
      value: "14px",
      description: "0.875rem — Secondary text, descriptions",
    },
    body: {
      value: "17px",
      description: "1.0625rem — Default body text: the Bundu body floor",
    },
    bodyLarge: { value: "18px", description: "1.125rem — Lead paragraphs" },
    h5: {
      value: "20px",
      description: "1.25rem — Noto Sans 600 — Small headings",
    },
    h4: { value: "24px", description: "1.5rem — Noto Sans 600 — Card titles" },
    h3: {
      value: "30px",
      description: "1.875rem — Noto Serif 600 — Sub-sections",
    },
    h2: {
      value: "36px",
      description: "2.25rem — Noto Serif 600 — Section headings",
    },
    h1: { value: "48px", description: "3rem — Noto Serif 700 — Page titles" },
    display: {
      value: "72px",
      description: "4.5rem — Noto Serif 700 — Hero headlines",
    },
  },

  fontWeight: {
    light: { value: "300" },
    regular: { value: "400" },
    medium: { value: "500" },
    semibold: { value: "600" },
    bold: { value: "700" },
  },

  // ─── TOUCH TARGETS (Nyuchi Design canonical) ──────────────
  // APCA 3.0 AAA accessibility standard
  touchTarget: {
    default: {
      value: "45px",
      description:
        "Default interactive element height: the Bundu hit area, 3 x 15 (owner, 2026-11-19)",
    },
    sm: {
      value: "41px",
      description:
        "Dense secondary action, drawn at 41px (prime, owner 2026-11-19; was 40). The hit region stays at least 45px on touch and 24px on a desktop with a fine pointer",
    },
  },

  // ─── MOTION (Nyuchi Design canonical) ─────────────────────
  motion: {
    duration: {
      quick: { value: "100ms", description: "Micro-interactions, toggles" },
      standard: { value: "200ms", description: "Default transitions" },
      emphasis: { value: "350ms", description: "Entry/exit animations" },
      dramatic: {
        value: "500ms",
        description: "Page transitions, celebrations",
      },
    },
    easing: {
      entrance: {
        value: "cubic-bezier(0.0, 0.0, 0.2, 1)",
        description: "Elements entering view",
      },
      exit: {
        value: "cubic-bezier(0.4, 0.0, 1, 1)",
        description: "Elements leaving view",
      },
      standard: {
        value: "cubic-bezier(0.4, 0.0, 0.2, 1)",
        description: "General movement",
      },
      spring: {
        value: "cubic-bezier(0.175, 0.885, 0.32, 1.275)",
        description: "Bouncy, playful",
      },
    },
    stagger: {
      delay: { value: "50ms", description: "Per-item delay in lists" },
      maxItems: {
        value: "8",
        description: "Max items to stagger (beyond this, all appear together)",
      },
    },
  },

  // ─── SHADOWS / ELEVATION ──────────────────────────────────
  shadow: {
    sm: { value: "0 1px 2px rgba(20, 20, 19, 0.06)" },
    /** A card at rest. */
    soft: {
      value:
        "0 1px 3px rgba(20, 20, 19, 0.05), 0 3px 14px rgba(20, 20, 19, 0.05)",
    },
    md: { value: "0 3px 9px rgba(20, 20, 19, 0.08)" },
    lg: { value: "0 5px 21px rgba(20, 20, 19, 0.1)" },
    xl: { value: "0 9px 35px rgba(20, 20, 19, 0.12)" },
    glow: {
      value: "0 4px 20px rgba(100,255,218,0.3)",
      description: "Malachite glow for FABs",
    },
  },

  // ─── Z-INDEX SCALE ────────────────────────────────────────
  zIndex: {
    base: { value: "0" },
    dropdown: { value: "10" },
    sticky: { value: "20" },
    overlay: { value: "30" },
    modal: { value: "40" },
    toast: { value: "50" },
    tooltip: { value: "60" },
  },

  // ─── BREAKPOINTS ──────────────────────────────────────────
  breakpoint: {
    mobile: { value: "0px" },
    tablet: { value: "640px" },
    desktop: { value: "1024px" },
    wide: { value: "1440px" },
  },
} as const;

// ═══════════════════════════════════════════════════════════════
// TIER 2 — SEMANTIC TOKENS
// These change per theme. Values from Nyuchi Design canonical.
// ═══════════════════════════════════════════════════════════════

export type ThemeMode = "dark" | "light" | "high-contrast";

export const semanticTokens: Record<
  ThemeMode,
  Record<string, { value: string }>
> = {
  dark: {
    // Surfaces — SWAPPED arrangement, AAA-optimised (April 2026)
    // background is the AMBIENT page base (lighter, L10%)
    // card is the CONTENT surface (darker, L6%)
    // muted is the quiet fill: a step above the page and the card (#973)
    // overlay is the MODAL/SHEET surface (L14%, scrim creates pop)
    background: { value: "#0E0D0C" },
    foreground: { value: "#F5F5F4" },
    card: { value: "#100F0E" },
    "card-foreground": { value: "#F5F5F4" },
    muted: { value: "#2D2B27" },
    "muted-foreground": { value: "#B2AFA8" },
    overlay: { value: "#252421" },
    scrim: { value: "rgba(0,0,0,0.60)" },
    primary: { value: "#F5F5F4" },
    "primary-foreground": { value: "#0E0D0C" },
    secondary: { value: "#373532" },
    "secondary-foreground": { value: "#F5F5F4" },
    accent: { value: "#2D2B27" },
    "accent-foreground": { value: "#F5F5F4" },
    destructive: { value: "#F2B8B5" },
    border: { value: "rgba(255,255,255,0.06)" },
    input: { value: "rgba(255,255,255,0.06)" },
    ring: { value: "#F5F5F4" },
  },
  light: {
    // Surfaces — SWAPPED arrangement, AAA-optimised (April 2026)
    // background is the AMBIENT page base (warm grey, slightly tinted)
    // card is the CONTENT surface (pure white)
    // muted is the WARM CREAM fill
    // overlay is the MODAL/SHEET surface (white, same as card in light mode)
    background: { value: "#F3F3F1" },
    foreground: { value: "#141413" },
    card: { value: "#FFFFFF" },
    "card-foreground": { value: "#141413" },
    muted: { value: "#FAF9F5" },
    "muted-foreground": { value: "#494840" },
    overlay: { value: "#FFFFFF" },
    scrim: { value: "rgba(0,0,0,0.40)" },
    primary: { value: "#141413" },
    "primary-foreground": { value: "#FFFFFF" },
    secondary: { value: "#FAF9F5" },
    "secondary-foreground": { value: "#141413" },
    accent: { value: "#FAF9F5" },
    "accent-foreground": { value: "#141413" },
    destructive: { value: "#B3261E" },
    border: { value: "rgba(10,10,10,0.06)" },
    input: { value: "rgba(10,10,10,0.06)" },
    ring: { value: "#141413" },
  },
  "high-contrast": {
    background: { value: "#000000" },
    foreground: { value: "#FFFFFF" },
    card: { value: "#1A1A1A" },
    "card-foreground": { value: "#FFFFFF" },
    muted: { value: "#2A2A2A" },
    "muted-foreground": { value: "#E0E0E0" },
    primary: { value: "#FFFFFF" },
    "primary-foreground": { value: "#000000" },
    secondary: { value: "#2A2A2A" },
    "secondary-foreground": { value: "#FFFFFF" },
    accent: { value: "#2A2A2A" },
    "accent-foreground": { value: "#FFFFFF" },
    destructive: { value: "#FCA5A5" },
    border: { value: "#FFFFFF" },
    input: { value: "#FFFFFF" },
    ring: { value: "#FFFFFF" },
  },
};

// ═══════════════════════════════════════════════════════════════
// LISTING THEMES — Ten Colors of Africa
// Seven Minerals (geological) + Seven Heritage (atmospheric)
// Each theme provides a background gradient for listing pages.
// ═══════════════════════════════════════════════════════════════

export type ListingTheme =
  | "default"
  | "cobalt"
  | "tanzanite"
  | "malachite"
  | "gold"
  | "terracotta"
  | "indigo"
  | "savanna"
  | "baobab"
  | "sunset"
  | "river";

export const listingThemes: Record<
  ListingTheme,
  {
    name: string;
    accent: string | null;
    bg: string;
    surface: string;
    gradient: string | null;
    family: "mineral" | "heritage" | "default";
    origin: string;
  }
> = {
  default: {
    name: "Default",
    accent: null,
    bg: "#0E0D0C",
    surface: "#100F0E",
    gradient: null,
    family: "default",
    origin: "",
  },
  // Minerals
  cobalt: {
    name: "Cobalt",
    accent: primitives.color.cobalt.value,
    bg: "#001833",
    surface: "#002244",
    gradient: "linear-gradient(145deg, #000D1A 0%, #001833 50%, #002244 100%)",
    family: "mineral",
    origin: "Katanga (DRC), Zambian Copperbelt",
  },
  tanzanite: {
    name: "Tanzanite",
    accent: primitives.color.tanzanite.value,
    bg: "#1A0033",
    surface: "#2A0055",
    gradient: "linear-gradient(145deg, #0D001A 0%, #1A0033 50%, #2A0055 100%)",
    family: "mineral",
    origin: "Merelani Hills, Tanzania",
  },
  malachite: {
    name: "Malachite",
    accent: primitives.color.malachite.value,
    bg: "#002E25",
    surface: "#003D32",
    gradient: "linear-gradient(145deg, #001A14 0%, #002E25 50%, #003D32 100%)",
    family: "mineral",
    origin: "Congo Copper Belt",
  },
  gold: {
    name: "Gold",
    accent: primitives.color.gold.value,
    bg: "#1A1400",
    surface: "#2A2200",
    gradient: "linear-gradient(145deg, #0D0A00 0%, #1A1400 50%, #2A2200 100%)",
    family: "mineral",
    origin: "Ghana, South Africa, Mali",
  },
  terracotta: {
    name: "Terracotta",
    accent: primitives.color.terracotta.value,
    bg: "#1A0F05",
    surface: "#2A1A0A",
    gradient: "linear-gradient(145deg, #0D0800 0%, #1A0F05 50%, #2A1A0A 100%)",
    family: "mineral",
    origin: "Pan-African Sahel",
  },
  // Heritage
  indigo: {
    name: "Indigo",
    accent: primitives.color.indigo.value,
    bg: "#0D1040",
    surface: "#141866",
    gradient: "linear-gradient(145deg, #050820 0%, #0D1040 50%, #141866 100%)",
    family: "heritage",
    origin: "Yoruba adire, Kano dye pits, Shweshwe cloth",
  },
  savanna: {
    name: "Savanna",
    accent: primitives.color.savanna.value,
    bg: "#1A1408",
    surface: "#2A2010",
    gradient: "linear-gradient(145deg, #0D0A03 0%, #1A1408 50%, #2A2010 100%)",
    family: "heritage",
    origin: "Golden grasslands, Sahel to Southern Africa",
  },
  baobab: {
    name: "Baobab",
    accent: primitives.color.baobab.value,
    bg: "#0F1A0F",
    surface: "#1A2A1A",
    gradient: "linear-gradient(145deg, #060D06 0%, #0F1A0F 50%, #1A2A1A 100%)",
    family: "heritage",
    origin: "Tree of life, sub-Saharan Africa",
  },
  sunset: {
    name: "Sunset",
    accent: primitives.color.sunset.value,
    bg: "#2A0A02",
    surface: "#3D1005",
    gradient: "linear-gradient(145deg, #1A0500 0%, #2A0A02 50%, #3D1005 100%)",
    family: "heritage",
    origin: "African dusk, rose-copper sky",
  },
  river: {
    name: "River",
    accent: primitives.color.river.value,
    bg: "#002025",
    surface: "#003035",
    gradient: "linear-gradient(145deg, #001418 0%, #002025 50%, #003035 100%)",
    family: "heritage",
    origin: "Zambezi, Limpopo, Nile, Congo",
  },
};

// ═══════════════════════════════════════════════════════════════
// BRAND OVERRIDES — Per-app accent colors
// Each mini-app overrides the primary accent.
// ═══════════════════════════════════════════════════════════════

export type BrandId =
  | "mukoko"
  | "events"
  /** @deprecated Retired brand name (owner decision, 2026-10-04): use `events`, Mukoko Events. */
  | "nhimbe"
  | "bushtrade"
  | "lingo"
  | "shamwari"
  | "campfire"
  | "bytes"
  | "novels"
  | "news"
  | "places"
  | "circles"
  | "planner"
  | "transport"
  | "weather"
  | "health"
  | "jobs"
  | "wallet"
  | "kweli"
  | "learning"
  | "calendar"
  | "artifacts";

/**
 * One mini-app accent, resolved from the mineral it is assigned.
 *
 * `primary`, `container` and `onContainer` were literal hexes — seventeen
 * copies of seven palette values, which is seventeen chances to miss a palette
 * change. `circles` had already missed one: it carried terracotta's pre-Seven
 * `#D4A574` long after the palette said `#E1B07E`. They are read out of
 * `primitives.color` now, so a brand accent cannot disagree with the mineral it
 * names.
 *
 * `primaryHover` is the one value that is NOT derivable: it is a hand-picked
 * tint per mineral, not a formula (the seven existing tints lighten by
 * different amounts on different channels), so it stays authored and is passed
 * in. `primaryMuted` is exactly `primary` at 12% and is computed.
 */
function mutedFrom(hex: string, alpha = 0.12): string {
  const n = parseInt(hex.replace("#", "").slice(0, 6), 16);
  return `rgba(${(n >> 16) & 255},${(n >> 8) & 255},${n & 255},${alpha})`;
}

function brandAccent(mineral: string, primaryHover: string) {
  const palette = primitives.color as Record<string, { value: string }>;
  const primary = palette[mineral].value;
  return {
    primary,
    mineral,
    primaryHover,
    primaryMuted: mutedFrom(primary),
    container: palette[`${mineral}Container`].value,
    onContainer: palette[`${mineral}OnContainer`].value,
  };
}

/** A heritage or experimental family as an app accent: `primitives.color` carries no container pair for one, so those two are passed in. */
function paletteAccent(
  family: string,
  primaryHover: string,
  container: string,
  onContainer: string,
) {
  const primary = (primitives.color as Record<string, { value: string }>)[
    family
  ].value;
  return {
    primary,
    mineral: family,
    primaryHover,
    primaryMuted: mutedFrom(primary),
    container,
    onContainer,
  };
}

/** A shade between two families (`ecosystem[].shade`): `primary` is the mix, so it is written out. */
function shadeAccent(
  mineral: string,
  primary: string,
  primaryHover: string,
  container: string,
  onContainer: string,
) {
  return {
    primary,
    mineral,
    primaryHover,
    primaryMuted: mutedFrom(primary),
    container,
    onContainer,
  };
}

export const brandOverrides: Record<
  BrandId,
  {
    primary: string;
    mineral: string;
    primaryHover: string;
    primaryMuted: string;
    container: string;
    onContainer: string;
  }
> = {
  // ─── Mini-App accents (canonical from brand_ecosystem table) ──
  // App families share one colour and each app wears a close shade of it (owner decision,
  // 2027-01-01). Supportive apps (kweli, places) wear Mukoko's tanzanite; every Nyuchi
  // brand is gold.
  mukoko: brandAccent("tanzanite", "#CE9FFF"),
  // Mukoko Events (events.mukoko.com). Owner decision, 2026-10-04: the "nhimbe"
  // brand is retired; the mineral stays malachite. `nhimbe` is a deprecated
  // alias with the same accent so existing reads keep working.
  events: brandAccent("malachite", "#80FFE4"),
  /** @deprecated Alias of `events` (Mukoko Events). */
  nhimbe: brandAccent("malachite", "#80FFE4"),
  bushtrade: brandAccent("gold", "#FFDF6B"),
  lingo: paletteAccent("storm", "#9EB4E8", "#DBE0EB", "#1A409B"),
  // Sodalite, canon's mineral for shamwari (`/v1/brand` ecosystem). Canon
  // authors no sodalite hover tint, so this one is cobalt's rule (25% toward
  // white: #00B0FF -> #40C4FF) applied to #3D5AFE, until canon authors one.
  shamwari: brandAccent("sodalite", "#6E83FE"),
  campfire: paletteAccent("ember", "#E3A58C", "#EBDFDB", "#7A3115"),
  bytes: shadeAccent("cobalt", "#ADD5FA", "#C2E0FB", "#E7EAF7", "#2F2D7F"),
  novels: paletteAccent("indigo", "#9BA4D8", "#E7E7F6", "#311A76"),
  news: brandAccent("cobalt", "#40C4FF"),
  places: brandAccent("tanzanite", "#CE9FFF"),
  circles: brandAccent("terracotta", "#E9C49E"),
  planner: paletteAccent("protea", "#E79CC7", "#EBDBE4", "#841656"),
  transport: shadeAccent("gold", "#F5D364", "#F8DE8B", "#EFEBE7", "#543E20"),
  weather: paletteAccent("river", "#7ADCE9", "#E5EDED", "#003F42"),
  health: paletteAccent("fern", "#61C760", "#DBEBDB", "#0F570F"),
  jobs: paletteAccent("kalahari", "#EEE3C8", "#F9F7F2", "#3E3829"),
  wallet: paletteAccent("savanna", "#ECD182", "#F2EEE6", "#46360A"),
  // Kweli is a supportive app (owner decision, 2027-01-01); learning is a Nyuchi brand.
  kweli: brandAccent("tanzanite", "#CE9FFF"),
  learning: brandAccent("gold", "#FFDF6B"),
  calendar: shadeAccent("protea", "#F0C6D0", "#F4D4DC", "#F4E7EA", "#672238"),
  artifacts: shadeAccent("protea", "#EAC6E5", "#EFD4EC", "#F3E7F1", "#631D5D"),
};

// ═══════════════════════════════════════════════════════════════
// BRAND INDUSTRY CATEGORIES — Mineral associations by sector
// Each brand (Nyuchi enterprise, Mukoko super app, Shamwari AI)
// organises products into industry categories, each with a
// mineral accent that reflects the industry's emotional tone.
// ═══════════════════════════════════════════════════════════════

export type IndustryCategory = {
  mineral: string;
  label: string;
  products: string[];
};

export const brandIndustryCategories: Record<
  string,
  Record<string, IndustryCategory>
> = {
  nyuchi: {
    services: {
      mineral: "gold",
      label: "Services",
      products: ["Nyuchi Platform", "Tukmart", "Nyuchi Honey"],
    },
    travel: {
      mineral: "malachite",
      label: "Travel",
      products: ["Zimbabwe Travel Information", "Iconic Expeditions"],
    },
    // Gold, by owner decision (2026-10-04, mzizi-registry#404): every Nyuchi
    // brand is gold, and canon's `learning` row says so.
    education: {
      mineral: "gold",
      label: "Education",
      products: ["Nyuchi Learning", "Nyuchi Lingo"],
    },
    community: {
      mineral: "terracotta",
      label: "Community",
      products: ["Nyuchi Foundation", "Technology Leaders of Africa"],
    },
  },
  mukoko: {
    id: {
      mineral: "tanzanite",
      label: "Identity",
      products: ["Mukoko ID", "Digital Twin"],
    },
    news: {
      mineral: "cobalt",
      label: "News",
      products: ["Mukoko News", "Bytes", "Novels"],
    },
    social: {
      mineral: "terracotta",
      label: "Social",
      products: ["Campfire", "Circles"],
    },
    events: {
      mineral: "malachite",
      label: "Events",
      products: ["Mukoko Events"],
    },
    commerce: {
      mineral: "gold",
      label: "Commerce",
      products: ["BushTrade", "Wallet", "Transport", "Jobs"],
    },
    places: { mineral: "tanzanite", label: "Places", products: ["Places"] },
    productivity: {
      mineral: "protea",
      label: "Productivity",
      products: ["Planner", "Calendar", "Artifacts"],
    },
    wellness: {
      mineral: "malachite",
      label: "Wellness",
      products: ["Health", "Weather"],
    },
    trust: { mineral: "tanzanite", label: "Trust", products: ["Kweli"] },
    language: { mineral: "cobalt", label: "Language", products: ["Lingo"] },
  },
  shamwari: {
    ai: {
      mineral: "sodalite",
      label: "AI Companion",
      products: ["Shamwari AI", "Digital Twin"],
    },
  },
};

// ═══════════════════════════════════════════════════════════════
// TIER 3 — COMPONENT TOKENS
// Scoped values for specific brand components.
// ═══════════════════════════════════════════════════════════════

export const componentTokens = {
  header: { height: "56px", zIndex: "50" },
  bottomNav: { height: "80px", fabSize: "52px", fabRise: "24px" },
  sidebar: { width: "256px", collapsedWidth: "64px" },
  avatar: { sm: "32px", md: "40px", lg: "64px", xl: "80px", xxl: "120px" },
  badge: { height: "24px", padding: "0 9px", fontSize: "14px" },
  input: { height: "49px" },
  button: { height: "49px", heightSm: "49px", heightLg: "56px" },
  card: { padding: "21px", gap: "14px" },
  page: { maxWidth: "1280px", margin: "17px" },
  focusRing: { width: "2px", offset: "2px", color: "var(--ring)" },
  // GLOBAL CSS RULE (add to globals.css):
  // :focus-visible { outline: 2px solid var(--ring); outline-offset: 2px; }
  // button:focus-visible, a:focus-visible, [role="button"]:focus-visible,
  // input:focus-visible, select:focus-visible, textarea:focus-visible {
  //   outline: 2px solid var(--ring); outline-offset: 2px;
  // }
  mineralStrip: { width: "4px", position: "left", direction: "vertical" },
  listingImage: {
    aspectRatio: "1/1",
    description: "Always square — events, products, articles, places",
  },
} as const;

// ═══════════════════════════════════════════════════════════════
// CSS GENERATOR — Produces CSS custom properties for :root
// ═══════════════════════════════════════════════════════════════

/**
 * Every palette family in `primitives.color`, as `[name, family]` pairs, in
 * declaration order.
 *
 * This is the one place that answers "which colour families exist?", and it
 * answers it by reading the token data rather than by restating it. Anything
 * that needs the list — `generateCSSVariables()` below, the cross-surface
 * parity test, a downstream generator — asks here, so there is no second list
 * to forget to update.
 *
 * Container, on-container, neutral and semantic entries are deliberately not
 * families: they carry no `family` tag, and they are derived from or scoped to
 * a family rather than being one.
 */
export function paletteFamilies(): [string, PaletteFamily][] {
  return Object.entries(primitives.color).flatMap(([name, token]) =>
    "family" in token
      ? [[name, token.family as PaletteFamily] as [string, PaletteFamily]]
      : [],
  );
}

/** The three colour groups. Seven families each — the system is a heptagon three times over. */
export type PaletteFamily = "mineral" | "heritage" | "experimental";

/**
 * A `var(--color-<name>)` reference with the palette hex as its fallback.
 *
 * The fallback exists for contexts where the custom property is not defined —
 * an email, a canvas, a consumer who installed this item without globals.css —
 * and it was written out by hand at every call site. That made every fallback a
 * private copy of a palette value: `var(--color-terracotta)` still
 * named terracotta's pre-Seven hex long after the palette said `#E1B07E`, so a
 * chart rendered without the stylesheet drew the wrong brand colour and nothing
 * could tell. Reading the fallback out of `primitives.color` — which is itself
 * generated — means the two halves of the expression cannot disagree.
 */
export function paletteVar(name: string, theme: ThemeMode = "dark"): string {
  const palette = primitives.color as Record<
    string,
    { value: string } | undefined
  >;
  const token = palette[theme === "light" ? `${name}Light` : name];
  return token
    ? `var(--color-${name}, ${token.value})`
    : `var(--color-${name})`;
}

export function generateCSSVariables(
  theme: ThemeMode = "dark",
  brand: BrandId = "mukoko",
): string {
  const semantic = semanticTokens[theme];
  const brandColors = brandOverrides[brand];

  const lines: string[] = [":root {"];

  // Palette colours, theme-resolved.
  //
  // These keys are DERIVED from `primitives.color` — every entry carrying a
  // `family` tag is a palette family, and its light counterpart is `<name>Light`
  // by the convention the table above follows throughout.
  //
  // They used to be two hardcoded arrays, `["cobalt", "tanzanite", "malachite",
  // "gold", "terracotta"]` and `["indigo", "savanna", "baobab", "sunset",
  // "river"]`, written when the palette was five-and-five. The palette became
  // seven-and-seven and then gained the experimental seven; the arrays did not,
  // so this function emitted ten of twenty-one families and nothing failed.
  // sodalite, copper, hematite, kalahari and the whole experimental heptagon
  // were simply unreachable from generated CSS.
  //
  // Swapping five names for twenty-one would have fixed today and rebuilt the
  // trap for tomorrow: the next family added is the next one silently missing.
  // A literal list of what the data contains is the bug, not its length. So the
  // list is gone — add a family to `primitives.color` with a `family` tag and it
  // appears here, in globals.css, and in `__tests__/tokens-surface-parity.test.ts`
  // without anyone editing this function.
  for (const [name] of paletteFamilies()) {
    const key = theme === "light" ? `${name}Light` : name;
    const val = primitives.color[key as keyof typeof primitives.color];
    lines.push(`  --color-${name}: ${val.value};`);
  }

  // Radii
  for (const [key, val] of Object.entries(primitives.radius)) {
    lines.push(`  --radius-${key}: ${val.value};`);
  }

  // Spacing
  for (const [key, val] of Object.entries(primitives.spacing)) {
    lines.push(`  --space-${key}: ${val.value};`);
  }

  // Shadows
  for (const [key, val] of Object.entries(primitives.shadow)) {
    lines.push(`  --shadow-${key}: ${val.value};`);
  }

  // Touch targets
  lines.push(`  --touch-target: ${primitives.touchTarget.default.value};`);
  lines.push(`  --touch-target-sm: ${primitives.touchTarget.sm.value};`);

  // Motion
  for (const [key, val] of Object.entries(primitives.motion.duration)) {
    lines.push(`  --motion-${key}: ${val.value};`);
  }
  for (const [key, val] of Object.entries(primitives.motion.easing)) {
    lines.push(`  --easing-${key}: ${val.value};`);
  }

  // Semantic tokens (theme-dependent)
  for (const [key, val] of Object.entries(semantic)) {
    lines.push(`  --${key}: ${val.value};`);
  }

  // Brand overrides
  lines.push(`  --color-primary: ${brandColors.primary};`);
  lines.push(`  --color-primary-hover: ${brandColors.primaryHover};`);
  lines.push(`  --color-primary-muted: ${brandColors.primaryMuted};`);

  // Component tokens
  for (const [comp, tokens] of Object.entries(componentTokens)) {
    for (const [key, val] of Object.entries(tokens)) {
      lines.push(`  --${comp}-${key}: ${val};`);
    }
  }

  lines.push("}");
  return lines.join("\n");
}

// ═══════════════════════════════════════════════════════════════
// MULTI-PLATFORM TOKEN GENERATOR
//
// `css` and `json` are generated here because they cover the WHOLE token
// system — semantic tokens, brand overrides, listing themes, component tokens —
// which lives in this file.
//
// The per-platform COLOUR files (Swift, Kotlin, ArkTS, React Native, Python,
// Rust) are NOT generated here any more. They are written by
// `scripts/sync-tokens.ts` from the Supabase collections `styling-minerals` and
// `styling-heritage-colors`, and guarded by `pnpm tokens:verify`.
//
// The generators that stood here read a hardcoded in-file colour map: they
// emitted five minerals and five heritage tones against a seven-and-seven
// system, under `mukoko`-prefixed names, dark theme only. Keeping them would
// keep two sources of truth for one set of values inside the node whose
// covenant is "design decisions are data, not code".
// ═══════════════════════════════════════════════════════════════

export type PlatformFormat = "css" | "json";

export function generateTokens(format: PlatformFormat): string {
  if (format === "json") {
    return JSON.stringify(
      {
        primitives,
        semanticTokens,
        brandOverrides,
        listingThemes,
        componentTokens,
      },
      null,
      2,
    );
  }
  return generateCSSVariables();
}

// ═══════════════════════════════════════════════════════════════
// EXPORTS
// ═══════════════════════════════════════════════════════════════

// ═══════════════════════════════════════════════════════════════
// ═══════════════════════════════════════════════════════════════
// SEMANTIC STATUS & ALERT TOKEN SYSTEM
//
// IMPORTANT: These use GLOBALLY RECOGNIZED accessibility colors,
// NOT the Seven African Minerals. The minerals are brand identity
// (links, CTAs, achievements, community). Status colors are a
// SEPARATE universal system that works across all languages,
// literacy levels, and cultures. Color is the first thing people
// see — especially across Africa and different languages.
//
// WCAG AA compliant on both light and dark backgrounds.
// Based on: Material Design, Apple HIG, W3C accessibility guidelines.
// ═══════════════════════════════════════════════════════════════

/**
 * Universal status colors — WCAG AA compliant, globally recognized.
 * These are NOT minerals. Red = error. Amber = warning. Green = success.
 * People see color before text. This is critical for accessibility.
 */
export const universalStatus = {
  success: "#22C55E", // Green-500 — universal "go/safe/done/complete"
  warning: "#F59E0B", // Amber-500 — universal "caution/attention/pending"
  error: "#EF4444", // Red-500 — universal "stop/danger/error/failed"
  info: "#3B82F6", // Blue-500 — universal "notice/information/help"
  neutral: "#6B7280", // Gray-500 — neutral/inactive/disabled/unknown
} as const;

/**
 * Status tokens — the universal 5-state status system.
 * Every component that shows success/warning/error/info/neutral uses these.
 */
export const statusTokens = {
  success: {
    value: "var(--status-success, #22C55E)",
    css: "--status-success",
    hex: "#22C55E",
    label: "Success",
  },
  warning: {
    value: "var(--status-warning, #F59E0B)",
    css: "--status-warning",
    hex: "#F59E0B",
    label: "Warning",
  },
  error: {
    value: "var(--status-error, #EF4444)",
    css: "--status-error",
    hex: "#EF4444",
    label: "Error",
  },
  info: {
    value: "var(--status-info, #3B82F6)",
    css: "--status-info",
    hex: "#3B82F6",
    label: "Info",
  },
  neutral: {
    value: "var(--status-neutral, #6B7280)",
    css: "--status-neutral",
    hex: "#6B7280",
    label: "Neutral",
  },
} as const;

/**
 * Severity tokens — graduated urgency scale for alerts, weather, health.
 * Uses universally recognized color escalation: green → amber → orange → red.
 */
export const severityTokens = {
  low: {
    value: "var(--severity-low, #22C55E)",
    css: "--severity-low",
    hex: "#22C55E",
    label: "Low",
  },
  moderate: {
    value: "var(--severity-moderate, #F59E0B)",
    css: "--severity-moderate",
    hex: "#F59E0B",
    label: "Moderate",
  },
  high: {
    value: "var(--severity-high, #F97316)",
    css: "--severity-high",
    hex: "#F97316",
    label: "High",
  },
  severe: {
    value: "var(--severity-severe, #EF4444)",
    css: "--severity-severe",
    hex: "#EF4444",
    label: "Severe",
  },
  extreme: {
    value: "var(--severity-extreme, #DC2626)",
    css: "--severity-extreme",
    hex: "#DC2626",
    label: "Extreme",
  },
  cold: {
    value: "var(--severity-cold, #3B82F6)",
    css: "--severity-cold",
    hex: "#3B82F6",
    label: "Cold",
  },
} as const;

/**
 * Notification tokens — for toast, banner, and notification components.
 * Same universal colors as status — consistency across all notification types.
 */
export const notificationTokens = {
  success: {
    value: "var(--notification-success, #22C55E)",
    css: "--notification-success",
    hex: "#22C55E",
  },
  warning: {
    value: "var(--notification-warning, #F59E0B)",
    css: "--notification-warning",
    hex: "#F59E0B",
  },
  error: {
    value: "var(--notification-error, #EF4444)",
    css: "--notification-error",
    hex: "#EF4444",
  },
  info: {
    value: "var(--notification-info, #3B82F6)",
    css: "--notification-info",
    hex: "#3B82F6",
  },
} as const;

/**
 * Connection tokens — connectivity gradient for local-first architecture.
 * Green = online, Blue = syncing, Amber = cached, Red/Orange = offline.
 */
export const connectionTokens = {
  online: {
    value: "var(--connection-online, #22C55E)",
    css: "--connection-online",
    hex: "#22C55E",
    label: "Connected",
  },
  syncing: {
    value: "var(--connection-syncing, #3B82F6)",
    css: "--connection-syncing",
    hex: "#3B82F6",
    label: "Syncing",
  },
  cached: {
    value: "var(--connection-cached, #F59E0B)",
    css: "--connection-cached",
    hex: "#F59E0B",
    label: "Cached",
  },
  offline: {
    value: "var(--connection-offline, #EF4444)",
    css: "--connection-offline",
    hex: "#EF4444",
    label: "Offline",
  },
} as const;

/**
 * Verification tier tokens — these DO use minerals because they are BRAND identity.
 * Verification tiers are a Mukoko-specific concept, not a universal status.
 * The minerals communicate prestige and progression within the ecosystem.
 *
 * The ladder (owner decision 2026-10-24, #543): unverified → the neutral grey
 * (`--status-neutral`), community → terracotta, otp ("Contact Verified") → cobalt,
 * government → gold, licensed → tanzanite. The `--tier-*` roles themselves are defined once,
 * in `lib/tokens/roles.source.ts`, and emitted by `pnpm tokens:sync`.
 *
 * LEGACY: this is the `bundu.verificationTier` projection (`legacy_tier()` in assurance.py).
 * Each `--tier-*` role now aliases an assurance level or an attestation (`assuranceTokens`,
 * `attestationTokens` below); read those in new code. Community is not a rung there.
 */
export const verificationTokens = {
  unverified: {
    value: "var(--tier-unverified, var(--status-neutral))",
    css: "--tier-unverified",
    role: "status-neutral",
    label: "Unverified",
  },
  community: {
    value: `var(--tier-community, ${paletteVar("terracotta")})`,
    css: "--tier-community",
    mineral: "terracotta",
    label: "Community Verified",
  },
  otp: {
    value: `var(--tier-otp, ${paletteVar("cobalt")})`,
    css: "--tier-otp",
    mineral: "cobalt",
    label: "Contact Verified",
  },
  government: {
    value: `var(--tier-government, ${paletteVar("gold")})`,
    css: "--tier-government",
    mineral: "gold",
    label: "Government Verified",
  },
  licensed: {
    value: `var(--tier-licensed, ${paletteVar("tanzanite")})`,
    css: "--tier-licensed",
    mineral: "tanzanite",
    label: "Licensed Professional",
  },
} as const;

/**
 * Assurance levels — the Bundu trust model (nyuchi/nyuchi-api `gateway/lib/assurance.py`).
 * Ordered 0–4, so `>=` is meaningful: how strongly an identity is proven. Each level reads its
 * `--assurance-*` role (`lib/tokens/roles.source.ts`). `documented` → sodalite is new; the
 * other minerals are the owner's ladder of 2026-10-24 (#543).
 */
export const assuranceTokens = {
  none: {
    value: "var(--assurance-none, var(--status-neutral))",
    css: "--assurance-none",
    level: 0,
    role: "status-neutral",
    label: "Unverified",
  },
  otp: {
    value: `var(--assurance-otp, ${paletteVar("cobalt")})`,
    css: "--assurance-otp",
    level: 1,
    mineral: "cobalt",
    label: "Contact Verified",
  },
  documented: {
    value: `var(--assurance-documented, ${paletteVar("sodalite")})`,
    css: "--assurance-documented",
    level: 2,
    mineral: "sodalite",
    label: "Documents Checked",
  },
  government: {
    value: `var(--assurance-government, ${paletteVar("gold")})`,
    css: "--assurance-government",
    level: 3,
    mineral: "gold",
    label: "Government Verified",
  },
  licensed: {
    value: `var(--assurance-licensed, ${paletteVar("tanzanite")})`,
    css: "--assurance-licensed",
    level: 4,
    mineral: "tanzanite",
    label: "Licensed Professional",
  },
} as const;

/**
 * Attestations — unordered, held alongside the assurance level: who vouches for the subject.
 * Community is an attestation, never a rung below otp (assurance.py). Each reads its
 * `--attestation-*` role; `business` → malachite and `domain` → copper are new.
 */
export const attestationTokens = {
  community: {
    value: `var(--attestation-community, ${paletteVar("terracotta")})`,
    css: "--attestation-community",
    mineral: "terracotta",
    label: "Community Vouched",
  },
  business: {
    value: `var(--attestation-business, ${paletteVar("malachite")})`,
    css: "--attestation-business",
    mineral: "malachite",
    label: "Registered Business",
  },
  domain: {
    value: `var(--attestation-domain, ${paletteVar("copper")})`,
    css: "--attestation-domain",
    mineral: "copper",
    label: "Domain Verified",
  },
} as const;

/**
 * Crypto level tokens — universal color scale (green = safe, red = none).
 * NOT minerals — these are security indicators that must be instantly readable.
 */
export const cryptoTokens = {
  quantumSafe: {
    value: "var(--crypto-quantum-safe, #22C55E)",
    css: "--crypto-quantum-safe",
    hex: "#22C55E",
    label: "Quantum Safe",
  },
  classical: {
    value: "var(--crypto-classical, #3B82F6)",
    css: "--crypto-classical",
    hex: "#3B82F6",
    label: "Classical",
  },
  weak: {
    value: "var(--crypto-weak, #F59E0B)",
    css: "--crypto-weak",
    hex: "#F59E0B",
    label: "Weak",
  },
  none: {
    value: "var(--crypto-none, #EF4444)",
    css: "--crypto-none",
    hex: "#EF4444",
    label: "None",
  },
} as const;

/**
 * Moderation tokens — universal colors (green = approved, red = rejected).
 */
export const moderationTokens = {
  approved: {
    value: "var(--moderation-approved, #22C55E)",
    css: "--moderation-approved",
    hex: "#22C55E",
    label: "Approved",
  },
  pending: {
    value: "var(--moderation-pending, #F59E0B)",
    css: "--moderation-pending",
    hex: "#F59E0B",
    label: "Pending",
  },
  flagged: {
    value: "var(--moderation-flagged, #F97316)",
    css: "--moderation-flagged",
    hex: "#F97316",
    label: "Flagged",
  },
  rejected: {
    value: "var(--moderation-rejected, #EF4444)",
    css: "--moderation-rejected",
    hex: "#EF4444",
    label: "Rejected",
  },
} as const;

/**
 * Service health tokens — universal colors (green = operational, red = outage).
 */
export const serviceHealthTokens = {
  operational: {
    value: "var(--health-operational, #22C55E)",
    css: "--health-operational",
    hex: "#22C55E",
    label: "Operational",
  },
  degraded: {
    value: "var(--health-degraded, #F59E0B)",
    css: "--health-degraded",
    hex: "#F59E0B",
    label: "Degraded",
  },
  outage: {
    value: "var(--health-outage, #EF4444)",
    css: "--health-outage",
    hex: "#EF4444",
    label: "Outage",
  },
  maintenance: {
    value: "var(--health-maintenance, #3B82F6)",
    css: "--health-maintenance",
    hex: "#3B82F6",
    label: "Maintenance",
  },
} as const;

/**
 * Generate CSS custom property declarations for all semantic tokens.
 */
export function generateStatusCSS(): string {
  const lines = [":root {", "  /* Universal status colors — NOT minerals */"];
  const groups = [
    { name: "Status", tokens: statusTokens },
    { name: "Severity", tokens: severityTokens },
    { name: "Notification", tokens: notificationTokens },
    { name: "Connection", tokens: connectionTokens },
    { name: "Crypto", tokens: cryptoTokens },
    { name: "Moderation", tokens: moderationTokens },
    { name: "Health", tokens: serviceHealthTokens },
  ];
  for (const group of groups) {
    lines.push(`  /* ${group.name} */`);
    for (const [, token] of Object.entries(group.tokens)) {
      if ("css" in token && "hex" in token)
        lines.push(`  ${token.css}: ${token.hex};`);
    }
  }
  lines.push(
    "  /* Assurance levels and attestations — the --assurance-* / --attestation-* roles (assurance.py) */",
  );
  lines.push("  --assurance-none: var(--status-neutral);");
  lines.push(`  --assurance-otp: ${paletteVar("cobalt")};`);
  lines.push(`  --assurance-documented: ${paletteVar("sodalite")};`);
  lines.push(`  --assurance-government: ${paletteVar("gold")};`);
  lines.push(`  --assurance-licensed: ${paletteVar("tanzanite")};`);
  lines.push(`  --attestation-community: ${paletteVar("terracotta")};`);
  lines.push(`  --attestation-business: ${paletteVar("malachite")};`);
  lines.push(`  --attestation-domain: ${paletteVar("copper")};`);
  lines.push(
    "  /* Verification tiers — legacy aliases of the roles above (bundu.verificationTier) */",
  );
  lines.push("  --tier-unverified: var(--assurance-none);");
  lines.push("  --tier-community: var(--attestation-community);");
  lines.push("  --tier-otp: var(--assurance-otp);");
  lines.push("  --tier-government: var(--assurance-government);");
  lines.push("  --tier-licensed: var(--assurance-licensed);");
  lines.push("}");
  return lines.join("\n");
}

// CHART COLOR SYSTEM
// Maps chart indices to Seven African Minerals + Heritage colors.
// Replaces shadcn default --chart-1..5 with Nyuchi mineral palette.
// Import mineralChartConfig in any chart block for instant brand compliance.
// ═══════════════════════════════════════════════════════════════

/**
 * The `--chart-N` custom properties in globals.css take the first five minerals
 * in palette order, light theme in `:root` and dark in `.dark`. The hexes are
 * deliberately NOT restated here: they are in the generated palette region
 * above, and a comment that repeats a generated value is a copy that rots
 * silently — this one did, and went on naming terracotta's pre-Seven
 * `#D4A574` / `#8B4513` after the palette had moved.
 */

/** Pre-built chart configs mapping data keys to mineral colors */
export const mineralChartConfig = {
  /** Single-series chart — uses cobalt */
  single: (label: string) => ({
    value: { label, color: paletteVar("cobalt") },
  }),
  /** Two-series chart — cobalt + malachite */
  dual: (label1: string, label2: string) => ({
    [label1.toLowerCase().replace(/\\s/g, "_")]: {
      label: label1,
      color: paletteVar("cobalt"),
    },
    [label2.toLowerCase().replace(/\\s/g, "_")]: {
      label: label2,
      color: paletteVar("malachite"),
    },
  }),
  /** Five-series chart — the first five minerals in palette order */
  fiveMinerals: (labels: [string, string, string, string, string]) =>
    Object.fromEntries(
      labels.map((label, i) => [
        label.toLowerCase().replace(/\\s/g, "_"),
        { label, color: mineralChartColors[i] },
      ]),
    ),
  /** Heritage colors for the later series */
  heritage: Object.fromEntries(
    paletteFamilies()
      .filter(([, family]) => family === "heritage")
      .map(([name]) => [name, paletteVar(name)]),
  ),
} as const;

/**
 * Chart colour array for recharts — palette order, minerals then heritage.
 *
 * Derived from `paletteFamilies()` rather than listed, for the reason spelled
 * out on `generateCSSVariables()`: a literal list of what the palette contains
 * is the bug, not its length. The previous list held ten entries, frozen at the
 * five-and-five era, and five of those ten carried pre-Seven hexes.
 */
export const mineralChartColors: readonly string[] = paletteFamilies()
  .filter(([, family]) => family !== "experimental")
  .map(([name]) => paletteVar(name));

// ═══════════════════════════════════════════════════════════════
// COLOR RESOLUTION UTILITIES
// For Canvas-based charts and non-CSS-aware rendering contexts.
// CSS var() references don't work in Canvas 2D — these resolve
// them to concrete hex values at runtime.
// ═══════════════════════════════════════════════════════════════

/**
 * Resolve a CSS custom property to its computed value.
 * Returns the concrete color for Canvas 2D, WebGL, or native contexts.
 * Falls back to the raw string if resolution fails (SSR, DOM not ready).
 */
export function resolveColor(color: string): string {
  if (typeof window === "undefined") return color;
  if (!color.startsWith("var(")) return color;
  const prop = color
    .replace(/^var\(/, "")
    .replace(/\)$/, "")
    .split(",")[0]
    .trim();
  try {
    const resolved = getComputedStyle(document.documentElement)
      .getPropertyValue(prop)
      .trim();
    return resolved || color;
  } catch {
    return color;
  }
}

/**
 * Apply alpha to a resolved color string.
 * Handles hex (#RGB, #RRGGBB), rgb(), rgba(), hsl(), hsla(), oklch().
 * Canvas 2D cannot use CSS opacity — must compute rgba directly.
 */
export function hexWithAlpha(color: string, alpha: number): string {
  const a = Math.max(0, Math.min(1, alpha));
  if (!color || color.startsWith("var(")) return `rgba(0,0,0,${a})`;

  const rgbMatch = color.match(/^rgba?\((\d+),\s*(\d+),\s*(\d+)/);
  if (rgbMatch)
    return `rgba(${rgbMatch[1]},${rgbMatch[2]},${rgbMatch[3]},${a})`;

  const hslMatch = color.match(/^hsla?\(\s*([\d.]+),\s*([\d.]+)%,\s*([\d.]+)%/);
  if (hslMatch)
    return `hsla(${hslMatch[1]},${hslMatch[2]}%,${hslMatch[3]}%,${a})`;

  const oklchMatch = color.match(/^oklch\(\s*([\d.]+)\s+([\d.]+)\s+([\d.]+)/);
  if (oklchMatch)
    return `oklch(${oklchMatch[1]} ${oklchMatch[2]} ${oklchMatch[3]} / ${a})`;

  if (color.startsWith("#")) {
    const hex = color.replace("#", "");
    const base =
      hex.length === 3
        ? hex[0] + hex[0] + hex[1] + hex[1] + hex[2] + hex[2]
        : hex.length >= 6
          ? hex.slice(0, 6)
          : hex;
    return `#${base}${Math.round(a * 255)
      .toString(16)
      .padStart(2, "0")}`;
  }

  return `rgba(0,0,0,${a})`;
}

/**
 * Generate the canonical tokens.json — single source of truth for all platform generators.
 * The architecture doc specifies: "The source of truth is a single tokens.json file
 * that all platform generators read from."
 */
export function generateTokensJSON(): string {
  return JSON.stringify(
    {
      $schema: "https://mzizi.dev/tokens/v1",
      version: "4.0.2",
      generated: new Date().toISOString(),
      colors: { minerals: primitives.color, semantic: semanticTokens },
      radii: primitives.radius,
      typography: {
        family: primitives.fontFamily,
        size: primitives.fontSize,
        weight: primitives.fontWeight,
      },
      spacing: primitives.spacing,
      motion: primitives.motion,
      touchTargets: primitives.touchTarget,
      brandOverrides,
      chartColors: mineralChartColors,
      status: statusTokens,
      severity: severityTokens,
      notifications: notificationTokens,
      connection: connectionTokens,
      verification: verificationTokens,
      assurance: assuranceTokens,
      attestation: attestationTokens,
      crypto: cryptoTokens,
      moderation: moderationTokens,
      serviceHealth: serviceHealthTokens,
    },
    null,
    2,
  );
}

/**
 * Generate ArkTS/ArkUI tokens for HarmonyOS native shell.
 * Maps minerals + semantics to ArkUI Resource files + theme tokens.
 */
// `generateArkTS` was removed with the other platform generators above —
// same hardcoded five-and-five colour map. ArkTS now comes from
// `scripts/sync-tokens.ts` as mzizi-tokens-arkts.ets.

// ═══════════════════════════════════════════════════════════════
// ROLES — what a component names (#484)
// ═══════════════════════════════════════════════════════════════

/**
 * THE ROLES — GENERATED, NOT AUTHORED.
 *
 * Everything between the markers is emitted by `scripts/sync-tokens.ts` from
 * `lib/tokens/roles.source.ts`, the role manifest: each role's kind, the custom
 * property the stylesheet declares it as, and the Mzizi pack's value in both
 * themes. A component names a role (`text-status-success-text`,
 * `rounded-control`, `h-touch`), never a palette family, so a brand pack that
 * remaps the role restyles the component. Run `pnpm tokens:sync` to regenerate.
 */
export const roles = {
  /* tokens:generated:ts-roles:start */
  primary: {
    kind: "fill",
    cssVar: "--primary",
    light: "#546E7A",
    dark: "#C9D2D7",
  },
  "primary-foreground": {
    kind: "text",
    cssVar: "--primary-foreground",
    light: "#FFFFFF",
    dark: "#0E0D0C",
  },
  ring: { kind: "ui", cssVar: "--ring", light: "#0047AB", dark: "#86DCFF" },
  "brand-accent": {
    kind: "fill",
    cssVar: "--brand-accent",
    light: "#546E7A",
    dark: "#C9D2D7",
  },
  "brand-accent-foreground": {
    kind: "text",
    cssVar: "--brand-accent-foreground",
    light: "#FFFFFF",
    dark: "#0E0D0C",
  },
  "app-accent": {
    kind: "fill",
    cssVar: "--app-accent",
    light: "#546E7A",
    dark: "#C9D2D7",
  },
  "app-accent-foreground": {
    kind: "text",
    cssVar: "--app-accent-foreground",
    light: "#FFFFFF",
    dark: "#0E0D0C",
  },
  shared: {
    kind: "fill",
    cssVar: "--shared",
    light: "#3E515A",
    dark: "#C9D2D7",
  },
  "shared-foreground": {
    kind: "text",
    cssVar: "--shared-foreground",
    light: "#FFFFFF",
    dark: "#0E0D0C",
  },
  pitch: {
    kind: "surface",
    cssVar: "--pitch",
    light: "#FAFAFA",
    dark: "#050505",
  },
  void: {
    kind: "surface",
    cssVar: "--void",
    light: "#F8F8F7",
    dark: "#080807",
  },
  base: {
    kind: "surface",
    cssVar: "--base",
    light: "#F3F3F1",
    dark: "#0E0D0C",
  },
  surface: {
    kind: "surface",
    cssVar: "--surface",
    light: "#EEEEEC",
    dark: "#131211",
  },
  container: {
    kind: "surface",
    cssVar: "--container",
    light: "#E5E4E1",
    dark: "#1E1D1A",
  },
  overlay: {
    kind: "surface",
    cssVar: "--overlay",
    light: "#E0DFDC",
    dark: "#23221F",
  },
  raised: {
    kind: "surface",
    cssVar: "--raised",
    light: "#D6D5D1",
    dark: "#2E2C29",
  },
  scrim: {
    kind: "surface",
    cssVar: "--scrim",
    light: "rgba(0, 0, 0, 0.4)",
    dark: "rgba(0, 0, 0, 0.6)",
  },
  wash: {
    kind: "surface",
    cssVar: "--wash",
    light: "#E3E5E4",
    dark: "#252524",
  },
  muted: {
    kind: "surface",
    cssVar: "--muted",
    light: "#EEEEEC",
    dark: "#2D2B27",
  },
  "surface-qr": {
    kind: "surface",
    cssVar: "--surface-qr",
    light: "#FFFFFF",
    dark: "#FFFFFF",
  },
  "on-surface-qr": {
    kind: "text",
    cssVar: "--on-surface-qr",
    light: "#0E0D0C",
    dark: "#0E0D0C",
  },
  "text-primary": {
    kind: "text",
    cssVar: "--text-primary",
    light: "#373635",
    dark: "#E5E5E3",
  },
  "text-secondary": {
    kind: "text",
    cssVar: "--text-secondary",
    light: "#494847",
    dark: "#D3D3D1",
  },
  "text-tertiary": {
    kind: "text",
    cssVar: "--text-tertiary",
    light: "#6B6A69",
    dark: "#BABAB8",
  },
  "hero-text": {
    kind: "text",
    cssVar: "--hero-text",
    light: "#FFFFFF",
    dark: "#FFFFFF",
  },
  "muted-foreground": {
    kind: "text",
    cssVar: "--muted-foreground",
    light: "#494847",
    dark: "#D3D3D1",
  },
  success: {
    kind: "ui",
    cssVar: "--success",
    light: "#004D40",
    dark: "#64FFDA",
  },
  warning: {
    kind: "ui",
    cssVar: "--warning",
    light: "#7A5C00",
    dark: "#FFD866",
  },
  error: { kind: "ui", cssVar: "--error", light: "#B3261E", dark: "#F2B8B5" },
  info: { kind: "ui", cssVar: "--info", light: "#0047AB", dark: "#00B0FF" },
  neutral: {
    kind: "ui",
    cssVar: "--neutral",
    light: "#55514B",
    dark: "#A09C93",
  },
  offline: {
    kind: "ui",
    cssVar: "--offline",
    light: "#674C32",
    dark: "#BA9570",
  },
  syncing: {
    kind: "ui",
    cssVar: "--syncing",
    light: "#1C5962",
    dark: "#36ABBA",
  },
  "destructive-container": {
    kind: "surface",
    cssVar: "--destructive-container",
    light: "#FDEDED",
    dark: "#3E1818",
  },
  "status-success": {
    kind: "ui",
    cssVar: "--status-success",
    light: "#004D40",
    dark: "#64FFDA",
  },
  "status-success-container": {
    kind: "surface",
    cssVar: "--status-success-container",
    light: "#E0F2F1",
    dark: "#00251A",
  },
  "status-success-on-container": {
    kind: "text",
    cssVar: "--status-success-on-container",
    light: "#00332B",
    dark: "#A7FFEB",
  },
  "status-success-text": {
    kind: "text",
    cssVar: "--status-success-text",
    light: "#004D40",
    dark: "#64FFDA",
  },
  "status-warning": {
    kind: "ui",
    cssVar: "--status-warning",
    light: "#5D4037",
    dark: "#FFD740",
  },
  "status-warning-container": {
    kind: "surface",
    cssVar: "--status-warning-container",
    light: "#FFF8E1",
    dark: "#332200",
  },
  "status-warning-on-container": {
    kind: "text",
    cssVar: "--status-warning-on-container",
    light: "#3E2723",
    dark: "#FFECB3",
  },
  "status-warning-text": {
    kind: "text",
    cssVar: "--status-warning-text",
    light: "#5D4037",
    dark: "#FFD740",
  },
  "status-info": {
    kind: "ui",
    cssVar: "--status-info",
    light: "#0047AB",
    dark: "#00B0FF",
  },
  "status-info-container": {
    kind: "surface",
    cssVar: "--status-info-container",
    light: "#E3F2FD",
    dark: "#001F3F",
  },
  "status-info-on-container": {
    kind: "text",
    cssVar: "--status-info-on-container",
    light: "#002966",
    dark: "#B3E5FC",
  },
  "status-info-text": {
    kind: "text",
    cssVar: "--status-info-text",
    light: "#0047AB",
    dark: "#86DCFF",
  },
  "status-danger": {
    kind: "ui",
    cssVar: "--status-danger",
    light: "#A0522D",
    dark: "#E1B07E",
  },
  "status-danger-container": {
    kind: "surface",
    cssVar: "--status-danger-container",
    light: "#F5E6D3",
    dark: "#3E2817",
  },
  "status-danger-on-container": {
    kind: "text",
    cssVar: "--status-danger-on-container",
    light: "#5D2906",
    dark: "#F5E6D3",
  },
  "status-danger-text": {
    kind: "text",
    cssVar: "--status-danger-text",
    light: "#7B3F23",
    dark: "#EBCCA3",
  },
  "status-premium": {
    kind: "ui",
    cssVar: "--status-premium",
    light: "#4B0082",
    dark: "#B388FF",
  },
  "status-premium-container": {
    kind: "surface",
    cssVar: "--status-premium-container",
    light: "#F3E5F5",
    dark: "#1A0033",
  },
  "status-premium-on-container": {
    kind: "text",
    cssVar: "--status-premium-on-container",
    light: "#2E004D",
    dark: "#E3C2E8",
  },
  "status-premium-text": {
    kind: "text",
    cssVar: "--status-premium-text",
    light: "#4B0082",
    dark: "#DCC8FF",
  },
  "status-neutral": {
    kind: "ui",
    cssVar: "--status-neutral",
    light: "#55514B",
    dark: "#A09C93",
  },
  "status-neutral-container": {
    kind: "surface",
    cssVar: "--status-neutral-container",
    light: "#E5E4E1",
    dark: "#2E2C29",
  },
  "status-neutral-on-container": {
    kind: "text",
    cssVar: "--status-neutral-on-container",
    light: "#373635",
    dark: "#E5E5E3",
  },
  "status-neutral-text": {
    kind: "text",
    cssVar: "--status-neutral-text",
    light: "#494847",
    dark: "#D3D3D1",
  },
  "status-stable": {
    kind: "ui",
    cssVar: "--status-stable",
    light: "#004D40",
    dark: "#64FFDA",
  },
  "status-stable-container": {
    kind: "surface",
    cssVar: "--status-stable-container",
    light: "#E0F2F1",
    dark: "#00251A",
  },
  "status-stable-on-container": {
    kind: "text",
    cssVar: "--status-stable-on-container",
    light: "#00332B",
    dark: "#A7FFEB",
  },
  "status-stable-text": {
    kind: "text",
    cssVar: "--status-stable-text",
    light: "#004D40",
    dark: "#64FFDA",
  },
  "status-beta": {
    kind: "ui",
    cssVar: "--status-beta",
    light: "#0047AB",
    dark: "#00B0FF",
  },
  "status-beta-container": {
    kind: "surface",
    cssVar: "--status-beta-container",
    light: "#E3F2FD",
    dark: "#001F3F",
  },
  "status-beta-on-container": {
    kind: "text",
    cssVar: "--status-beta-on-container",
    light: "#002966",
    dark: "#B3E5FC",
  },
  "status-beta-text": {
    kind: "text",
    cssVar: "--status-beta-text",
    light: "#0047AB",
    dark: "#86DCFF",
  },
  "status-alpha": {
    kind: "ui",
    cssVar: "--status-alpha",
    light: "#5D4037",
    dark: "#FFD740",
  },
  "status-alpha-container": {
    kind: "surface",
    cssVar: "--status-alpha-container",
    light: "#FFF8E1",
    dark: "#332200",
  },
  "status-alpha-on-container": {
    kind: "text",
    cssVar: "--status-alpha-on-container",
    light: "#3E2723",
    dark: "#FFECB3",
  },
  "status-alpha-text": {
    kind: "text",
    cssVar: "--status-alpha-text",
    light: "#5D4037",
    dark: "#FFD740",
  },
  "status-deprecated": {
    kind: "ui",
    cssVar: "--status-deprecated",
    light: "#A0522D",
    dark: "#E1B07E",
  },
  "status-deprecated-container": {
    kind: "surface",
    cssVar: "--status-deprecated-container",
    light: "#F5E6D3",
    dark: "#3E2817",
  },
  "status-deprecated-on-container": {
    kind: "text",
    cssVar: "--status-deprecated-on-container",
    light: "#5D2906",
    dark: "#F5E6D3",
  },
  "status-deprecated-text": {
    kind: "text",
    cssVar: "--status-deprecated-text",
    light: "#7B3F23",
    dark: "#EBCCA3",
  },
  "assurance-none": {
    kind: "ui",
    cssVar: "--assurance-none",
    light: "#55514B",
    dark: "#A09C93",
  },
  "assurance-none-container": {
    kind: "surface",
    cssVar: "--assurance-none-container",
    light: "#E5E4E1",
    dark: "#2E2C29",
  },
  "assurance-none-on-container": {
    kind: "text",
    cssVar: "--assurance-none-on-container",
    light: "#373635",
    dark: "#E5E5E3",
  },
  "assurance-none-text": {
    kind: "text",
    cssVar: "--assurance-none-text",
    light: "#494847",
    dark: "#D3D3D1",
  },
  "assurance-otp": {
    kind: "ui",
    cssVar: "--assurance-otp",
    light: "#0047AB",
    dark: "#00B0FF",
  },
  "assurance-otp-container": {
    kind: "surface",
    cssVar: "--assurance-otp-container",
    light: "#E3F2FD",
    dark: "#001F3F",
  },
  "assurance-otp-on-container": {
    kind: "text",
    cssVar: "--assurance-otp-on-container",
    light: "#002966",
    dark: "#B3E5FC",
  },
  "assurance-otp-text": {
    kind: "text",
    cssVar: "--assurance-otp-text",
    light: "#0047AB",
    dark: "#86DCFF",
  },
  "assurance-documented": {
    kind: "ui",
    cssVar: "--assurance-documented",
    light: "#283593",
    dark: "#4E69FE",
  },
  "assurance-documented-container": {
    kind: "surface",
    cssVar: "--assurance-documented-container",
    light: "#E8EAF6",
    dark: "#0D1442",
  },
  "assurance-documented-on-container": {
    kind: "text",
    cssVar: "--assurance-documented-on-container",
    light: "#141A5C",
    dark: "#C7CCEA",
  },
  "assurance-documented-text": {
    kind: "text",
    cssVar: "--assurance-documented-text",
    light: "#283593",
    dark: "#C6CFFF",
  },
  "assurance-government": {
    kind: "ui",
    cssVar: "--assurance-government",
    light: "#5D4037",
    dark: "#FFD740",
  },
  "assurance-government-container": {
    kind: "surface",
    cssVar: "--assurance-government-container",
    light: "#FFF8E1",
    dark: "#332200",
  },
  "assurance-government-on-container": {
    kind: "text",
    cssVar: "--assurance-government-on-container",
    light: "#3E2723",
    dark: "#FFECB3",
  },
  "assurance-government-text": {
    kind: "text",
    cssVar: "--assurance-government-text",
    light: "#5D4037",
    dark: "#FFD740",
  },
  "assurance-licensed": {
    kind: "ui",
    cssVar: "--assurance-licensed",
    light: "#4B0082",
    dark: "#B388FF",
  },
  "assurance-licensed-container": {
    kind: "surface",
    cssVar: "--assurance-licensed-container",
    light: "#F3E5F5",
    dark: "#1A0033",
  },
  "assurance-licensed-on-container": {
    kind: "text",
    cssVar: "--assurance-licensed-on-container",
    light: "#2E004D",
    dark: "#E3C2E8",
  },
  "assurance-licensed-text": {
    kind: "text",
    cssVar: "--assurance-licensed-text",
    light: "#4B0082",
    dark: "#DCC8FF",
  },
  "attestation-community": {
    kind: "ui",
    cssVar: "--attestation-community",
    light: "#A0522D",
    dark: "#E1B07E",
  },
  "attestation-community-container": {
    kind: "surface",
    cssVar: "--attestation-community-container",
    light: "#F5E6D3",
    dark: "#3E2817",
  },
  "attestation-community-on-container": {
    kind: "text",
    cssVar: "--attestation-community-on-container",
    light: "#5D2906",
    dark: "#F5E6D3",
  },
  "attestation-community-text": {
    kind: "text",
    cssVar: "--attestation-community-text",
    light: "#7B3F23",
    dark: "#EBCCA3",
  },
  "attestation-business": {
    kind: "ui",
    cssVar: "--attestation-business",
    light: "#004D40",
    dark: "#64FFDA",
  },
  "attestation-business-container": {
    kind: "surface",
    cssVar: "--attestation-business-container",
    light: "#E0F2F1",
    dark: "#00251A",
  },
  "attestation-business-on-container": {
    kind: "text",
    cssVar: "--attestation-business-on-container",
    light: "#00332B",
    dark: "#A7FFEB",
  },
  "attestation-business-text": {
    kind: "text",
    cssVar: "--attestation-business-text",
    light: "#004D40",
    dark: "#64FFDA",
  },
  "attestation-domain": {
    kind: "ui",
    cssVar: "--attestation-domain",
    light: "#BF5A36",
    dark: "#FF8A65",
  },
  "attestation-domain-container": {
    kind: "surface",
    cssVar: "--attestation-domain-container",
    light: "#FBE4DA",
    dark: "#3A1A0E",
  },
  "attestation-domain-on-container": {
    kind: "text",
    cssVar: "--attestation-domain-on-container",
    light: "#5C2410",
    dark: "#FFD3C2",
  },
  "attestation-domain-text": {
    kind: "text",
    cssVar: "--attestation-domain-text",
    light: "#7E3B24",
    dark: "#FFC3B0",
  },
  "tier-unverified": {
    kind: "ui",
    cssVar: "--tier-unverified",
    light: "#55514B",
    dark: "#A09C93",
  },
  "tier-unverified-container": {
    kind: "surface",
    cssVar: "--tier-unverified-container",
    light: "#E5E4E1",
    dark: "#2E2C29",
  },
  "tier-unverified-on-container": {
    kind: "text",
    cssVar: "--tier-unverified-on-container",
    light: "#373635",
    dark: "#E5E5E3",
  },
  "tier-unverified-text": {
    kind: "text",
    cssVar: "--tier-unverified-text",
    light: "#494847",
    dark: "#D3D3D1",
  },
  "tier-community": {
    kind: "ui",
    cssVar: "--tier-community",
    light: "#A0522D",
    dark: "#E1B07E",
  },
  "tier-community-container": {
    kind: "surface",
    cssVar: "--tier-community-container",
    light: "#F5E6D3",
    dark: "#3E2817",
  },
  "tier-community-on-container": {
    kind: "text",
    cssVar: "--tier-community-on-container",
    light: "#5D2906",
    dark: "#F5E6D3",
  },
  "tier-community-text": {
    kind: "text",
    cssVar: "--tier-community-text",
    light: "#7B3F23",
    dark: "#EBCCA3",
  },
  "tier-otp": {
    kind: "ui",
    cssVar: "--tier-otp",
    light: "#0047AB",
    dark: "#00B0FF",
  },
  "tier-otp-container": {
    kind: "surface",
    cssVar: "--tier-otp-container",
    light: "#E3F2FD",
    dark: "#001F3F",
  },
  "tier-otp-on-container": {
    kind: "text",
    cssVar: "--tier-otp-on-container",
    light: "#002966",
    dark: "#B3E5FC",
  },
  "tier-otp-text": {
    kind: "text",
    cssVar: "--tier-otp-text",
    light: "#0047AB",
    dark: "#86DCFF",
  },
  "tier-government": {
    kind: "ui",
    cssVar: "--tier-government",
    light: "#5D4037",
    dark: "#FFD740",
  },
  "tier-government-container": {
    kind: "surface",
    cssVar: "--tier-government-container",
    light: "#FFF8E1",
    dark: "#332200",
  },
  "tier-government-on-container": {
    kind: "text",
    cssVar: "--tier-government-on-container",
    light: "#3E2723",
    dark: "#FFECB3",
  },
  "tier-government-text": {
    kind: "text",
    cssVar: "--tier-government-text",
    light: "#5D4037",
    dark: "#FFD740",
  },
  "tier-licensed": {
    kind: "ui",
    cssVar: "--tier-licensed",
    light: "#4B0082",
    dark: "#B388FF",
  },
  "tier-licensed-container": {
    kind: "surface",
    cssVar: "--tier-licensed-container",
    light: "#F3E5F5",
    dark: "#1A0033",
  },
  "tier-licensed-on-container": {
    kind: "text",
    cssVar: "--tier-licensed-on-container",
    light: "#2E004D",
    dark: "#E3C2E8",
  },
  "tier-licensed-text": {
    kind: "text",
    cssVar: "--tier-licensed-text",
    light: "#4B0082",
    dark: "#DCC8FF",
  },
  "chart-1": {
    kind: "fill",
    cssVar: "--chart-1",
    light: "#0047AB",
    dark: "#00B0FF",
  },
  "chart-2": {
    kind: "fill",
    cssVar: "--chart-2",
    light: "#4B0082",
    dark: "#B388FF",
  },
  "chart-3": {
    kind: "fill",
    cssVar: "--chart-3",
    light: "#004D40",
    dark: "#64FFDA",
  },
  "chart-4": {
    kind: "fill",
    cssVar: "--chart-4",
    light: "#5D4037",
    dark: "#FFD740",
  },
  "chart-5": {
    kind: "fill",
    cssVar: "--chart-5",
    light: "#A0522D",
    dark: "#E1B07E",
  },
  "chart-6": {
    kind: "fill",
    cssVar: "--chart-6",
    light: "#283593",
    dark: "#3D5AFE",
  },
  "chart-7": {
    kind: "fill",
    cssVar: "--chart-7",
    light: "#BF5A36",
    dark: "#FF8A65",
  },
  "chart-positive": {
    kind: "fill",
    cssVar: "--chart-positive",
    light: "#004D40",
    dark: "#64FFDA",
  },
  "chart-negative": {
    kind: "fill",
    cssVar: "--chart-negative",
    light: "#B3261E",
    dark: "#F2B8B5",
  },
  "chart-neutral": {
    kind: "fill",
    cssVar: "--chart-neutral",
    light: "#55514B",
    dark: "#A09C93",
  },
  "category-1": {
    kind: "fill",
    cssVar: "--category-1",
    light: "#0047AB",
    dark: "#00B0FF",
  },
  "category-2": {
    kind: "fill",
    cssVar: "--category-2",
    light: "#4B0082",
    dark: "#B388FF",
  },
  "category-3": {
    kind: "fill",
    cssVar: "--category-3",
    light: "#004D40",
    dark: "#64FFDA",
  },
  "category-4": {
    kind: "fill",
    cssVar: "--category-4",
    light: "#5D4037",
    dark: "#FFD740",
  },
  "category-5": {
    kind: "fill",
    cssVar: "--category-5",
    light: "#A0522D",
    dark: "#E1B07E",
  },
  "category-6": {
    kind: "fill",
    cssVar: "--category-6",
    light: "#283593",
    dark: "#3D5AFE",
  },
  "category-7": {
    kind: "fill",
    cssVar: "--category-7",
    light: "#BF5A36",
    dark: "#FF8A65",
  },
  background: {
    kind: "surface",
    cssVar: "--background",
    light: "#F3F3F1",
    dark: "#0E0D0C",
  },
  foreground: {
    kind: "text",
    cssVar: "--foreground",
    light: "#373635",
    dark: "#E5E5E3",
  },
  card: {
    kind: "surface",
    cssVar: "--card",
    light: "#FFFFFF",
    dark: "#1E1D1A",
  },
  "card-foreground": {
    kind: "text",
    cssVar: "--card-foreground",
    light: "#373635",
    dark: "#E5E5E3",
  },
  popover: {
    kind: "surface",
    cssVar: "--popover",
    light: "#EEEEEC",
    dark: "#2E2C29",
  },
  "popover-foreground": {
    kind: "text",
    cssVar: "--popover-foreground",
    light: "#373635",
    dark: "#E5E5E3",
  },
  secondary: {
    kind: "fill",
    cssVar: "--secondary",
    light: "#DBDAD7",
    dark: "#373532",
  },
  "secondary-foreground": {
    kind: "text",
    cssVar: "--secondary-foreground",
    light: "#373635",
    dark: "#E5E5E3",
  },
  destructive: {
    kind: "fill",
    cssVar: "--destructive",
    light: "#B3261E",
    dark: "#F3BDBA",
  },
  "destructive-foreground": {
    kind: "text",
    cssVar: "--destructive-foreground",
    light: "#FFFFFF",
    dark: "#0E0D0C",
  },
  "destructive-text": {
    kind: "text",
    cssVar: "--destructive-text",
    light: "#98201A",
    dark: "#F4C2BF",
  },
  "status-error": {
    kind: "ui",
    cssVar: "--status-error",
    light: "#B3261E",
    dark: "#F3BDBA",
  },
  "overlay-foreground": {
    kind: "text",
    cssVar: "--overlay-foreground",
    light: "#373635",
    dark: "#E5E5E3",
  },
  accent: {
    kind: "surface",
    cssVar: "--accent",
    light: "#DFE2E2",
    dark: "#20201F",
  },
  "accent-foreground": {
    kind: "text",
    cssVar: "--accent-foreground",
    light: "#373635",
    dark: "#E5E5E3",
  },
  border: { kind: "ui", cssVar: "--border", light: "#E7E5E0", dark: "#393734" },
  "border-control": {
    kind: "ui",
    cssVar: "--border-control",
    light: "#787774",
    dark: "#807F7D",
  },
  input: {
    kind: "surface",
    cssVar: "--input",
    light: "#FFFFFF",
    dark: "#100F0E",
  },
  sidebar: {
    kind: "surface",
    cssVar: "--sidebar",
    light: "#FFFFFF",
    dark: "#1E1D1A",
  },
  "sidebar-foreground": {
    kind: "text",
    cssVar: "--sidebar-foreground",
    light: "#373635",
    dark: "#E5E5E3",
  },
  "sidebar-primary": {
    kind: "fill",
    cssVar: "--sidebar-primary",
    light: "#546E7A",
    dark: "#C9D2D7",
  },
  "sidebar-primary-foreground": {
    kind: "text",
    cssVar: "--sidebar-primary-foreground",
    light: "#FFFFFF",
    dark: "#0E0D0C",
  },
  "sidebar-accent": {
    kind: "surface",
    cssVar: "--sidebar-accent",
    light: "#E5E4E1",
    dark: "#2E2C29",
  },
  "sidebar-accent-foreground": {
    kind: "text",
    cssVar: "--sidebar-accent-foreground",
    light: "#373635",
    dark: "#E5E5E3",
  },
  "sidebar-border": {
    kind: "ui",
    cssVar: "--sidebar-border",
    light: "#E7E5E0",
    dark: "#393734",
  },
  "sidebar-ring": {
    kind: "ui",
    cssVar: "--sidebar-ring",
    light: "#0047AB",
    dark: "#86DCFF",
  },
  "spacing-touch": {
    kind: "size",
    cssVar: "--size-touch",
    light: "45px",
    dark: "45px",
  },
  "spacing-touch-min": {
    kind: "size",
    cssVar: "--size-touch-min",
    light: "45px",
    dark: "45px",
  },
  "spacing-inset-floor": {
    kind: "size",
    cssVar: "--size-inset-floor",
    light: "14px",
    dark: "14px",
  },
  "spacing-gap-floor": {
    kind: "size",
    cssVar: "--size-gap-floor",
    light: "7px",
    dark: "7px",
  },
  "spacing-page-x": {
    kind: "size",
    cssVar: "--space-page-x",
    light: "21px",
    dark: "21px",
  },
  "spacing-page-x-wide": {
    kind: "size",
    cssVar: "--space-page-x-wide",
    light: "28px",
    dark: "28px",
  },
  "spacing-page-x-lg": {
    kind: "size",
    cssVar: "--space-page-x-lg",
    light: "35px",
    dark: "35px",
  },
  "spacing-page-x-xl": {
    kind: "size",
    cssVar: "--space-page-x-xl",
    light: "42px",
    dark: "42px",
  },
  "spacing-page-x-wide-dense": {
    kind: "size",
    cssVar: "--space-page-x-wide-dense",
    light: "21px",
    dark: "21px",
  },
  "spacing-section": {
    kind: "size",
    cssVar: "--space-section",
    light: "49px",
    dark: "49px",
  },
  "spacing-section-dense": {
    kind: "size",
    cssVar: "--space-section-dense",
    light: "28px",
    dark: "28px",
  },
  "spacing-container": {
    kind: "size",
    cssVar: "--space-container",
    light: "28px",
    dark: "28px",
  },
  "spacing-container-dense": {
    kind: "size",
    cssVar: "--space-container-dense",
    light: "21px",
    dark: "21px",
  },
  "spacing-container-gap": {
    kind: "size",
    cssVar: "--space-container-gap",
    light: "21px",
    dark: "21px",
  },
  "spacing-container-gap-dense": {
    kind: "size",
    cssVar: "--space-container-gap-dense",
    light: "14px",
    dark: "14px",
  },
  "spacing-card": {
    kind: "size",
    cssVar: "--space-card",
    light: "21px",
    dark: "21px",
  },
  "spacing-card-dense": {
    kind: "size",
    cssVar: "--space-card-dense",
    light: "14px",
    dark: "14px",
  },
  "spacing-card-gap": {
    kind: "size",
    cssVar: "--space-card-gap",
    light: "14px",
    dark: "14px",
  },
  "spacing-card-gap-dense": {
    kind: "size",
    cssVar: "--space-card-gap-dense",
    light: "7px",
    dark: "7px",
  },
  "spacing-card-stack": {
    kind: "size",
    cssVar: "--space-card-stack",
    light: "7px",
    dark: "7px",
  },
  "spacing-card-stack-dense": {
    kind: "size",
    cssVar: "--space-card-stack-dense",
    light: "7px",
    dark: "7px",
  },
  "spacing-control-x": {
    kind: "size",
    cssVar: "--space-control-x",
    light: "17px",
    dark: "17px",
  },
  "spacing-control-x-dense": {
    kind: "size",
    cssVar: "--space-control-x-dense",
    light: "12px",
    dark: "12px",
  },
  "spacing-field-x": {
    kind: "size",
    cssVar: "--space-field-x",
    light: "17px",
    dark: "17px",
  },
  "spacing-field-x-dense": {
    kind: "size",
    cssVar: "--space-field-x-dense",
    light: "12px",
    dark: "12px",
  },
  "spacing-control-gap": {
    kind: "size",
    cssVar: "--space-control-gap",
    light: "9px",
    dark: "9px",
  },
  "spacing-control-gap-dense": {
    kind: "size",
    cssVar: "--space-control-gap-dense",
    light: "7px",
    dark: "7px",
  },
  "spacing-control-between": {
    kind: "size",
    cssVar: "--space-control-between",
    light: "9px",
    dark: "9px",
  },
  "spacing-control-between-dense": {
    kind: "size",
    cssVar: "--space-control-between-dense",
    light: "9px",
    dark: "9px",
  },
  "spacing-chip-x": {
    kind: "size",
    cssVar: "--space-chip-x",
    light: "12px",
    dark: "12px",
  },
  "spacing-chip-x-dense": {
    kind: "size",
    cssVar: "--space-chip-x-dense",
    light: "9px",
    dark: "9px",
  },
  "spacing-pill-x": {
    kind: "size",
    cssVar: "--space-pill-x",
    light: "9px",
    dark: "9px",
  },
  "spacing-pill-x-dense": {
    kind: "size",
    cssVar: "--space-pill-x-dense",
    light: "5px",
    dark: "5px",
  },
  "spacing-pill-gap": {
    kind: "size",
    cssVar: "--space-pill-gap",
    light: "5px",
    dark: "5px",
  },
  "spacing-pill-gap-dense": {
    kind: "size",
    cssVar: "--space-pill-gap-dense",
    light: "3px",
    dark: "3px",
  },
  "spacing-label-gap": {
    kind: "size",
    cssVar: "--space-label-gap",
    light: "7px",
    dark: "7px",
  },
  "spacing-label-gap-dense": {
    kind: "size",
    cssVar: "--space-label-gap-dense",
    light: "5px",
    dark: "5px",
  },
  "spacing-control": {
    kind: "size",
    cssVar: "--size-control",
    light: "42px",
    dark: "42px",
  },
  "spacing-control-sm": {
    kind: "size",
    cssVar: "--size-control-sm",
    light: "42px",
    dark: "42px",
  },
  "spacing-control-lg": {
    kind: "size",
    cssVar: "--size-control-lg",
    light: "49px",
    dark: "49px",
  },
  "spacing-control-xl": {
    kind: "size",
    cssVar: "--size-control-xl",
    light: "56px",
    dark: "56px",
  },
  "spacing-control-icon": {
    kind: "size",
    cssVar: "--size-control-icon",
    light: "42px",
    dark: "42px",
  },
  "spacing-control-dense": {
    kind: "size",
    cssVar: "--size-control-dense",
    light: "33px",
    dark: "33px",
  },
  "spacing-field": {
    kind: "size",
    cssVar: "--size-field",
    light: "45px",
    dark: "45px",
  },
  "spacing-field-sm": {
    kind: "size",
    cssVar: "--size-field-sm",
    light: "45px",
    dark: "45px",
  },
  "radius-control": {
    kind: "radius",
    cssVar: "--r-control",
    light: "9999px",
    dark: "9999px",
  },
  "radius-field": {
    kind: "radius",
    cssVar: "--r-field",
    light: "9999px",
    dark: "9999px",
  },
  "radius-badge": {
    kind: "radius",
    cssVar: "--r-badge",
    light: "9999px",
    dark: "9999px",
  },
  "radius-card": {
    kind: "radius",
    cssVar: "--r-card",
    light: "14px",
    dark: "14px",
  },
  "radius-dialog": {
    kind: "radius",
    cssVar: "--r-dialog",
    light: "17px",
    dark: "17px",
  },
  "font-body": {
    kind: "font",
    cssVar: "--font-body",
    light: '"Noto Sans", ui-sans-serif, system-ui, sans-serif',
    dark: '"Noto Sans", ui-sans-serif, system-ui, sans-serif',
  },
  "font-display": {
    kind: "font",
    cssVar: "--font-display",
    light: '"Noto Serif", ui-serif, Georgia, serif',
    dark: '"Noto Serif", ui-serif, Georgia, serif',
  },
  "font-code": {
    kind: "font",
    cssVar: "--font-code",
    light: '"JetBrains Mono", ui-monospace, Menlo, monospace',
    dark: '"JetBrains Mono", ui-monospace, Menlo, monospace',
  },
  /* tokens:generated:ts-roles:end */
} as const;

export type RoleName = keyof typeof roles;
