/**
 * PluginItem (React) — one plugin, or any outside service an app can use: what
 * it is, whether it is connected, and the one thing to do about it (connect,
 * sign in again, disconnect). Its state is always a picture and words, never a
 * colour alone. What is not given is not drawn, so a list of what can be used,
 * with nothing to connect, leaves out `state` and `action`.
 *
 * `action` draws a button that `onAction` hears of, or a link with
 * `actionHref`. `mark` is the plugin's own brand mark, in place of the icon, and
 * `control` a menu or a switch.
 *
 * It carries no class: the look is in `styles/pattern/mzizi-workspace.css`,
 * which an app loads once.
 *
 * Implements contract `app/plugin-item` beside `mzizi-plugin-item.astro`, with
 * the same markup.
 */
import type { ReactNode } from "react";

import { Icon } from "@/components/ui/site-icon";
import { safeHref } from "@/lib/markdown-parse";
import { PLUGIN_STATES, type PluginState } from "@/lib/mzizi-plugin-state";
import type { IconName } from "@/lib/site-icons";

interface PluginItemProps {
  name: string;
  /** What it is for, in a few words. */
  summary?: string | null;
  /** Leave it out when there is nothing to connect. */
  state?: PluginState;
  /** The state in words, in the reader's language. */
  stateLabel?: string;
  /** Short words after the state, such as who is signed in or "Needs Mukoko sign-in". */
  note?: string | null;
  icon?: IconName;
  /** The plugin's own page. */
  href?: string;
  /** The words on the button, such as "Connect". */
  action?: string;
  /** Names the button. Starts with the same words as `action`, and says which plugin. */
  actionLabel?: string;
  /** Where the button goes, such as a sign-in page. It is then a link. */
  actionHref?: string;
  onAction?: () => void;
  /** The app's own id for it, on `data-plugin`. */
  plugin?: string;
  mark?: ReactNode;
  control?: ReactNode;
}

// An address that runs a script is never drawn as a link.
const safe = (address?: string) =>
  address === undefined ? undefined : (safeHref(address) ?? undefined);

function PluginItem({
  name,
  summary,
  state,
  stateLabel,
  note,
  icon = "plug",
  href: address,
  action,
  actionLabel = `${action}: ${name}`,
  actionHref: actionAddress,
  onAction,
  plugin,
  mark,
  control,
}: PluginItemProps) {
  const href = safe(address);
  const actionHref = safe(actionAddress);
  const text = (
    <>
      <span data-slot="plugin-name">{name}</span>
      {summary && <span data-slot="plugin-summary">{summary}</span>}
      {(state || note) && (
        <span data-slot="plugin-about">
          {state && (
            <span data-slot="plugin-state">
              <Icon name={PLUGIN_STATES[state].icon} />
              <span>{stateLabel ?? PLUGIN_STATES[state].label}</span>
            </span>
          )}
          {note && <span data-slot="plugin-note">{note}</span>}
        </span>
      )}
    </>
  );
  return (
    <div data-slot="mzizi-plugin-item" data-state={state} data-plugin={plugin}>
      <span data-slot="plugin-mark" aria-hidden="true">
        {mark ?? <Icon name={icon} />}
      </span>
      {href === undefined ? (
        <div data-slot="plugin-text">{text}</div>
      ) : (
        <a href={href} data-slot="plugin-text">
          {text}
        </a>
      )}
      {action !== undefined &&
        (actionHref === undefined ? (
          <button
            type="button"
            aria-label={actionLabel}
            disabled={actionAddress !== undefined}
            onClick={onAction}
            data-slot="plugin-action"
          >
            {action}
          </button>
        ) : (
          <a
            href={actionHref}
            aria-label={actionLabel}
            onClick={onAction}
            data-slot="plugin-action"
          >
            {action}
          </a>
        ))}
      {control !== undefined && control !== null && control !== false && (
        <div data-slot="plugin-control">{control}</div>
      )}
    </div>
  );
}

export { PluginItem, type PluginItemProps };
