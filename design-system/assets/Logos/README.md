The Mzizi mark is a tree whose roots mirror its crown: one trunk, branches above and roots below, drawn as open strokes. It shows Mzizi as the root system beneath every product in the ecosystem. It is drawn in **hematite**, Mzizi's ecosystem mineral (the foundation, the substrate). Gold belongs to Nyuchi; the mark is never gold.

- `mzizi-mark-light.svg` / `.png`: strokes in `#546e7a` (hematite's light value), for light grounds (`background`, `card`). 5.1:1 on `#faf9f5`.
- `mzizi-mark-dark.svg` / `.png`: strokes in `#90a4ae` (hematite's dark value), for dark grounds. 7.1:1 on `#141414`.
- `mzizi-badge.svg` / `.png`: the icon. The mark in a lighter, heavier cut (fewer strokes, so it holds at 16px) in `#eceff1` on a hematite disc. Use it for app icons, favicons, avatars and share cards; it works on either theme.
- The mark is a 512-unit square: a 14-unit trunk and strokes, with butt caps and round joins; the right half is the left half mirrored.
- The master is `public/brand/mzizi-mark.svg` in mzizi-dev/mzizi-site, which switches colour with the theme. The registry files are generated from it with a fixed colour per theme, and install with `npx shadcn@latest add https://api.mzizi.dev/v1/ui/mzizi-mark-light` (or `-dark`).
- Pick the version that matches the theme. Never recolour, redraw or rotate the mark, and never add or remove a branch.
- Keep clear space of at least a tenth of the mark's width around it.
- Pair it with the wordmark Mzizi, with an initial capital: Noto Serif bold for display, Noto Sans otherwise.
