/**
 * RFC 9457 problem details: the one error shape every Bundu and Mukoko
 * server answers with. A problem is JSON with `type`, `title`, `status` and
 * `detail`, sent as `application/problem+json`; extension members (a field
 * name, a retry hint) ride alongside.
 *
 * The same shape as `problem()` in mzizi-roots-server.
 */

export interface Problem {
  /** A URI naming the problem type; `about:blank` when the status says it all. */
  type: string;
  /** Short, human-readable summary of the problem type. */
  title: string;
  status: number;
  /** What went wrong this time, written for the caller to act on. */
  detail?: string;
  /** A URI for this occurrence, when there is one. */
  instance?: string;
  [extension: string]: unknown;
}

export interface ProblemOptions {
  type?: string;
  instance?: string;
  /** Extension members; a member that names a standard field is ignored. */
  extensions?: Record<string, unknown>;
  /** Extra response headers, e.g. `Retry-After` or `WWW-Authenticate`. */
  headers?: HeadersInit;
}

const STANDARD = new Set(["type", "title", "status", "detail", "instance"]);

/** The problem body, without a Response, for logging or for frameworks that build their own. */
export function problemBody(
  status: number,
  title: string,
  detail?: string,
  options: ProblemOptions = {},
): Problem {
  if (!Number.isInteger(status) || status < 400 || status > 599) {
    throw new RangeError(`problem status must be 400-599, got ${status}`);
  }
  const body: Problem = { type: options.type ?? "about:blank", title, status };
  if (detail !== undefined) body.detail = detail;
  if (options.instance !== undefined) body.instance = options.instance;
  for (const [k, v] of Object.entries(options.extensions ?? {})) {
    // defineProperty, so a `__proto__` member is data, never a prototype.
    if (!STANDARD.has(k))
      Object.defineProperty(body, k, {
        value: v,
        enumerable: true,
        writable: true,
        configurable: true,
      });
  }
  return body;
}

/** A `Response` carrying an RFC 9457 problem. */
export function problem(
  status: number,
  title: string,
  detail?: string,
  options: ProblemOptions = {},
): Response {
  const headers = new Headers(options.headers);
  headers.set("content-type", "application/problem+json");
  return new Response(
    JSON.stringify(problemBody(status, title, detail, options)),
    { status, headers },
  );
}
