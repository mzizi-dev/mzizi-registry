/**
 * Options for a Sentry SDK, with privacy settled: no personal data, no session
 * recording, and nothing a person typed or is known by in a report. The app
 * gives its own DSN, so no project is named here, and calls `Sentry.init` with
 * what this returns. Nothing is imported from Sentry, so a page carries only the
 * integrations that the app names.
 *
 * ```ts
 * Sentry.init(sentryClient({ dsn, app: "shop", integrations: [browserTracingIntegration()] }));
 * ```
 */

export interface SentrySettings {
  /** The project's address, from the app's own settings. */
  dsn: string;
  /** Which app a report is from, for apps that share a project. */
  app: string;
  /** "production", "preview". */
  environment?: string;
  /** The version that is running. */
  release?: string;
  /** The share of requests that are timed, from 0 to 1 (default 0.1). */
  tracesSampleRate?: number;
  /** Sends the app's own log lines too (default false). What is in them is the app's to keep clean. */
  enableLogs?: boolean;
}

export interface SentryClientSettings<I = unknown> extends SentrySettings {
  /** Instances the app imports by name, so that a bundler leaves the rest out. */
  integrations?: readonly I[];
}

/** The parts of a Sentry event this reads. An SDK's own event fits it. */
export interface SentryEventLike {
  request?: {
    url?: string;
    data?: unknown;
    cookies?: unknown;
    headers?: unknown;
    query_string?: unknown;
    env?: unknown;
  };
  user?: unknown;
  server_name?: string;
  transaction?: string;
  breadcrumbs?: {
    category?: string;
    message?: string;
    data?: Record<string, unknown>;
  }[];
  exception?: {
    values?: { stacktrace?: { frames?: { vars?: unknown }[] } }[];
  };
  contexts?: Record<string, Record<string, unknown> | undefined>;
  spans?: { description?: string; data?: unknown }[];
}

/** An address with no query and no fragment: both can hold a name, a search or a sign-in code. */
function bare(url: string): string {
  return url.replace(/[?#][\s\S]*$/, "");
}

/**
 * The event with what identifies a person taken out: who is signed in, cookies,
 * headers, what a form sent, what was written to the console, the values that
 * variables held, and the query of every address. The error, where it happened
 * and the steps before it stay. So do an error's own words, and what the app
 * adds as tags or extra: keep a person's details out of those.
 */
export function scrubEvent<E extends object>(event: E): E {
  const clean = { ...event } as E & SentryEventLike;
  delete clean.user;
  delete clean.server_name;
  if (clean.request)
    clean.request = clean.request.url ? { url: bare(clean.request.url) } : {};
  if (clean.transaction) clean.transaction = bare(clean.transaction);
  if (clean.breadcrumbs)
    clean.breadcrumbs = clean.breadcrumbs.map(({ data, ...crumb }) => {
      if (crumb.category === "console") delete crumb.message;
      if (!data) return crumb;
      const kept: Record<string, unknown> = {};
      // What a request or a move between pages was. Console arguments and bodies go.
      for (const key of ["method", "status_code", "url", "from", "to"]) {
        const value = data[key];
        if (value !== undefined)
          kept[key] = typeof value === "string" ? bare(value) : value;
      }
      return { ...crumb, data: kept };
    });
  if (clean.exception?.values)
    clean.exception = {
      ...clean.exception,
      values: clean.exception.values.map((value) =>
        value.stacktrace?.frames
          ? {
              ...value,
              stacktrace: {
                ...value.stacktrace,
                frames: value.stacktrace.frames.map(
                  ({ vars: _, ...frame }) => frame,
                ),
              },
            }
          : value,
      ),
    };
  if (clean.contexts?.trace) {
    const { data: _, ...trace } = clean.contexts.trace;
    clean.contexts = { ...clean.contexts, trace };
  }
  if (clean.spans)
    clean.spans = clean.spans.map(({ data: _, ...span }) =>
      span.description
        ? { ...span, description: bare(span.description) }
        : span,
    );
  return clean;
}

function shared(settings: SentrySettings) {
  const { dsn, app, environment, release, enableLogs = false } = settings;
  const { tracesSampleRate = 0.1 } = settings;
  let address: URL;
  try {
    address = new URL(dsn);
  } catch {
    throw new TypeError("server-sentry: `dsn` is not an address");
  }
  // The old kind of DSN had a secret after the key. A browser would show it to everyone.
  if (
    address.protocol !== "https:" ||
    !address.username ||
    address.password ||
    !/\/\d+$/.test(address.pathname)
  )
    throw new TypeError(
      "server-sentry: `dsn` must be https://KEY@HOST/PROJECT, with no secret",
    );
  if (!app) throw new TypeError("server-sentry: `app` is missing");
  if (!(tracesSampleRate >= 0 && tracesSampleRate <= 1))
    throw new RangeError("server-sentry: `tracesSampleRate` is from 0 to 1");
  return {
    dsn,
    ...(environment ? { environment } : {}),
    ...(release ? { release } : {}),
    sendDefaultPii: false as const,
    enableLogs,
    tracesSampleRate,
    initialScope: { tags: { app } },
    beforeSend: scrubEvent,
    beforeSendTransaction: scrubEvent,
  };
}

/** For a browser. There is no session recording, unless the app passes that integration itself. */
export function sentryClient<I = unknown>(settings: SentryClientSettings<I>) {
  return {
    ...shared(settings),
    integrations: [...(settings.integrations ?? [])],
  };
}

/** For a server: the SDK's own integrations stay as they are. */
export function sentryServer(settings: SentrySettings) {
  return shared(settings);
}
