Mzizi is the root system beneath the Bundu ecosystem: Mukoko, Nyuchi, Shamwari, Mukoko Events and every mini-app. It is warm paper, ink-dark type and the colours of the continent's minerals, with every control shaped as a pill. The philosophy is Ubuntu: _Ndiri nekuti tiri_ — I am because we are.

## Accessibility wins

**Accessibility wins every time** (owner, 2027-01-01). Where calm, a brand colour or a mini app's colour conflicts with a contrast figure or the Bundu floor, accessibility decides. Body text is 7:1, other text 4.5:1, a control's edge and a focus ring 3:1, and a quiet button's fill is 1.25:1 or more from whatever it lies on, in light and dark.

## Content fundamentals

**Voice.** Speak like a knowledgeable friend, not a corporation. Use simple, clear language, active voice and direct address ("you"). Be warm and encouraging, never condescending. Write for technical and non-technical readers at once, and explain any jargon you use.

**Casing.** Brand wordmarks take an initial capital everywhere, including headings, labels and running text: Mzizi, Mukoko, Nyuchi, Bundu, Shamwari, Kweli, Fundi (owner decision, 2026-11-23). Never write "mukoko" or "NYUCHI" as a wordmark. Code identifiers keep their own spelling: package names, domains and slugs such as `mukoko-news` stay lowercase. A product name the canon spells out, such as **Mukoko Events** (formerly nhimbe), is written exactly as `lib/tokens/brand.source.ts` gives it. Use sentence case for UI labels and headings.

**Culture.** Reference African origins and meanings where they matter. Every mineral carries an origin, such as "Merelani Hills, Tanzania". Shona terms stand as first-class words, with the meaning alongside: _Musha_ (home), _Basa_ (work), _Nhaka_ (heritage). Don't assume Western-centric references. Example copy uses African names and places (Tendai, Harare, Book Café).

**No decoration.** Don't use emoji as ornament. Use icons from the icon set instead (see Iconography).

**The covenant test.** Before shipping copy or a feature, ask: does this strengthen the community, or does it extract from it? Never design for addiction, and never let advertisers decide what people see.

## Visual foundations

### Surfaces

- The page is `background`, a warm grey (`#f3f2ee` / `#1b1a17`) covered in the **engineering dot grid**: 1px dots in `dot-color` at the 24px `dot-pitch`, fixed to the viewport. The grid only shows between opaque surfaces.
- **Layers: use the part and say nothing. Each part knows its own layer, and a card in a card steps up by itself.** Name a layer only to override it.

  | Layer  | Fill                                | Light     | Dark      | What goes there                           |
  | ------ | ----------------------------------- | --------- | --------- | ----------------------------------------- |
  | Page   | `background`                        | `#f3f3f1` | `#0e0d0c` | The body, set by the stylesheet           |
  | Card   | `card`                              | `#ffffff` | `#1e1d1a` | A card, a list or a table on the page     |
  | Nested | automatic, a 7% tint of the text    | one step  | one step  | A card in a card, a menu or a dark dialog |
  | Menu   | `popover`                           | `#eeeeec` | `#2e2c29` | Menus, toasts and palettes                |
  | Dialog | `background`, and `overlay` in dark | `#f3f3f1` | `#23221f` | Dialogs and sheets, over a `scrim`        |

  In dark, each layer up is lighter. Never draw a card darker than its page. Example: an orders page is `background`, its list is a `Card`, and a delivery card inside the list is another `Card`, with no class on either: white then a light grey in light, and two steps lighter than the page in dark.

- A quiet button is `secondary` with a `border-control` edge, never `muted` and never the card's own colour. Both are measured from the layer under it, a card in a card included.
- Initials, a photo still loading, a chip and a progress track use `muted`: 9% of the text colour over the layer it lies on, so it never looks like a hole in dark. A row of choices in one box (tabs, a segmented control) is `muted`, `input` in dark, and the chosen one is `card`, `secondary` in dark.
- For elevation-aware layouts, use the rungs: `pitch` → `void` → `surface` → `container` → `raised`.
- Borders are hairlines: `border` is 6% ink. **A card is soft: no edge, a slight lift (`elevation-soft`).** When a device asks for more contrast or less transparency, or forces its own colours, the lift becomes a hairline all the way round by itself. Ask for the hairline (`edge="line"`) where a card needs it. Choose one look for a screen. A card may take a palette colour for its whole edge only where it has to be told apart (`tone`), never by default.
- Every `elevation-*` token above `elevation-soft` is only for things that float above the page (menus, sheets, the phone bar). Never make a shadow from `foreground`: in dark it glows.
- Under a pointer, a row or a quiet button takes a 6% tint of `foreground`, a part with its own fill takes `secondary`, and a card's edge goes to `border-control`. Nothing lifts or zooms. Never use `muted` for a hover: it is the same fill as a part that isn't pressed.
- **A side edge is banned**: no card, alert, quote, row or menu item has a line on one side, coloured or not. Show the colour as a dot, an icon or a tint, with words.
- Listing rows, place rows and the alert banner have the same 1px outline on all four sides, not a thick coloured stripe down one side. The mineral or the severity shows in the badge, the icon tile, the label or a soft fill.

