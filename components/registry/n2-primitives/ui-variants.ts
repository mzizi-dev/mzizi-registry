/**
 * The class recipes behind the primitives, with no React in them, so the
 * React components (`./button.tsx`, …) and the pure Astro app components
 * (`../app/*.astro`) share one source. Each `.tsx` re-exports its recipe,
 * so `import { buttonVariants } from "@bundu/ui/ui/button"` still works.
 */
import { cva } from "class-variance-authority";

/** Skeleton — a loading placeholder on the `muted` token. */
export const skeletonClasses = "animate-pulse rounded-md bg-muted";

/** Alert title and description, as `AlertTitle` / `AlertDescription` render them. */
export const alertTitleClasses = "mb-1 font-medium leading-normal";
export const alertDescriptionClasses =
  "text-body-sm [&_p]:leading-relaxed opacity-90";

export const buttonVariants = cva(
  "hit-area inline-flex items-center justify-center gap-2 font-medium rounded-full transition-all duration-200 ease-soft outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:opacity-50 disabled:cursor-not-allowed",
  {
    variants: {
      variant: {
        primary: "bg-primary text-primary-foreground hover:opacity-90",
        secondary: "bg-foreground text-background hover:opacity-90",
        outline:
          "border border-foreground text-foreground hover:bg-foreground hover:text-background",
        ghost: "text-foreground hover:bg-foreground/6",
        // Danger is never a brand colour: only the destructive tokens,
        // whatever brand overlay is active. The label must say what is
        // destroyed; colour is never the only signal.
        destructive:
          "bg-destructive text-destructive-foreground hover:opacity-90",
        "destructive-outline":
          "border border-destructive text-destructive hover:bg-destructive hover:text-destructive-foreground",
      },
      size: {
        sm: "h-control-sm px-4 text-body-sm",
        md: "h-control px-6 text-body",
        lg: "h-control-lg px-8 text-body-lg",
      },
      fullWidth: {
        true: "w-full",
      },
    },
    defaultVariants: {
      variant: "primary",
      size: "md",
    },
  },
);

export const cardVariants = cva("card", {
  variants: {
    padding: {
      none: "",
      sm: "p-4",
      md: "p-6",
      lg: "p-8",
    },
    hover: {
      true: "card-hover",
    },
  },
  defaultVariants: {
    padding: "md",
  },
});

export const alertVariants = cva(
  "relative w-full rounded-lg border px-4 py-3 text-body-sm",
  {
    variants: {
      variant: {
        default: "bg-card text-card-foreground border-border",
        info: "bg-cobalt-container text-cobalt-on-container border-transparent",
        success:
          "bg-malachite-container text-malachite-on-container border-transparent",
        warning: "bg-gold-container text-gold-on-container border-transparent",
        destructive: "bg-card text-destructive border-destructive/40",
      },
    },
    defaultVariants: {
      variant: "default",
    },
  },
);

export const inputClasses =
  "flex h-field w-full rounded-full border border-border-control bg-input px-4 text-body text-foreground transition-colors placeholder:text-muted-foreground outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:opacity-50 disabled:cursor-not-allowed";

export const labelClasses = "text-body-sm font-medium text-foreground";

/*
 * App density (0.3.0). Consoles and signed-in apps are dense, not
 * marketing-roomy: 36px controls and 14px text on a fine pointer, growing
 * to 48px targets and 16px text on a coarse pointer (touch), so phones keep
 * WCAG-sized targets and iOS never zooms an input. Buttons and fields are
 * pills, as everywhere in Mzizi; a textarea has 17px corners. The app components (`../app/*.astro`)
 * use these; the marketing primitives above are unchanged.
 */
export const appButtonVariants = cva(
  "hit-area inline-flex shrink-0 items-center justify-center gap-2 whitespace-nowrap font-medium rounded-full border border-transparent transition-colors duration-150 outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:opacity-50 disabled:cursor-not-allowed",
  {
    variants: {
      variant: {
        // The shell's accent (AppShell `accent`, a mineral's brand fill)
        // when set, else the theme's primary.
        primary:
          "bg-[var(--app-accent,var(--primary))] text-[var(--app-accent-foreground,var(--primary-foreground))] hover:opacity-90",
        secondary: "bg-foreground text-background hover:opacity-90",
        /* Its own fill and a 3:1 edge, so it reads as a button on a card and on the page (#943). */
        outline:
          "border-border-control bg-secondary text-foreground hover:bg-foreground/20",
        ghost: "text-foreground hover:bg-foreground/6",
        /** The one irreversible action on a page (e.g. "Delete my account"). */
        destructive:
          "bg-destructive text-destructive-foreground hover:opacity-90",
        /** A secondary destructive action in a list or panel (revoke, remove). */
        "destructive-outline":
          "border-destructive bg-secondary text-destructive hover:bg-destructive hover:text-destructive-foreground",
      },
      size: {
        sm: "h-control-sm px-4 text-body-sm",
        md: "h-9 px-5 text-body-sm pointer-coarse:h-12 pointer-coarse:text-body",
        lg: "h-control-lg px-5 text-body pointer-coarse:h-12 pointer-coarse:px-6",
      },
      fullWidth: {
        true: "w-full",
      },
    },
    defaultVariants: {
      variant: "primary",
      size: "md",
    },
  },
);

