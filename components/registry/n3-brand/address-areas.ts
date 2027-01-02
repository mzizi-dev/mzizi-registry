/**
 * The home and the work address a person may keep on their profile, and the
 * only part of one that leaves it: the area it is in.
 *
 * An app that opens near somebody's home or work asks a map for the area. It
 * never asks with the address, so the map is not told which house it is. The
 * Rust core has the same rule (`mzizi_core::account::address`), and both are
 * held to `address.cases.json`.
 */

/** The two addresses a profile may have. */
export type AddressKind = "home" | "work";

/** Whether this is one of the two. */
export const isAddressKind = (kind: unknown): kind is AddressKind =>
  kind === "home" || kind === "work";

/** The longest address the Servers API keeps. */
export const MAX_ADDRESS = 300;

/** A person's two addresses, as their own settings page shows them. */
export interface MyAddresses {
  home: string;
  work: string;
  /** False for a child: a child's profile has no addresses. */
  canSave: boolean;
}

/** A part of an address without any word that has a number in it. */
const withoutNumbers = (part: string) =>
  part
    .split(/\s+/)
    .filter((word) => word && !/\p{N}/u.test(word))
    .join(" ");

/**
 * What to ask a map for, best first: the street without its number, then the
 * suburb and town alone. Nothing for an address with no comma or line in it,
 * because there is no telling its area from the house.
 */
export function areasOf(address: string): string[] {
  const parts = address.split(/[,\n]/).filter((part) => part.trim());
  if (parts.length < 2) return [];
  const named = parts.map(withoutNumbers).filter(Boolean);
  return [...new Set([named.join(", "), named.slice(1).join(", ")])].filter(
    (area) => area.length > 2,
  );
}
