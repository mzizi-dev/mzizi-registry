/**
 * ActionMenu (React) — a button that opens a short list of things to do: under
 * the button on a desktop, a sheet at the bottom of the screen on a phone. Each
 * is a link (`href`) or a button (`value`, on `data-action`; `onAction` hears of
 * it). Choosing one, Escape or a press outside closes it and gives the focus
 * back.
 *
 * It carries no class: the look is in `styles/pattern/mzizi-workspace.css`,
 * which an app loads once.
 *
 * Implements contract `app/action-menu` beside `mzizi-action-menu.astro`, with
 * the same markup.
 */
import { Icon } from "@/components/ui/site-icon";
import { safeHref } from "@/lib/markdown-parse";
import type { IconName } from "@/lib/site-icons";

interface ActionMenuItem {
  label: string;
  /** A second line, such as why it can't be done now. */
  note?: string;
  icon?: IconName;
  href?: string;
  /** For a button: put on `data-action`, and given to `onAction`. */
  value?: string;
  /** Set on a choice that is on. */
  current?: boolean;
  disabled?: boolean;
  /** "danger" for deleting something. */
  tone?: "default" | "danger";
}

interface ActionMenuProps {
  /** Unique on the page, with no space. Make it from the record's own id, never its title: two rows with one title would open one menu. */
  id: string;
  /** Names the button and the list, such as "Options for Buy seed". */
  label: string;
  items: ActionMenuItem[];
  icon?: IconName;
  /** Drawn on the button beside the picture. `label` starts with the same words. */
  text?: string;
  onAction?: (value: string) => void;
}

function ActionMenu({
  id,
  label,
  items,
  icon = "more",
  text,
  onAction,
}: ActionMenuProps) {
  // With nothing to do there is no menu, and so no button that opens one.
  if (items.length === 0) return null;
  return (
    <span data-slot="mzizi-action-menu">
      <button
        type="button"
        popoverTarget={id}
        aria-label={label}
        data-slot="action-menu-button"
      >
        <Icon name={icon} />
        {text && <span aria-hidden="true">{text}</span>}
      </button>
      <span
        id={id}
        popover="auto"
        role="group"
        aria-label={label}
        data-slot="action-menu-list"
      >
        <span aria-hidden="true" data-slot="action-menu-title">
          {label}
        </span>
        {items.map((item) => {
          const tone = item.tone ?? "default";
          // An address that runs a script is never drawn as a link.
          const href =
            item.href === undefined || item.disabled
              ? null
              : safeHref(item.href);
          const words = (
            <>
              {item.icon && <Icon name={item.icon} />}
              <span data-slot="action-menu-text">
                <span>{item.label}</span>
                {item.note && (
                  <span data-slot="action-menu-note">{item.note}</span>
                )}
              </span>
              {item.current && <Icon name="check" />}
            </>
          );
          return href !== null ? (
            <a
              key={item.value ?? item.href ?? item.label}
              href={href}
              aria-current={item.current ? "true" : undefined}
              data-slot="action-menu-item"
              data-tone={tone}
            >
              {words}
            </a>
          ) : (
            <button
              key={item.value ?? item.href ?? item.label}
              type="button"
              popoverTarget={id}
              popoverTargetAction="hide"
              disabled={item.disabled || item.href !== undefined}
              aria-pressed={item.current}
              data-action={item.value}
              data-slot="action-menu-item"
              data-tone={tone}
              onClick={
                onAction && item.value !== undefined
                  ? () => onAction(item.value!)
                  : undefined
              }
            >
              {words}
            </button>
          );
        })}
      </span>
    </span>
  );
}

export { ActionMenu, type ActionMenuItem, type ActionMenuProps };