/** A dense app input or select: 36px, 48px on touch. */
export const appInputClasses =
  "flex h-9 w-full min-w-0 rounded-full border border-border-control bg-input px-3.5 text-body-sm text-foreground transition-colors placeholder:text-muted-foreground outline-none focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/40 disabled:opacity-50 disabled:cursor-not-allowed pointer-coarse:h-12 pointer-coarse:text-body";

/**
 * Badge, to the Mzizi registry's `badge` contract (`badge.tsx` / `badge.rs`
 * in mzizi-dev/mzizi-registry, N2): the same six variants, the same
 * `data-slot` / `data-variant`, and the same classes, so one stylesheet
 * serves the React, Rust and Astro builds. The Astro `app/Badge.astro`
 * uses it. The React `./badge.tsx` keeps its own mineral variants.
 */
export const BADGE_VARIANTS = [
  "default",
  "secondary",
  "destructive",
  "outline",
  "ghost",
  "link",
] as const;
export type BadgeVariant = (typeof BADGE_VARIANTS)[number];

const badgeBase =
  "h-6 gap-2 rounded-md border border-transparent px-3.5 py-0.5 text-xs font-medium transition-all has-data-[icon=inline-end]:pr-3.5 has-data-[icon=inline-start]:pl-3.5 [&>svg]:size-3! inline-flex items-center justify-center w-fit whitespace-nowrap shrink-0 [&>svg]:pointer-events-none focus-visible:border-ring focus-visible:ring-ring/50 focus-visible:ring-[3px] aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 aria-invalid:border-destructive overflow-hidden group/badge";

const badgeVariantClasses: Record<BadgeVariant, string> = {
  default: "bg-primary text-primary-foreground [a]:hover:bg-primary/80",
  secondary: "bg-secondary text-secondary-foreground [a]:hover:bg-secondary/80",
  destructive:
    "bg-destructive/10 [a]:hover:bg-destructive/20 focus-visible:ring-destructive/20 dark:focus-visible:ring-destructive/40 text-destructive dark:bg-destructive/20",
  outline:
    "border-border text-foreground [a]:hover:bg-foreground/6 [a]:hover:text-muted-foreground bg-input/30",
  ghost: "hover:bg-foreground/6 hover:text-muted-foreground ",
  link: "text-primary underline-offset-4 hover:underline",
};

/** The full class string for a registry-contract badge (`badge_variants` in `badge.rs`). */
export function badgeClasses(
  variant: BadgeVariant = "default",
  extra = "",
): string {
  return [badgeBase, badgeVariantClasses[variant], extra]
    .filter(Boolean)
    .join(" ");
}

/**
 * A dense app textarea: the app input's border, fill, type and focus ring,
 * with its height from `rows` above a floor of 80px (96px on touch), so it is
 * never a 36px strip.
 */
export const appTextareaClasses =
  "flex min-h-20 w-full min-w-0 rounded-xl border border-border-control bg-input px-3.5 py-2 text-body-sm text-foreground transition-colors placeholder:text-muted-foreground outline-none focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/40 disabled:opacity-50 disabled:cursor-not-allowed pointer-coarse:min-h-24 pointer-coarse:text-body";

/**
 * Added to `appInputClasses` for a file input: its height follows the
 * file-selector button, which is a muted pill.
 */
export const appFileInputClasses =
  "h-auto py-2 pointer-coarse:h-auto file:me-4 file:rounded-full file:border-0 file:bg-muted file:px-4 file:py-1.5 file:text-body-sm file:font-medium file:text-foreground";

/**
 * A status pill: the badge's shape in a fixed status colour, for a table cell
 * or a list that says a record's state (active, pending, failed). The tones
 * are the mineral container pairs, the same in every brand; `neutral` is
 * muted. A component that renders one declares the minerals in its
 * contract's `theming.statusColours`.
 */
export const STATUS_TONES = [
  "neutral",
  "success",
  "warning",
  "info",
  "accent",
  "premium",
] as const;
export type StatusTone = (typeof STATUS_TONES)[number];

const statusToneBase =
  "inline-flex h-5 w-fit shrink-0 items-center justify-center whitespace-nowrap rounded-md px-3.5 py-0.5 text-xs font-medium";

