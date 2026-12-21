/**
 * WorkOS machine-to-machine (M2M) bearer tokens, verified with Web Crypto
 * alone: no `jose`, no dependencies.
 *
 * A machine caller exchanges its client id and secret at
 * `https://<authkit domain>/oauth2/token` (the client_credentials grant) for
 * a short-lived RS256 JWT and sends it as `Authorization: Bearer <jwt>`. A
 * server verifies it statelessly:
 *
 * - signature against the environment's JWKS (`/oauth2/jwks`), fetched once
 *   and cached, refetched when a token names a key the cache does not hold;
 * - `iss` equal to the AuthKit origin, exactly;
 * - `aud` one of the expected M2M application client ids;
 * - `exp` and `nbf`, with a small clock leeway;
 * - `org_id` in an allowlist, when one is configured.
 *
 * Anything it cannot verify is refused. An unusable configuration is
 * {@link m2mConfig} returning null, so a server answers 503 rather than
 * accepting tokens against a value nobody meant.
 */

import { fromBase64Url } from "./server-base64url.js";
import { problem } from "./server-problem.js";

/** The `AUTHKIT_DOMAIN` setting is missing, or is not an https origin. */
export class AuthkitDomainError extends Error {
  constructor(reason: string) {
    super(`WORKOS_AUTHKIT_DOMAIN ${reason}`);
    this.name = "AuthkitDomainError";
  }
}

/**
 * Parse a configured AuthKit domain into an https origin. Accepts a bare host
 * or an https origin, in any case; drops any path, query or fragment. A blank
 * value, `http:`, another scheme or embedded credentials throw.
 */
export function authkitOrigin(value: string | undefined): string {
  const raw = value?.trim();
  if (!raw) throw new AuthkitDomainError("is not configured");
  let url: URL;
  try {
    url = new URL(
      /^[a-z][a-z0-9+.-]*:\/\//i.test(raw) ? raw : `https://${raw}`,
    );
  } catch {
    throw new AuthkitDomainError("is not a valid host or URL");
  }
  if (url.protocol !== "https:" || url.username || url.password) {
    throw new AuthkitDomainError("must be an https origin");
  }
  return url.origin;
}

export interface M2MConfig {
  /** The AuthKit https origin; also the expected `iss`. */
  issuer: string;
  /** Accepted `aud` values: the M2M application client ids. */
  audience: string[];
  /** When set, `org_id` must be one of these. */
  allowedOrgIds?: string[];
}

const csv = (v: string | undefined): string[] =>
  (v ?? "")
    .split(",")
    .map((s) => s.trim())
    .filter(Boolean);

/**
 * Build a config from the usual environment names, or null when it is not
 * usable (no domain, a bad domain, or no audience).
 *
 * `audience` overrides `WORKOS_M2M_CLIENT_ID` (comma-separated either way),
 * for a surface gated by a different M2M application.
 */
export function m2mConfig(
  env: {
    WORKOS_AUTHKIT_DOMAIN?: string;
    WORKOS_M2M_CLIENT_ID?: string;
    WORKOS_ALLOWED_ORG_IDS?: string;
  },
  audience?: string,
): M2MConfig | null {
  let issuer: string;
  try {
    issuer = authkitOrigin(env.WORKOS_AUTHKIT_DOMAIN);
  } catch {
    return null;
  }
  const aud = csv(audience ?? env.WORKOS_M2M_CLIENT_ID);
  if (aud.length === 0) return null;
  const orgs = csv(env.WORKOS_ALLOWED_ORG_IDS);
  return orgs.length
    ? { issuer, audience: aud, allowedOrgIds: orgs }
    : { issuer, audience: aud };
}

/** The verified claims. Only the registered ones are typed. */
export interface M2MClaims {
  iss: string;
  aud: string | string[];
  sub?: string;
  exp: number;
  iat?: number;
  nbf?: number;
  org_id?: string;
  [claim: string]: unknown;
}

export type M2MResult =
  | { ok: true; claims: M2MClaims }
  | { ok: false; status: 401 | 403 | 503; error: string };

