import { Icon, type IconName } from "@/components/ui/site-icon";

/**
 * ToolbarMenu (React) — a button in a Toolbar that opens a short list of
 * choices, each a link (a date range: "Last 24 hours", "Last 7 days", …). The
 * current choice is the button's text and is marked aria-current. A <details>
 * disclosure of links, so it needs no script. Implements contract
 * `app/toolbar-menu` beside `app-toolbar-menu.astro`, with the same markup.
 */
interface ToolbarChoice {
  label: string;
  href: string | URL;
  current?: boolean;
}

interface ToolbarMenuProps {
  /** What is being chosen, for screen readers ("Date range"). */
  label: string;
  choices: ToolbarChoice[];
  icon?: IconName;
}

function ToolbarMenu({ label, choices, icon }: ToolbarMenuProps) {
  // With nothing to choose there is no menu.
  if (choices.length === 0) return null;
  const current = choices.find((c) => c.current) ?? choices[0];
  return (
    <details className="relative" data-slot="toolbar-menu">
      <summary className="inline-flex h-control-sm cursor-pointer list-none items-center gap-2 rounded-sm px-3.5 text-body-sm font-medium outline-none hover:bg-foreground/6 focus-visible:ring-2 focus-visible:ring-ring pointer-coarse:h-touch-min [&::-webkit-details-marker]:hidden">
        {icon && (
          <Icon
            name={icon}
            className="h-4 w-4 shrink-0 text-muted-foreground"
          />
        )}
        <span className="sr-only">{label}: </span>
        <span>{current?.label}</span>
        <Icon
          name="chevron-down"
          className="h-3.5 w-3.5 shrink-0 text-muted-foreground"
        />
      </summary>
      <ul
        role="list"
        aria-label={label}
        className="absolute right-0 z-40 mt-1 grid min-w-44 gap-2 rounded-md border border-border bg-popover p-1 text-popover-foreground shadow-lg"
      >
        {choices.map((c, i) => (
          <li key={`${i}-${c.label}`}>
            <a
              href={String(c.href)}
              aria-current={c.current ? "true" : undefined}
              className="flex min-h-control-sm items-center justify-between gap-3 rounded-sm px-3.5 text-body-sm hover:bg-foreground/10 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring aria-[current=true]:font-medium pointer-coarse:min-h-touch-min"
            >
              {c.label}
              {c.current && <Icon name="check" className="h-4 w-4 shrink-0" />}
            </a>
          </li>
        ))}
      </ul>
    </details>
  );
}

export { ToolbarMenu, type ToolbarChoice, type ToolbarMenuProps };
