/**
 * The addresses of a family of sites, and who is in it, kept in one list that
 * the app writes. This file holds the rules and no address: a typo, an address
 * that isn't https or a parent that doesn't exist stops the app where it
 * starts, and not on the page that links to it.
 *
 * ```ts
 * const { domains, url } = defineDomains({
 *   main: "https://www.example.org",
 *   docs: "https://docs.example.org",
 * });
 * url("docs", "/start"); // https://docs.example.org/start
 * ```
 */

export class DomainError extends Error {
  readonly key: string;
  constructor(key: string, reason: string) {
    super(`${key}: ${reason}`);
    this.name = "DomainError";
    this.key = key;
  }
}

/** What is wrong with an address in the list, or null. */
function fault(value: string): string | null {
  let parsed: URL;
  try {
    parsed = new URL(value);
  } catch {
    return "is not an address";
  }
  if (parsed.protocol !== "https:") return "must use https";
  if (parsed.username || parsed.password) return "holds a user name";
  if (/[?#]/.test(value)) return "has a query or a fragment";
  if (value.endsWith("/")) return "ends in a slash";
  const plain =
    parsed.pathname === "/" ? parsed.origin : parsed.origin + parsed.pathname;
  return plain === value ? null : `is written ${plain} in full`;
}

export interface DomainList<D extends Readonly<Record<string, string>>> {
  readonly domains: D;
  /** A path on one of the addresses. Only a key of the list is taken. */
  url(domain: keyof D & string, path?: string): string;
}

/**
 * Checks the app's own list once. An address may hold a path (a page of a code
 * host), and two keys can't hold the same one.
 */
export function defineDomains<const D extends Readonly<Record<string, string>>>(
  list: D,
): DomainList<D> {
  const seen = new Map<string, string>();
  for (const [key, value] of Object.entries(list)) {
    const wrong = fault(value);
    if (wrong) throw new DomainError(key, wrong);
    const twin = seen.get(value);
    if (twin) throw new DomainError(key, `is the same address as ${twin}`);
    seen.set(value, key);
  }
  const domains = Object.freeze({ ...list });
  return {
    domains,
    url(domain, path = "") {
      if (!Object.hasOwn(domains, domain))
        throw new DomainError(domain, "is not in the list");
      const base = domains[domain] as string;
      if (!path) return base;
      return path.startsWith("/") ? base + path : `${base}/${path}`;
    },
  };
}

/** What the rules read of a member. The rest of a member (name, words, color) is the app's. */
export interface RosterMember {
  /** Its own short name, once in the list. */
  slug: string;
  /** What it is, in the app's words: "brand", "project". */
  kind: string;
  /** The slug of the member it belongs to. Left out for the one at the top. */
  parent?: string;
}

export interface Roster<M extends RosterMember> {
  readonly members: readonly M[];
  /** The member with this slug. */
  find(slug: string): M | undefined;
  /** In the order of the list. */
  ofKind<K extends M["kind"]>(kind: K): (M & { kind: K })[];
  /** What belongs to a member directly. */
  under(slug: string): M[];
}

/**
 * Checks a list of who belongs to whom: a slug is there once, a parent is in
 * the list, and nobody is their own parent, however far up.
 */
export function defineRoster<const M extends RosterMember>(
  list: readonly M[],
): Roster<M> {
  const bySlug = new Map<string, M>();
  for (const member of list) {
    if (bySlug.has(member.slug))
      throw new DomainError(member.slug, "is in the list twice");
    bySlug.set(member.slug, member);
  }
  for (const member of list) {
    const above = new Set([member.slug]);
    for (let at: M | undefined = member; at?.parent !== undefined;) {
      const parent: M | undefined = bySlug.get(at.parent);
      if (!parent)
        throw new DomainError(at.slug, `its parent ${at.parent} is not listed`);
      if (above.has(parent.slug))
        throw new DomainError(member.slug, "belongs to itself");
      above.add(parent.slug);
      at = parent;
    }
  }
  const members = Object.freeze([...list]);
  return {
    members,
    find: (slug) => bySlug.get(slug),
    ofKind: <K extends M["kind"]>(kind: K) =>
      members.filter((m): m is M & { kind: K } => m.kind === kind),
    under: (slug) => members.filter((m) => m.parent === slug),
  };
}

/** Whether a link to `member` leaves the site called `currentSlug`. */
export function isExternalFrom(
  member: RosterMember,
  currentSlug: string,
): boolean {
  return member.slug !== currentSlug;
}