export interface VerifierOptions {
  /** The fetch used for the JWKS. Default: global fetch. */
  fetch?: typeof fetch;
  /** Seconds of clock skew allowed on `exp` and `nbf`. Default 60. */
  leewaySeconds?: number;
  /** How long fetched keys are trusted. Default 10 minutes. */
  jwksTtlMs?: number;
  /**
   * Least time between two fetches for an unknown `kid`, so a stream of
   * forged tokens cannot make the server hammer the JWKS. Default 30 s.
   */
  refetchCooldownMs?: number;
  /**
   * How long cached keys keep being used when a refresh fails, so a short
   * JWKS outage does not become an auth outage. Default 24 hours.
   */
  maxStaleMs?: number;
  /** Clock, for tests. Default `Date.now`. */
  now?: () => number;
}

interface Jwk {
  kty?: string;
  kid?: string;
  alg?: string;
  use?: string;
  n?: string;
  e?: string;
}

interface KeySet {
  keys: Map<string, CryptoKey>;
  fetchedAt: number;
}

const RS256 = { name: "RSASSA-PKCS1-v1_5", hash: "SHA-256" } as const;
const decoder = new TextDecoder();

function decodeJson(part: string): Record<string, unknown> | null {
  const bytes = fromBase64Url(part);
  if (!bytes) return null;
  try {
    const v: unknown = JSON.parse(decoder.decode(bytes));
    return v && typeof v === "object" && !Array.isArray(v)
      ? (v as Record<string, unknown>)
      : null;
  } catch {
    return null;
  }
}

/**
 * A verifier with its own JWKS cache. Create one per isolate (module scope)
 * and reuse it across requests.
 */