### Ink and accent

- `primary` is the product's own colour: the main button, the chosen item, the unread mark and checked controls. The registry default is Mzizi's hematite, and each product sets it to its own ecosystem mineral (see below).
- `brand-accent` is a second brand colour for accent fills and the page wash, with `brand-accent-foreground` on top. It follows `primary` unless a product names one. Mukoko Circles does.
- Status: `success` (malachite), `warning` (amber), `destructive` (error), `info` (cobalt), `neutral`, `offline`, `syncing`. Destructive actions use a 10% `destructive` tint with `destructive` text, never a solid red block. Always pair a status colour with a word or icon.
- **Every part takes its colours from these roles, so one setting recolours an app.** The main action, the chosen item and the unread mark use `primary`. Something that means a state uses its status: a pill is `status-success-container` with `status-success-on-container`, a word alone is `status-success-text`, a dot is `status-success`. A chart uses `chart-1` to `chart-7`. Name a palette colour only when the colour itself is the message, such as a transport line or a card's `tone`. Text on a tint of `primary` is `foreground`. Example: an approve button is `bg-primary text-primary-foreground` in every app, and Mukoko Events makes it malachite by setting `primary` once.

### Ecosystem colours

The canon is the `ecosystem` list in `lib/tokens/brand.source.ts`, with `appFamilies` beside it (owner decisions, 2027-01-01).

- **Brands** wear one colour: Bundu `copper`, Nyuchi `gold`, Mukoko `tanzanite`, Shamwari `sodalite`, Mzizi `hematite`, Bundu Family `baobab`.
- **Most apps wear the brand above them.** Every Nyuchi app is gold and most Bundu apps are copper. A supportive Mukoko app (Kweli, and Pulse and Places until the owner says otherwise) is tanzanite. A new app needs no colour: set `data-brand` to the brand above it.
- **Mukoko's own apps come in app families.** Apps that do related work share one colour, and each wears a close shade of it:

| App family               | Colour and its job      | Apps                                                                                    |
| ------------------------ | ----------------------- | --------------------------------------------------------------------------------------- |
| Communications           | `terracotta`, community | Circles `terracotta`, Campfire `ember`                                                  |
| Business and places      | `gold`, value           | Bushtrade `gold`, Wallet `savanna`, Transport `gold` towards `savanna`, Jobs `kalahari` |
| Productivity             | `protea`, time          | Planner `protea`, Calendar `protea` towards `ember`, Artifacts `protea` towards `dusk`  |
| Media and learning       | `cobalt`, knowledge     | News `cobalt`, Lingo `storm`, Novels `indigo`, Bytes `cobalt` towards `dusk`            |
| Gatherings and wellbeing | `malachite`, growth     | Mukoko Events `malachite`, Weather `river`, Health `fern`                               |

- **Tell two apps apart by name and icon**, never by shade alone.
- **Shared parts** (tasks, projects, chat) wear `shared`, a readable hematite, in every app and brand. Put `data-shared-part` on the part; its icons, counts and actions follow.

`nhimbe` survives only as a deprecated alias of Mukoko Events. Never use it in new work.

### The 21 colour families

There are three groups of seven, and each colour works in both themes.

- **Seven Minerals** are functional roles. Each comes with `-container` and `-on-container` tokens for chips and callouts:
  `cobalt` (Knowledge — links, CTAs), `tanzanite` (Identity — brand, social), `malachite` (Growth — success), `gold` (Value — rewards), `terracotta` (Community), `sodalite` (Intelligence — AI and Shamwari surfaces), `copper` (Stewardship — the Bundu commons).
  The minerals fall into two families: **deep-earth** (cobalt, tanzanite, malachite, sodalite) and **hand** (gold, terracotta, copper).
