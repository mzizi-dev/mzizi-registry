/**
 * Telling an account site who is signed in to this app, so that somebody who
 * opens their account from it does not sign in a second time.
 *
 * 1. The account site sends the browser to this app's `/auth/account` with a
 *    `state` and a PKCE `code_challenge` (RFC 7636).
 * 2. If somebody is signed in here, the browser goes back with a code: their
 *    current access token, sealed with this app's own secret, for one minute and
 *    for that challenge.
 * 3. The account site sends the code back here itself, with the verifier only it
 *    has, and gets the token.
 *
 * So no address holds a token anybody can read, a code somebody finds is no use
 * without the verifier, and a browser is sent to no site that is not on the
 * app's list. The refresh token never leaves the app: this file has no place for
 * one.
 *
 * The account site has four things to do, or this is not safe:
 *
 * - It keeps the verifier and the `state` with the browser that asked, and
 *   refuses an answer whose `state` is not that browser's. Otherwise somebody
 *   could be signed in to an account that is not theirs.
 * - It refuses an answer whose `iss` is not the app it asked (RFC 9207).
 *   Otherwise one app that was broken into could collect sign-ins from others.
 * - Its callback answers with a redirect and `no-referrer`, loads nothing, and
 *   keeps its query out of logs: anybody can make a challenge of their own, and
 *   then has the verifier for the code it brings.
 * - It asks for the token on a server, never in a browser.
 *
 * Nothing here knows who signs people in: the app says who it is. The Rust core
 * has the same rules for an app with a Rust server
 * (`mzizi_core::account::handover`), and both are held to
 * `handover.cases.json`. Web Crypto only, so it runs in Node 20+, Cloudflare
 * Workers, Deno and Bun.
 */
import { createSealer, pkceChallenge } from "./server-seal.js";

/** Where the account site asks: the browser with GET, the site with POST. */
export const ACCOUNT_PATH = "/auth/account";
/** Where the browser goes back to on the account site. */
export const ACCOUNT_CALLBACK = "/auth/callback/app";
/**
 * What a code is sealed for: this, and this app. So it opens as nothing else,
 * and in no other app, even where two share a secret.
 */
export const codePurpose = (app: string): string =>
  `mzizi/account-handover/v1/${app}`;
/** How long a code lasts. */
export const CODE_SECONDS = 60;
/** A code holds an access token, so it is long. Much longer than this is not one. */
export const MAX_CODE = 6000;

const MAX_BODY = 8 * 1024;
/** An https origin, as a browser writes one. */
const ORIGIN = /^https:\/\/[a-z0-9-]+(?:\.[a-z0-9-]+)*(?::[0-9]{1,5})?$/;
/** 32 bytes as base64url, which is what a SHA-256 challenge is. */
const CHALLENGE = /^[A-Za-z0-9_-]{43}$/;
const STATE = /^[A-Za-z0-9_-]{16,128}$/;
const VERIFIER = /^[A-Za-z0-9_-]{43,128}$/;

/** What the account site asks. */
export interface Ask {
  site: string;
  state: string;
  challenge: string;
}

/** Who is signed in to this app, as the app knows them. */
export interface SignedIn {
  accessToken: string;
  user: {
    id: string;
    email: string;
    firstName?: string | null;
    lastName?: string | null;
  };
  /**
   * The `Set-Cookie` values of a session that was renewed to answer this. An app
   * that renews one here and does not pass them signs its person out.
   */
  setCookie?: readonly string[];
}

/** What the account site gets, in the names an OAuth answer has. */
export interface HandoverAnswer {
  access_token: string;
  user: {
    id: string;
    email: string;
    first_name: string | null;
    last_name: string | null;
  };
}

/** What a code holds. */
export interface Grant {
  challenge: string;
  /** Seconds since 1970. */
  exp: number;
  answer: HandoverAnswer;
}

/** Whether this is an https origin, with nothing after the host. */
export const isOrigin = (text: string): boolean => ORIGIN.test(text);

/** What the account site asks, or null for anything it would not send. */
export function readAsk(
  params: URLSearchParams,
  sites: readonly string[],
): Ask | null {
  const site = params.get("site") ?? "";
  const state = params.get("state") ?? "";
  const challenge = params.get("code_challenge") ?? "";
  const good =
    sites.includes(site) &&
    isOrigin(site) &&
    STATE.test(state) &&
    CHALLENGE.test(challenge);
  return good ? { site, state, challenge } : null;
}

/**
 * Back to the account site: with a code, or without one when nobody is signed
 * in. `app` is this app's own origin, which the site checks as `iss`.
 */
export function backTo(ask: Ask, app: string, code: string | null): string {
  // An origin and base64url, so nothing needs escaping.
  const given = code ? `&code=${code}` : "";
  return `${ask.site}${ACCOUNT_CALLBACK}?state=${ask.state}&iss=${app}${given}`;
}

