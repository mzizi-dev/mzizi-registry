import type { ReactNode } from "react";

import { StateMessage } from "@/components/ui/app-state-message";
import {
  insteadOf,
  type InsteadWords,
  type SectionErrorState,
} from "@/lib/section-error";
import { cn } from "@/lib/ui-utils";
import { appButtonVariants, cardVariants } from "@/lib/ui-variants";

/**
 * DetailPanel — one record as a description list, with an optional
 * read-only "full record" disclosure and an actions slot. Used for a
 * selected row beside a DataTable, and for single-record sections.
 *
 * The React build of contract `app/detail-panel`, beside
 * `app-detail-panel.astro` (same markup and classes; the card uses the
 * shared `cardVariants` recipe). A server component.
 *
 * 1.1: with nothing known (`emptyTitle`, `emptyMessage`), while the record is on
 * its way (`loading`) and when it didn't come (`state`, `label`, `retryHref`), the
 * card keeps its title and says so in place of the list. `words` holds the few
 * words that are not the app's data, for another language.
 */
interface DetailItem {
  label: string;
  value: string | null | undefined;
  mono?: boolean;
}

/** The few words that are not the app's data. */
interface DetailPanelWords extends InsteadWords {
  /** Said for an item with no value. */
  notSet?: string;
  /** The name of the disclosure of the whole record. */
  record?: string;
}

interface DetailPanelProps {
  title: string;
  /** Heading level inside the page (default h2). */
  level?: 2 | 3;
  description?: string;
  items: DetailItem[];
  /** Shown as formatted JSON under a "Full record" disclosure. */
  record?: unknown;
  id?: string;
  /** It is on its way: lines stand in for it. */
  loading?: boolean;
  /** The request went wrong, or there is no such thing. */
  state?: SectionErrorState;
  /** What it is called in "<label> couldn't load". */
  label?: string;
  /** Where the link to try again leads: the page's own path. With none there is no link. */
  retryHref?: string;
  /** Said where nothing is known (default "No details yet"). */
  emptyTitle?: string;
  /** A line under that: what to do next. */
  emptyMessage?: string;
  /** The few words that are not the app's data, for another language. */
  words?: DetailPanelWords;
  children?: ReactNode;
  actions?: ReactNode;
}

function DetailPanel({
  title,
  level = 2,
  description,
  items,
  record,
  id,
  children,
  actions,
  words = {},
  label = title,
  emptyTitle = "No details yet",
  ...about
}: DetailPanelProps) {
  const instead = insteadOf(
    { ...about, label, emptyTitle },
    words,
    items.length === 0 && record === undefined && !children,
  );
  const Heading = level === 2 ? "h2" : "h3";
  const headingId = `${id ?? "detail"}-title`;
  const hasActions =
    actions !== undefined && actions !== null && actions !== false;
  return (
    <section
      aria-labelledby={headingId}
      id={id}
      className="@container"
      data-slot="detail-panel"
    >
      <div
        className={cn(
          cardVariants({ padding: "none" }),
          "overflow-hidden rounded-md",
        )}
        data-slot="card"
      >
        <div className="flex flex-col gap-control-between border-b border-border px-4 py-3">
          <Heading id={headingId} className="text-h6 font-semibold">
            {title}
          </Heading>
          {description && (
            <p className="text-body-sm text-muted-foreground">{description}</p>
          )}
        </div>
        {instead ? (
          <div className="px-4 py-3">
            <StateMessage
              kind={instead.kind}
              title={instead.title}
              message={instead.message}
              level={level === 2 ? 3 : 4}
              look="plain"
            >
              {instead.retry && (
                <a
                  href={instead.retry.href}
                  className={appButtonVariants({ variant: "outline", size: "sm" })}
                >
                  {instead.retry.text}
                </a>
              )}
            </StateMessage>
          </div>
        ) : items.length > 0 && (
          <dl className="divide-y divide-border">
            {items.map((item, i) => (
              <div
                key={i}
                className="grid gap-control-between px-4 py-2.5 @lg:grid-cols-[11rem_minmax(0,1fr)] @lg:gap-6"
              >
                <dt className="text-body-sm font-medium text-muted-foreground">
                  {item.label}
                </dt>
                <dd
                  className={
                    item.mono ? "font-mono text-caption" : "text-body-sm"
                  }
                >
                  {item.value ? (
                    item.value
                  ) : (
                    <span className="text-muted-foreground">
                      {words.notSet ?? "Not set"}
                    </span>
                  )}
                </dd>
              </div>
            ))}
          </dl>
        )}
        {children}
        {record !== undefined && (
          <details className="border-t border-border px-4 py-2">
            <summary className="min-h-control-sm cursor-pointer py-1.5 text-body-sm font-medium pointer-coarse:min-h-touch-min">
              {words.record ?? "Full record"}
            </summary>
            <pre
              role="region"
              aria-label={words.record ?? "Full record"}
              tabIndex={0}
              className="mt-3 max-h-[32.0625rem] overflow-auto rounded-md bg-muted p-container-dense font-mono text-body-sm whitespace-pre-wrap break-all"
            >
              {JSON.stringify(record, null, 2)}
            </pre>
          </details>
        )}
        {hasActions && (
          <div className="flex flex-wrap gap-control-between border-t border-border px-4 py-3">
            {actions}
          </div>
        )}
      </div>
    </section>
  );
}

export { DetailPanel, type DetailItem, type DetailPanelProps, type DetailPanelWords };
