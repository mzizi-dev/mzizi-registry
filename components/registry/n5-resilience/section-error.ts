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
type RetryListener = (section: string) => void;

/**
 * The listeners stand on `globalThis`: a server build can hold this module more
 * than once, and every copy has to reach the same monitoring.
 */
const KEY = Symbol.for("mzizi.section-error.listeners");
const RETRY_KEY = Symbol.for("mzizi.section-error.retry-listeners");
function listenersAt<L>(key: symbol): Set<L> {
  const host = globalThis as unknown as Record<symbol, Set<L> | undefined>;
  return (host[key] ??= new Set());
}
function listen<L>(key: symbol, listener: L): () => void {
  listenersAt<L>(key).add(listener);
  return () => {
    listenersAt<L>(key).delete(listener);
  };
}
function tell<L>(key: symbol, call: (listener: L) => void): void {
  for (const listener of listenersAt<L>(key)) {
    try {
      call(listener);
    } catch (error) {
      log.error("A listener for failed sections failed itself", {
        module: "section-error-boundary",
        error: toError(error),
      });
    }
  }
}

/**
 * Hear about every part that fails, from every boundary, the ones inside the
 * shells included. Call it once, where the app starts, and hand each report to
 * the app's monitoring. Returns a function that stops it.
 *
 * ```ts
 * onSectionError(({ section, error }) => tracker.track(toError(error), { componentName: section }))
 * ```
 */
export const onSectionError = (listener: Listener): (() => void) => listen(KEY, listener);

/**
 * Runs when a reader tries a part again, before it is drawn. Ask for the page's
 * data again here. In Next.js that is `router.refresh()`: what a server
 * component threw stays thrown until the server is asked again.
 */
export const onSectionRetry = (listener: RetryListener): (() => void) => listen(RETRY_KEY, listener);

/** Tell every `onSectionRetry` listener. True when there was one. */
export function retrySection(section: string): boolean {
  tell<RetryListener>(RETRY_KEY, (listener) => listener(section));
  return listenersAt(RETRY_KEY).size > 0;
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
  tell<Listener>(KEY, (listener) => listener(report));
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

interface Drawing {
  scripts: string[];
  done: Promise<void>;
}
const DRAWINGS = new WeakMap<object, Drawing[]>();

/**
 * Astro sends each of its own scripts once in a page. When a boundary fails, the
 * scripts that a working part inside it had already drawn go with it, and the
 * same script further down the page is never sent. So each boundary says here
 * when it starts and what it drew, and one that fails sends again what the ones
 * inside it did. Those started after it, so none waits for one that waits for it.
 */
export function startDrawing(request: object): {
  /** Call it once, whichever way the part ended. */
  end: (html: string) => void;
  /** The scripts that were lost with this part. */
  lost: () => Promise<string>;
} {
  const all = DRAWINGS.get(request) ?? [];
  DRAWINGS.set(request, all);
  const at = all.length;
  let finish = () => {};
  const own: Drawing = { scripts: [], done: new Promise((resolve) => (finish = resolve)) };
  all.push(own);
  return {
    end(html) {
      own.scripts = astroScripts(html);
      finish();
    },
    async lost() {
      const inside = all.slice(at + 1);
      await Promise.all(inside.map((drawing) => drawing.done));
      return inside.flatMap((drawing) => drawing.scripts).join("");
    },
  };
}

/** The scripts in a part that Astro wrote, and the one style its islands need. */
function astroScripts(html: string): string[] {
  const found: string[] = [];
  for (const tag of ["style", "script"]) {
    for (let from = html.indexOf(`<${tag}`); from >= 0; from = html.indexOf(`<${tag}`, from + 1)) {
      const end = html.indexOf(`</${tag}>`, from);
      if (end < 0) break;
      const element = html.slice(from, end + tag.length + 3);
      if (tag === "style" ? element.startsWith("<style>astro-island") : /^<script type="module"|astro|ServerIsland/i.test(element))
        found.push(element);
    }
  }
  return found;
}

/**
 * Where trying again leads: the page's own address. One slash at the start, since
 * two would make it the address of another site. A server island is asked for
 * by itself, so there it is the page that asked.
 */
export function retryAddress(url: URL, referer: string | null): string {
  let page = url;
  if (url.pathname.includes("/_server-islands/")) {
    page = new URL("/", url);
    if (referer && URL.canParse(referer) && new URL(referer).origin === url.origin) page = new URL(referer);
  }
  return page.pathname.replace(/^\/+/, "/") + page.search;
}