const statusToneVariantClasses: Record<StatusTone, string> = {
  neutral: "bg-muted text-muted-foreground",
  success: "bg-malachite-container text-malachite-on-container",
  warning: "bg-gold-container text-gold-on-container",
  info: "bg-cobalt-container text-cobalt-on-container",
  accent: "bg-terracotta-container text-terracotta-on-container",
  premium: "bg-tanzanite-container text-tanzanite-on-container",
};

/** The full class string for a status pill of one tone. */
export function statusToneClasses(
  tone: StatusTone = "neutral",
  extra = "",
): string {
  return [statusToneBase, statusToneVariantClasses[tone], extra]
    .filter(Boolean)
    .join(" ");
}

/**
 * FormField's choice controls (app/form-field 1.2): a checkbox, a switch and a
 * radio group, each a native input inside its label, so the whole row is the
 * hit area: 36px on a fine pointer, 48px on touch.
 */
export const appChoiceRowClasses =
  "flex min-h-9 w-fit cursor-pointer items-center gap-2.5 text-body-sm text-foreground has-[:disabled]:cursor-not-allowed has-[:disabled]:opacity-50 pointer-coarse:min-h-12 pointer-coarse:text-body";

/** A native checkbox or radio: 16px (20px on touch), the shell's accent when checked, the `--ring` focus ring. */
export const appCheckClasses =
  "size-4 shrink-0 cursor-pointer accent-[var(--app-accent,var(--primary))] outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed pointer-coarse:size-5";

/**
 * A switch: a native checkbox with role="switch", drawn as a pill track with a
 * round thumb that moves to the end when on. The thumb's position says the
 * state, so colour is never the only cue.
 */
export const appSwitchClasses =
  "relative h-6 w-10 shrink-0 cursor-pointer appearance-none rounded-full border border-border bg-muted transition-colors outline-none before:absolute before:top-0.5 before:start-0.5 before:size-4 before:rounded-full before:bg-muted-foreground before:transition-transform checked:border-transparent checked:bg-[var(--app-accent,var(--primary))] checked:before:translate-x-4 checked:before:bg-[var(--app-accent-foreground,var(--primary-foreground))] rtl:checked:before:-translate-x-4 focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed";

/* The button's Tailwind recipe as it stood before #708. The button itself now sets no class
   (styles/pattern/mzizi-theme.css carries the look); this recipe is kept for the components that
   still style themselves through `buttonVariants` from `@/components/ui/button` (calendar), and
   it leaves with them. Re-exported from button.tsx under the old name. */
export const buttonRecipe = cva(
  "focus-visible:border-ring focus-visible:ring-ring/50 aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 aria-invalid:border-destructive dark:aria-invalid:border-destructive/50 rounded-full border border-transparent bg-clip-padding text-sm font-medium focus-visible:ring-[3px] aria-invalid:ring-[3px] [&_svg:not([class*='size-'])]:size-4 inline-flex items-center justify-center whitespace-nowrap transition-all disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none shrink-0 [&_svg]:shrink-0 outline-none group/button select-none",
  {
    variants: {
      variant: {
        default: "bg-primary text-primary-foreground hover:bg-primary/80",
        outline:
          "border-border-control bg-secondary text-foreground hover:bg-foreground/20 aria-expanded:bg-foreground/20",
        /* A fill and a 3:1 edge: it is told from any layer it lies on, a card in a card included. */
        secondary:
          "border-border-control bg-secondary text-secondary-foreground hover:bg-foreground/20 aria-expanded:bg-secondary aria-expanded:text-secondary-foreground",
        ghost:
          "hover:bg-foreground/6 hover:text-foreground aria-expanded:bg-foreground/6 aria-expanded:text-foreground",
        destructive:
          "bg-destructive/10 hover:bg-destructive/20 focus-visible:ring-destructive/20 dark:focus-visible:ring-destructive/40 dark:bg-destructive/20 text-destructive focus-visible:border-destructive/40 dark:hover:bg-destructive/30",
        link: "text-primary underline-offset-4 hover:underline",
      },
      size: {
        /* DEFAULT = --size-control: 49px touch, 36px desktop */
        default:
          "h-control gap-2 px-5 has-data-[icon=inline-end]:pr-4 has-data-[icon=inline-start]:pl-4",
        /* SM = --size-control-sm: 49px touch, 33px desktop */
        sm: "h-control-sm gap-2 px-4 has-data-[icon=inline-end]:pr-3.5 has-data-[icon=inline-start]:pl-3.5",
        /* LG = --size-control-lg: 48px touch, 40px desktop, wider padding */
        lg: "h-control-lg gap-2 px-6 has-data-[icon=inline-end]:pr-5 has-data-[icon=inline-start]:pl-5",
        /* ICON variants — square touch targets */
        icon: "size-control-icon",
        "icon-sm": "size-control-sm",
      },
    },
    defaultVariants: {
      variant: "default",
      size: "default",
    },
  },
);
