/**
 * What `section-error-boundary` says and who it tells, in one place, so the
 * Astro and React builds say the same thing. An app in another language passes
 * its own words to the component.
 */

import type { IconName } from "./site-icons";
import { log } from "./observability";

/** A part that broke, or a part whose thing isn't there. */
export type SectionErrorState = "failed" | "missing";

export interface SectionErrorReport {
  /** The part that failed, by the name the page gives it. */
  section: string;
  /** What was thrown. It can hold private detail: never show it to the reader. */
  error: unknown;
  where: "browser" | "server";
  /** React's list of the components around the failure. */
  componentStack?: string;
}

type Listener = (report: SectionErrorReport) => void;

/**
 * The listeners stand on `globalThis`: a server build can hold this module more
 * than once, and every copy has to reach the same monitoring.
 */
const KEY = Symbol.for("mzizi.section-error.listeners");
const listeners = (): Set<Listener> => {
  const host = globalThis as { [KEY]?: Set<Listener> };
  return (host[KEY] ??= new Set());
};

/**
 * Hear about every part that fails, from every boundary, the ones inside the
 * shells included. Call it once, where the app starts, and hand each report to
 * the app's monitoring. Returns a function that stops it.
 *
 * ```ts
 * onSectionError(({ section, error }) => tracker.track(toError(error), { componentName: section }))
 * ```
 */
export function onSectionError(listener: Listener): () => void {
  listeners().add(listener);
  return () => {
    listeners().delete(listener);
  };
}

/** What was thrown, as an Error: anything can be thrown, `null` included. */
export const toError = (thrown: unknown): Error =>
  thrown instanceof Error ? thrown : new Error(String(thrown));

/** Write the failure to the log and tell every listener. It never throws. */
export function reportSectionError(report: SectionErrorReport): void {
  log.error(`"${report.section}" failed; the rest of the page is still up`, {
    module: "section-error-boundary",
    data: {
      section: report.section,
      where: report.where,
      ...(report.componentStack && { componentStack: report.componentStack }),
    },
    error: toError(report.error),
  });
  for (const listener of listeners()) {
    try {
      listener(report);
    } catch (error) {
      log.error("A listener for failed sections failed itself", {
        module: "section-error-boundary",
        error: toError(error),
      });
    }
  }
}

/**
 * Something thrown on purpose, for the framework to act on: Next.js's
 * `redirect()` and `notFound()`, and its switch to rendering in the browser. A
 * boundary that kept one would leave the reader on the wrong page.
 */
export function isControlFlow(thrown: unknown): boolean {
  const digest = (thrown as { digest?: unknown } | null | undefined)?.digest;
  return (
    typeof digest === "string" &&
    /^(?:NEXT_|BAILOUT_TO_CLIENT_SIDE_RENDERING|DYNAMIC_SERVER_USAGE)/.test(digest)
  );
}

/** "missing" for an error that carries `status: 404`, and "failed" for the rest. */
export const sectionErrorState = (thrown: unknown): SectionErrorState =>
  (thrown as { status?: unknown } | null | undefined)?.status === 404 ? "missing" : "failed";

export function sectionErrorWords(
  section: string,
  state: SectionErrorState,
  /** How often the reader has asked for it again. */
  tries = 0,
): { icon: IconName; title: string; message: string } {
  if (state === "missing") {
    return {
      icon: "search",
      title: `${section} can't be found`,
      message: "It may have moved, or it may be gone.",
    };
  }
  return {
    icon: "alert-circle",
    title: tries > 0 ? `${section} still can't load` : `${section} couldn't load`,
    message: "The rest of the page still works.",
  };
}

/** What a shell says when the whole page inside it failed: the shell still stands. */
export const PAGE_ERROR = {
  section: "This page",
  message: "The menu still works. You can try again, or go to another page.",
} as const;
