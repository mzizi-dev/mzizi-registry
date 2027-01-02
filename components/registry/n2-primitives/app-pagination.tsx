import { Fragment } from "react";

import { withParams } from "@/lib/server-table";

/**
 * Pagination — "Showing 26–50 of 112" and previous/next/page links. Links,
 * not buttons: every page is a URL. Hidden when everything fits on one page.
 *
 * The React build of contract `app/pagination`, beside `app-pagination.astro`
 * (same markup and classes). A server component.
 */
interface PaginationProps {
  /** The current URL; page links keep its other parameters. */
  url: string | URL;
  page: number;
  pageCount: number;
  total: number;
  from: number;
  to: number;
  noun?: string;
}

const link =
  "inline-flex h-control-sm min-w-control-sm items-center justify-center rounded-sm px-3.5 text-body-sm font-medium pointer-coarse:h-touch-min pointer-coarse:min-w-touch-min";

function Pagination({
  url: rawUrl,
  page,
  pageCount,
  total,
  from,
  to,
  noun = "results",
}: PaginationProps) {
  const url = new URL(rawUrl);
  const pages = Array.from({ length: pageCount }, (_, i) => i + 1).filter(
    (p) => p === 1 || p === pageCount || Math.abs(p - page) <= 1,
  );
  return (
    <div
      className="flex flex-col gap-2 sm:flex-row sm:items-center sm:justify-between"
      data-slot="pagination"
    >
      <p
        className="text-caption text-muted-foreground"
        aria-live="polite"
        data-slot="pagination-summary"
      >
        {total === 0
          ? `No ${noun}`
          : `Showing ${from}–${to} of ${total} ${noun}`}
      </p>
      {pageCount > 1 && (
        <nav aria-label="Pagination" data-slot="pagination-nav">
          <ul className="flex flex-wrap items-center gap-2">
            <li>
              {page > 1 ? (
                <a
                  className={`${link} hover:bg-foreground/6`}
                  href={withParams(url, { page: page - 1 })}
                  rel="prev"
                  data-slot="pagination-link"
                >
                  Previous
                </a>
              ) : (
                <span
                  className={`${link} text-muted-foreground`}
                  aria-disabled="true"
                  data-slot="pagination-link"
                >
                  Previous
                </span>
              )}
            </li>
            {pages.map((p, i) => (
              <Fragment key={p}>
                {i > 0 && p - (pages[i - 1] ?? p) > 1 && (
                  <li
                    aria-hidden="true"
                    className="px-2 text-muted-foreground"
                    data-slot="pagination-gap"
                  >
                    …
                  </li>
                )}
                <li>
                  <a
                    className={`${link} ${p === page ? "bg-foreground text-background" : "hover:bg-foreground/6"}`}
                    href={withParams(url, { page: p })}
                    aria-current={p === page ? "page" : undefined}
                    aria-label={`Page ${p}`}
                    data-slot="pagination-link"
                  >
                    {p}
                  </a>
                </li>
              </Fragment>
            ))}
            <li>
              {page < pageCount ? (
                <a
                  className={`${link} hover:bg-foreground/6`}
                  href={withParams(url, { page: page + 1 })}
                  rel="next"
                  data-slot="pagination-link"
                >
                  Next
                </a>
              ) : (
                <span
                  className={`${link} text-muted-foreground`}
                  aria-disabled="true"
                  data-slot="pagination-link"
                >
                  Next
                </span>
              )}
            </li>
          </ul>
        </nav>
      )}
    </div>
  );
}

export { Pagination, type PaginationProps };