- **Seven Heritage** tones set the atmosphere, not UI state: `indigo`, `savanna`, `baobab`, `sunset`, `river`, `hematite`, `kalahari`. Use them for app shades, mini-app moods and cover washes.
- **Experimental Seven** is a computed heptagon of hues offset by 17°: `ember`, `acacia`, `fern`, `lagoon`, `storm`, `dusk`, `protea`. Each has `-container`, `-on` and `-ui` tiers. Use `-ui` only for non-text marks. They are in full use (owner decision, 2027-01-01): as app shades, and in charts and newsroom pieces.
- To set text in a mineral, put `<m>-on-container` on `<m>-container`. Every one of those pairs clears 9:1. Four raw pairs miss 4.5:1 on `card`: `copper` and `sunset` in light (4.44:1), `kalahari` in light (2.0:1) and `sodalite` in dark (3.7:1). Their token notes spell out the limits.
- Charts use `chart-1`…`chart-5`: tanzanite, cobalt, malachite, gold, terracotta.

### Type

- `sans` is **Noto Sans**, for all body text and UI. It was chosen for its coverage of African languages and diacritics.
- `serif` is **Noto Serif**, for page titles, heroes and display.
- `mono` is **JetBrains Mono**, for code, terminal output, and status labels in uppercase.
- The scale is given as phone / desktop, in px. Serif, with tight negative tracking: `display` 42 / 48, `display-small` 35 / 41, `h1` 35 / 33, `h2` 28 / 24, `h3` 23 / 21. Sans semibold: `h4` 21 / 18, `h5` 17, `h6` 17.
- **Websites draw bigger headings**, so they read outdoors. Put `data-mzizi-headings="site"` on `<html>`, or on the part of a page that is website content, and the headings take the `site-*` sizes, given as phone / tablet and wider: `site-display` 39 / 57, `site-display-small` 35 / 48, `site-h1` 35 / 48, `site-h2` 30 / 36, `site-h3` 27 / 30, `site-h4` 24, `site-h5` 21, `site-h6` 17. Only headings change; body text, captions, controls and spacing stay the same. App screens never take these sizes. In a page that doesn't load Mzizi's stylesheet, use the `site-*` styles and set the second size yourself from 48rem wide.
- Body sizes: `body-large` 18 / 17, `body` 17 / 15, `body-small` 14, `caption` 14 (+0.02em) and `code` 14 (tabular nums). **Nothing readable is smaller than 14px**, and body text has a line height of at least 1.5.
- "Desktop" means a mouse or trackpad on a window at least 64rem wide. Everything else takes the phone sizes, except that the two display sizes already take the desktop value on a tablet.
- Weights: 400 for body text, 500 (`label`) for nav, form labels, table headers and buttons, 600 for headings, and 700 for display.

### Shape

- **Every button, input, switch and horizontal tab list is a pill** (`radius-full`). This is a brand identity decision.
- Other radii come from a 7px unit, giving the ecosystem numbers 5 / 7 / 12 / 14 / 17: `radius-xs` for the smallest marks (legend swatches, kbd keys), `radius-sm` for checkboxes, `radius-md` for inner corners, `radius-lg` for cards, `radius-xl` for dialogs and vertical tabs.
- Media is square by default (`aspect-media`). Use `aspect-media-wide` only for footage that is really 16:9.

### The top of a page

One hero with three looks, set with `look` on `discover-hero` (a list, a home page) and `discover-detail-hero` (one item). An app picks a look for each kind of page and keeps it, so people know where the name is (owner decision, 2027-01-02).

| Look              | What it is                                                                                 | Use it for                                                                 |
| ----------------- | ------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------- |
| `words` (default) | The words on a panel of the app's colour, with the picture after them                      | One thing that people decide on, such as an event, and every console       |
| `side`            | A small picture, a date or an icon, with the words beside it                               | A page that leads to others: a home page, what's on today, a place, a shop |
| `cover`           | The picture first, as wide as the page on a phone, with the words on a sheet over its foot | An app whose every item has a good photo of its own, such as News          |

