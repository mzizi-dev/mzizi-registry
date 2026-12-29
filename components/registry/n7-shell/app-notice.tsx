/**
 * Notice (React) — one thing a person still has to do, at the top of an app,
 * such as a name missing from their profile: a picture, a title, one line under
 * it, and one link or button. It has no close button: it goes when the thing is
 * done.
 *
 * It is a labelled section, not an alert, so it interrupts nobody on each page.
 *
 * `action` is a link with `href`, or a button that `onAction` hears of. It
 * carries no class: the look is in `styles/pattern/mzizi-shell.css`, which an
 * app loads once.
 *
 * Implements contract `app/notice` beside `app-notice.astro`, with the same
 * markup.
 */
import { Icon } from "@/components/ui/site-icon";
import { safeHref } from "@/lib/markdown-parse";
import type { IconName } from "@/lib/site-icons";

interface NoticeProps {
  title: string;
  /** One line that says what is needed. */
  summary?: string | null;
  icon?: IconName;
  /** The words on the link or button, such as "Add". */
  action?: string;
  /** Names it. Starts with the same words as `action`, and says what for. */
  actionLabel?: string;
  /** Where it goes. Left out, it is a button. */
  href?: string;
  onAction?: () => void;
  /** Not drawn yet. */
  hidden?: boolean;
  /** Its id on the page. */
  id?: string;
}

function Notice({
  title,
  summary,
  icon = "user",
  action,
  actionLabel = `${action}: ${title}`,
  href: address,
  onAction,
  hidden = false,
  id = "notice",
}: NoticeProps) {
  // An address that runs a script is never drawn as a link.
  const href =
    address === undefined ? undefined : (safeHref(address) ?? undefined);
  return (
    <section
      id={id}
      aria-labelledby={`${id}-title`}
      hidden={hidden}
      data-slot="app-notice"
    >
      <span data-slot="notice-icon" aria-hidden="true">
        <Icon name={icon} />
      </span>
      <div data-slot="notice-text">
        <p id={`${id}-title`} data-slot="notice-title">
          {title}
        </p>
        {summary && <p data-slot="notice-summary">{summary}</p>}
      </div>
      {action !== undefined &&
        (href === undefined ? (
          <button
            type="button"
            aria-label={actionLabel}
            disabled={address !== undefined}
            onClick={onAction}
            data-slot="notice-action"
          >
            {action}
          </button>
        ) : (
          <a
            href={href}
            aria-label={actionLabel}
            onClick={onAction}
            data-slot="notice-action"
          >
            {action}
          </a>
        ))}
    </section>
  );
}

export { Notice, type NoticeProps };
