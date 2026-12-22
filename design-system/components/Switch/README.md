An on/off toggle for settings that apply immediately, a 32×18.4px pill.

Hand-written from `components/registry/n2-primitives/switch.tsx` (Radix Switch; `.mz-switch`).

**Props**: `size` = `default | sm (24×14)`, plus Radix `checked`, `onCheckedChange` and `disabled`. The consumer provides the label next to it.

**States**: on → `primary` track, thumb in `background` (in dark, `primary-foreground`). Off → `input` track.

**Hit area**: the switch is drawn small and reaches only a little past its edge, so make the whole row its label and at least 45px tall on touch.