- **No photo is no problem.** Never draw a stand-in picture. Without one, `words` and `cover` are the words on their panel, and `side` takes a date or an icon tile in `media`.
- **Weather keeps its own hero**, where the sky is the page.
- A picture that never comes leaves a quiet panel of the app's colour. An item that can't be read, or isn't there, says so in the hero itself (`state`), with the way out in `actions`.
- The panel is a 10% tint of `primary` on `card`. Words on it are `foreground` and `muted-foreground`. The one line above the name is `primary` mixed with a fifth of `foreground`, which keeps 4.5:1 in every app's colour.

### Spacing and density

- **The Bundu Order.** Every size you choose is a multiple of 3, a multiple of 7 or a prime number, and page layout uses multiples of 7. If a size is off the Order, take the next number above it. A 1px border stays 1px. The type sizes, spacing, corner radii, page margins and widths, control heights and shadow offsets all follow it. So do the sizes inside the components.
- **Page margins:** `space-page-x` (21px) on a phone, `space-page-x-wide` (28px) on a tablet, `space-page-x-lg` (35px) on a desktop and `space-page-x-xl` (42px) on a wide desktop. Leave `space-section` (49px) between sections.
- **Cards** pad with `space-lg` (24px), or `space-base` (17px) when compact. Leave `space-card-gap` (14px) between cards. Dialogs, sheets and panels pad with `space-container` (28px).
- **Controls:** buttons pad with `space-control-x` (17px). Leave `space-control-between` (9px) between neighbouring controls and `space-label-gap` (7px) from a label to its field.
- For anything without a layer of its own, use the `space-*` scale, from 2px to 133px.
- **Hit areas:** every control can be pressed over at least 45px on touch and 24px on a desktop (`touch-min`). A button drawn smaller than that carries an invisible area around it that makes up the difference.
- **Drawn heights** (touch / desktop): buttons 42 / 36px, small buttons 42 / 33px, text fields and selects 45 / 36px. The large button, 49 / 42px, is only for hero buttons and calls to action. `size-control-xl`, 56 / 49px, is there when a page needs a bigger control; nothing uses it by default. Never draw a desktop control under 28px.

### States and accessibility

- The target is APCA 3.0 AAA, with WCAG minimums the token gate enforces: body text 7:1, non-body text 4.5:1, UI parts 3:1, in both themes.
- **Focus:** on focus-visible, the element's border turns `ring` and a 3px `ring` halo at 50% appears. The ring is ink, so it contrasts with every surface.
- Disabled elements drop to 50% opacity and ignore pointer events. Invalid fields get a `destructive` border with a 20% `destructive` halo.
- Keyboard navigation comes from Radix primitives. Use semantic HTML, and add ARIA only where needed.
- Motion is limited to short colour and transform transitions (~150ms). There is no decorative animation.

## Iconography

- Use **Mzizi's own icons**: soft, rounded glyphs on a 24px grid at 1.75 weight, drawn once in `site-icons.ts` for Astro, React and Rust. In React, import them from `@/lib/icons` under the names Lucide uses (`Bell`, `ChevronDown`), never from `lucide-react`. Lucide answers only for a name Mzizi has not drawn; add the missing glyph to `site-icons.ts` rather than relying on that. Another company's logo is that company's own mark, not an icon to redraw.
- Icons are 17px inside buttons and 12px inside badges, drawn as strokes in `currentColor`.
- Don't use emoji as icons.
- The marks are in the **Logos** (Mzizi) and **Ecosystem** (Bundu, Nyuchi, Mukoko) asset groups, each with a light and a dark version. Use the one that matches the theme, and never redraw or recolour a mark:
  - **Mzizi**: a tree whose roots mirror its crown, drawn in `hematite`, Mzizi's mineral: `#546e7a` on light grounds, `#90a4ae` on dark. Never gold; gold is Nyuchi's.
  - **Bundu**: a copper ring around a root-shaped field.
  - **Nyuchi**: the bee.
  - **Mukoko**: a honeycomb of the seven minerals.

## Components

The previews render the N2 primitives Button, Input, Badge, StatusBadge, Card, Switch, Checkbox and Tabs as static HTML, styled by `components/bundle.css` (classes `.mz-*`). They draw at touch size, and at desktop size with a mouse or trackpad on a wide window; put `data-density="desktop"` on a parent to force the desktop size. The production React components live in the registry and install with `npx shadcn@latest add https://api.mzizi.dev/v1/ui/<name>`, and use the same token names as CSS custom properties.
