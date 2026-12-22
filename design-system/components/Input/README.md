A single-line text field, a pill to match the buttons: 45px tall on touch, 36px on a desktop.

Hand-written from `components/registry/n2-primitives/input.tsx` (`.mz-input` in `bundle.css`).

**Use** with a `label` above it (weight 500, 14px). The consumer provides the label, `placeholder`, `type` and value; errors set `aria-invalid="true"`, which turns the border and halo `destructive`.

## Rules

- Height is `size-field`, radius `radius-full`, side padding 17px.
- A field has no invisible tap area around it, so on touch it is drawn at the full 45px, a little taller than a button.
- Leave 7px (`space-label-gap`) between the label and the field.
- Fill is `input` at 30% with a 1px `input` border; placeholder in `muted-foreground`.
- Text is 17px on a phone (which also stops iOS zoom) and 14px from 768px up.
- Focus: `ring` border plus a 3px `ring` halo at 50%.
