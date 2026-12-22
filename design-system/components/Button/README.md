The primary action control, always a pill: 42px tall on touch, 36px on a desktop.

Hand-written from `components/registry/n2-primitives/button.tsx` and `styles/pattern/mzizi-theme.css`; the preview is a static rendition in `bundle.css` (`.mz-btn`).

**Use** for any action. One `default` (primary ink) button per view; `secondary` or `outline` for the rest; `ghost` in toolbars and dense rows; `link` inline in prose; `destructive` only for irreversible actions (it is a 10% destructive tint with destructive text, never a solid red block). `brand-accent` fills are for per-brand CTAs only.

**Props** (React source): `variant` = `default | outline | secondary | ghost | destructive | link`; `size` as below; `asChild` to render a link through Radix Slot. Icons: add `data-icon="inline-start|inline-end"` to tighten the padding on that side.

| `size`    | Touch | Desktop | Side padding | Icon gap |
| --------- | ----- | ------- | ------------ | -------- |
| `default` | 42px  | 36px    | 17px         | 9px      |
| `sm`      | 42px  | 33px    | 12px         | 7px      |
| `lg`      | 49px  | 42px    | 17px         | 9px      |
| `icon`    | 42×42 | 36×36   | none         | none     |
| `icon-sm` | 42×42 | 33×33   | none         | none     |

## Rules

- Radius is always `radius-full`. Never square a button.
- `lg` is only for hero buttons and calls to action, such as the main button on a landing page. Everywhere else use `default`.
- The hit area never drops below `touch-min`: 45px on touch, 24px on a desktop. On touch the button is drawn at 42px and an invisible area around it makes up the rest, so never clip it with `overflow: hidden`.
- Leave 9px (`space-control-between`) between neighbouring buttons.
- Icons come from Mzizi's own set (`@/lib/icons`), 16px, with a text label or an `aria-label`.
- Focus: `ring` border plus a 3px `ring` halo at 50%.
- Disabled: 50% opacity, no pointer events.