/** What to seal for this ask. `now` is in milliseconds. */
export function grantFor(ask: Ask, who: SignedIn, now: number): Grant {
  return {
    challenge: ask.challenge,
    exp: Math.floor(now / 1000) + CODE_SECONDS,
    answer: {
      access_token: who.accessToken,
      user: {
        id: who.user.id,
        email: who.user.email,
        first_name: who.user.firstName || null,
        last_name: who.user.lastName || null,
      },
    },
  };
}

/** Whether this can be a verifier. Checked before anything is opened. */
export const isVerifier = (text: unknown): text is string =>
  typeof text === "string" && VERIFIER.test(text);

/**
 * The answer, for whoever has the verifier while the code lasts. `verifierHash`
 * is the SHA-256 hash, as base64url, of the verifier that came with the code,
 * made here and never taken from the request. Both are hashes, so comparing them
 * tells nobody anything about the verifier.
 */
export function redeem(
  grant: Grant,
  verifierHash: string,
  now: number,
): HandoverAnswer | null {
  const mine = CHALLENGE.test(verifierHash) && grant.challenge === verifierHash;
  return mine && grant.exp * 1000 > now ? grant.answer : null;
}

/** What an app passes. */
export interface HandoverOptions {
  /** This app's own https origin, as the account site's list has it. */
  app: string;
  /**
   * The account sites a browser may be sent back to, each an https origin with
   * no path. List only sites that may hold a person's sign-in.
   */
  sites: readonly string[];
  /** The app's own secret, 32 characters or more. Read on each request. */
  secret: () => string | undefined;
  /**
   * Who is signed in to this app, or null. Their token needs a few minutes left,
   * or the account site has to come straight back for the next one.
   */
  whoIsSignedIn: (request: Request) => Promise<SignedIn | null>;
  /**
   * Told when nobody could be named. It gets what was thrown, so log no more of
   * it than your own code lets an error say about a person.
   */
  onError?: (error: unknown) => void;
  /** The time in milliseconds, for tests. */
  now?: () => number;
}

const NO_STORE = { "cache-control": "no-store" };
const refuse = (error: string, status: number) =>
  Response.json({ error }, { status, headers: NO_STORE });

/** The body as text, or null where it is longer than a code can be. */
async function shortBody(request: Request): Promise<string | null> {
  const reader = request.body?.getReader();
  if (!reader) return null;
  const decoder = new TextDecoder();
  let text = "";
  for (let size = 0; ;) {
    const { done, value } = await reader.read();
    if (done) return text + decoder.decode();
    size += value.length;
    if (size > MAX_BODY) {
      await reader.cancel();
      return null;
    }
    text += decoder.decode(value, { stream: true });
  }
}

/** The two answers of `/auth/account`, for any server that speaks `Request` and `Response`. */
export function accountHandover({
  app,
  sites,
  secret,
  whoIsSignedIn,
  onError,
  now = Date.now,
}: HandoverOptions): {
  GET: (request: Request) => Promise<Response>;
  POST: (request: Request) => Promise<Response>;
} {
  for (const origin of [app, ...sites]) {
    if (!isOrigin(origin)) {
      throw new Error(`accountHandover: not an https origin: ${origin}`);
    }
  }
  const purpose = codePurpose(app);

  /** The person's browser, on its way: back with a code, or without one. */
  const GET = async (request: Request) => {
    const ask = readAsk(new URL(request.url).searchParams, sites);
    if (!ask) {
      return new Response("Bad request", { status: 400, headers: NO_STORE });
    }
    const headers = new Headers({
      ...NO_STORE,
      "referrer-policy": "no-referrer",
    });
    let code: string | null = null;
    try {
      const who = await whoIsSignedIn(request);
      for (const cookie of who?.setCookie ?? []) {
        headers.append("set-cookie", cookie);
      }
      if (who) {
        const sealed = await createSealer(secret() ?? "").seal(
          purpose,
          grantFor(ask, who, now()),
        );
        if (sealed.length > MAX_CODE) throw new Error("the code is too long");
        code = sealed;
      }
    } catch (error) {
      // They sign in on the account site instead.
      onError?.(error);
    }
    headers.set("location", backTo(ask, app, code));
    return new Response(null, { status: 302, headers });
  };

  /** The account site itself, with the code and its verifier. */
  const POST = async (request: Request) => {
    let body: { code?: unknown; code_verifier?: unknown } | null = null;
    try {
      body = JSON.parse((await shortBody(request)) ?? "null");
    } catch {
      // Cut off, or not JSON: not a code.
    }
    const { code, code_verifier: verifier } = body ?? {};
    let sealer;
    try {
      sealer = createSealer(secret() ?? "");
    } catch {
      return refuse("not_configured", 503);
    }
    if (typeof code !== "string" || code.length > MAX_CODE) {
      return refuse("invalid_grant", 400);
    }
    if (!isVerifier(verifier)) return refuse("invalid_grant", 400);
    const grant = await sealer.unseal<Grant>(purpose, code);
    const answer = grant && redeem(grant, await pkceChallenge(verifier), now());
    return answer
      ? Response.json(answer, { headers: NO_STORE })
      : refuse("invalid_grant", 400);
  };

  return { GET, POST };
}