export function createM2MVerifier(options: VerifierOptions = {}) {
  const doFetch = options.fetch ?? ((...a) => fetch(...a));
  const leeway = options.leewaySeconds ?? 60;
  const ttl = options.jwksTtlMs ?? 10 * 60_000;
  const cooldown = options.refetchCooldownMs ?? 30_000;
  const now = options.now ?? Date.now;
  const maxStale = options.maxStaleMs ?? 24 * 60 * 60_000;
  const sets = new Map<string, KeySet>();
  const inflight = new Map<string, Promise<KeySet>>();
  // When the last fetch for an issuer failed: no new fetch until the
  // cooldown passes, so an outage is not amplified by incoming traffic.
  const failedAt = new Map<string, number>();

  async function load(issuer: string): Promise<KeySet> {
    const pending = inflight.get(issuer);
    if (pending) return pending;
    const p = (async () => {
      const res = await doFetch(new URL("/oauth2/jwks", issuer).toString(), {
        headers: { accept: "application/json" },
      });
      if (!res.ok) throw new Error(`JWKS answered ${res.status}`);
      const body = (await res.json()) as { keys?: Jwk[] };
      const keys = new Map<string, CryptoKey>();
      for (const jwk of body.keys ?? []) {
        if (jwk.kty !== "RSA" || !jwk.kid || !jwk.n || !jwk.e) continue;
        if (jwk.alg && jwk.alg !== "RS256") continue;
        if (jwk.use && jwk.use !== "sig") continue;
        try {
          keys.set(
            jwk.kid,
            await crypto.subtle.importKey(
              "jwk",
              { kty: "RSA", n: jwk.n, e: jwk.e, alg: "RS256", ext: true },
              RS256,
              false,
              ["verify"],
            ),
          );
        } catch {
          // A malformed key is skipped, never trusted.
        }
      }
      const set = { keys, fetchedAt: now() };
      sets.set(issuer, set);
      return set;
    })();
    inflight.set(issuer, p);
    try {
      const set = await p;
      failedAt.delete(issuer);
      return set;
    } catch (e) {
      failedAt.set(issuer, now());
      throw e;
    } finally {
      inflight.delete(issuer);
    }
  }

  /** Fetch keys unless a fetch failed within the cooldown. */
  async function refresh(issuer: string): Promise<KeySet> {
    const failed = failedAt.get(issuer);
    if (failed !== undefined && now() - failed < cooldown) {
      throw new Error("JWKS fetch failed recently");
    }
    return load(issuer);
  }

  async function keyFor(
    issuer: string,
    kid: string,
  ): Promise<CryptoKey | null> {
    let set = sets.get(issuer);
    if (!set || now() - set.fetchedAt > ttl) {
      try {
        set = await refresh(issuer);
      } catch (e) {
        // Stale-if-error: keep trusting keys we already hold, for a while.
        if (!set || now() - set.fetchedAt > maxStale) throw e;
      }
    }
    const hit = set.keys.get(kid);
    if (hit) return hit;
    // A rotated key: refetch, but not more than once per cooldown.
    if (now() - set.fetchedAt < cooldown) return null;
    try {
      set = await refresh(issuer);
    } catch {
      return null;
    }
    return set.keys.get(kid) ?? null;
  }

  const deny = (status: 401 | 403 | 503, error: string): M2MResult => ({
    ok: false,
    status,
    error,
  });

  /** Verify a raw JWT against `config`. */
  async function verifyToken(
    token: string,
    config: M2MConfig,
  ): Promise<M2MResult> {
    const parts = token.split(".");
    if (parts.length !== 3) return deny(401, "malformed token");
    const [h, p, s] = parts as [string, string, string];
    const header = decodeJson(h);
    const claims = decodeJson(p);
    const signature = fromBase64Url(s);
    if (!header || !claims || !signature) return deny(401, "malformed token");
    if (header.alg !== "RS256") return deny(401, "unsupported algorithm");
    // RFC 7515 §4.1.11: no critical extensions are understood here.
    if ("crit" in header) return deny(401, "unsupported critical header");
    if (typeof header.kid !== "string" || !header.kid)
      return deny(401, "token names no key");

    let issuer: string;
    try {
      issuer = authkitOrigin(config.issuer);
    } catch {
      return deny(503, "verifier misconfigured");
    }

    let key: CryptoKey | null;
    try {
      key = await keyFor(issuer, header.kid);
    } catch {
      return deny(503, "signing keys unavailable");
    }
    if (!key) return deny(401, "unknown signing key");

    const signed = new TextEncoder().encode(`${h}.${p}`);
    const valid = await crypto.subtle.verify(RS256, key, signature, signed);
    if (!valid) return deny(401, "bad signature");

    if (claims.iss !== issuer) return deny(401, "wrong issuer");
    const aud = claims.aud;
    const auds =
      typeof aud === "string" ? [aud] : Array.isArray(aud) ? aud : [];
    if (!auds.some((a) => typeof a === "string" && config.audience.includes(a)))
      return deny(401, "wrong audience");

    const t = Math.floor(now() / 1000);
    if (typeof claims.exp !== "number") return deny(401, "token has no expiry");
    if (claims.exp + leeway <= t) return deny(401, "token expired");
    if (typeof claims.nbf === "number" && claims.nbf - leeway > t)
      return deny(401, "token not yet valid");

    if (config.allowedOrgIds) {
      const org = typeof claims.org_id === "string" ? claims.org_id : "";
      if (!config.allowedOrgIds.includes(org))
        return deny(403, "organization not allowed");
    }
    return { ok: true, claims: claims as M2MClaims };
  }

  /** Verify the request's `Authorization: Bearer` token against `config`. */
  async function verifyRequest(
    request: Request,
    config: M2MConfig,
  ): Promise<M2MResult> {
    const m = /^Bearer\s+(\S+)\s*$/i.exec(
      request.headers.get("authorization") ?? "",
    );
    if (!m?.[1]) return deny(401, "missing bearer token");
    return verifyToken(m[1], config);
  }

  return { verifyToken, verifyRequest };
}

export type M2MVerifier = ReturnType<typeof createM2MVerifier>;

/**
 * The refusal for a failed {@link M2MResult}, as a problem response. A 401
 * or 403 carries a bearer challenge. A 503 (keys unreachable, verifier
 * misconfigured) carries `Retry-After` and no challenge, so a client
 * retries rather than discarding a good token. The reason goes in `detail`;
 * it names what failed, never a token or a key.
 */
export function m2mDenied(result: {
  status: 401 | 403 | 503;
  error: string;
}): Response {
  if (result.status === 503) {
    return problem(503, "Service Unavailable", result.error, {
      headers: { "Retry-After": "30" },
    });
  }
  return problem(
    result.status,
    result.status === 403 ? "Forbidden" : "Unauthorized",
    result.error,
    {
      headers: {
        "WWW-Authenticate":
          result.status === 403
            ? 'Bearer error="insufficient_scope"'
            : 'Bearer error="invalid_token"',
      },
    },
  );
}
