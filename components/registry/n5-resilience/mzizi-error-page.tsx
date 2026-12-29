/**
 * ErrorPage (React) — the page a person sees when the one they asked for can't
 * be shown: not found, not theirs to open, a fault on the server, a part that
 * is briefly away, or no connection. It says what happened and what to do next
 * in plain words, and gives one or two ways on.
 *
 * It has no script of its own, so a server can render it whole. Send it with
 * the status it names: a page that says "we can't find that" and answers 200 is
 * kept by search engines.
 *
 * It carries no class: the look is in `styles/pattern/mzizi-status.css`, which
 * an app loads once. The registry's older `error-page` is the Tailwind build.
 *
 * Implements contract `app/error-page` beside `mzizi-error-page.astro`, with
 * the same markup.
 */
import type { ReactNode } from "react";

import { Icon } from "@/components/ui/site-icon";
import { ERROR_PAGES, type ErrorPageCode } from "@/lib/mzizi-status-words";

interface ErrorPageProps {
  /** What went wrong. */
  code?: ErrorPageCode;
  /** The heading, in place of the code's own. */
  title?: string;
  /** What to do next, in place of the code's own words. */
  message?: string;
  /** Where "Go to the start page" leads. */
  homeHref?: string;
  homeLabel?: string;
  /** The address to try again: the page's own. With it, trying again is the main button. */
  retryHref?: string;
  retryLabel?: string;
  /** More ways on: a search box, or links to the places people look for most. */
  children?: ReactNode;
}

function ErrorPage({
  code = 404,
  title,
  message,
  homeHref = "/",
  homeLabel = "Go to the start page",
  retryHref,
  retryLabel = "Try again",
  children,
}: ErrorPageProps) {
  const words = ERROR_PAGES[code] ?? ERROR_PAGES[500];
  return (
    <div data-slot="error-page" data-code={code}>
      <span data-slot="error-page-picture">
        <Icon name={words.icon} />
      </span>
      <h1 data-slot="error-page-title">{title ?? words.title}</h1>
      <p data-slot="error-page-message">{message ?? words.message}</p>
      {children}
      <p data-slot="error-page-actions">
        {retryHref && (
          <a href={retryHref} data-slot="error-page-action" data-main="true">
            {retryLabel}
          </a>
        )}
        <a
          href={homeHref}
          data-slot="error-page-action"
          data-main={retryHref ? undefined : "true"}
        >
          {homeLabel}
        </a>
      </p>
      {typeof code === "number" && (
        <p data-slot="error-page-code">Error {code}</p>
      )}
    </div>
  );
}

export { ErrorPage, type ErrorPageProps };
