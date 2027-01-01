/**
 * The shape of what a registration card takes and shows, for the builds that are
 * not Rust. The rules are in Rust: `mzizi-rs/crates/mzizi-core`, `events::registration`.
 */

/** One kind of ticket. It has a price in minor units (0 is free) or words in its place. */
export interface RegistrationTier {
  /** What is sent when it is chosen. */
  id: string;
  name: string;
  /** What one costs, in the currency's minor unit: 1250 is 12.50 US dollars. */
  priceMinor?: number;
  /** Words in place of an amount, such as "Tickets separate". */
  priceText?: string;
  /** More about it. It stands in place of how many are left. */
  note?: string;
  /** How many are left. At 0 it is sold out. */
  remaining?: number;
  /** It cannot be had, whatever is left. */
  soldOut?: boolean;
}

/** The words that depend on what is chosen. `{n}`, `{name}` and `{total}` are filled in. */
export interface RegistrationWords {
  /** "Free" */
  free: string;
  /** "Sold out" */
  soldOut: string;
  /** "{n} left" */
  left: string;
  /** "No tickets yet" */
  none: string;
  /** "Register" */
  send: string;
  /** "Sending" */
  sending: string;
  /** Read out when a ticket is chosen: "{name} chosen" */
  chosen: string;
  /** Read out when the number changes: "Quantity {n}" */
  number: string;
  /** Read out when the number changes and there is a total: "Quantity {n}, {total}" */
  numberAndTotal: string;
}

/** The names of the fields and buttons. */
export interface RegistrationLabels {
  /** "Tickets" */
  tickets: string;
  /** "Quantity" */
  quantity: string;
  /** "One fewer" */
  fewer: string;
  /** "One more" */
  more: string;
  /** "Total" */
  total: string;
}

/** What to show, from the rules. */
export interface RegistrationView {
  tiers: {
    id: string;
    name: string;
    price: string;
    note: string | null;
    chosen: boolean;
    closed: boolean;
  }[];
  /** What to say in place of the tickets, where there are none. */
  none: string | null;
  quantity: number;
  min: number;
  max: number;
  canAdd: boolean;
  canTake: boolean;
  total: { minor: number; value: string; text: string } | null;
  send: string;
  canSend: boolean;
  sending: boolean;
}
