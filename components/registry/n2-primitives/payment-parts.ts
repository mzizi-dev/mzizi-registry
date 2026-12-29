/**
 * What the payment parts share (`order-summary`, `payment-method-picker`,
 * `payment-status`, `payment-receipt`): the shape of an order's line and of a
 * way to pay, and the states of a payment with the picture and the words of
 * each. Framework-free, so the Astro and React builds use one copy. It names no
 * provider: an app says which of its provider's answers is which state.
 */
import type { IconName } from "./site-icons";

/** One line of an order. Its amount is in the minor unit of the order's currency. */
export interface OrderLine {
  /** What it is, in the reader's language. */
  label: string;
  /** More about it, such as "2 × US$10.00". */
  detail?: string;
  /** An integer. What is taken off is negative. */
  amountMinor: number;
  kind?: "item" | "fee" | "tax" | "discount";
}

/** One way to pay. */
export interface PaymentMethod {
  /** What the form sends when it is chosen. */
  id: string;
  /** Its name, as people know it. */
  label: string;
  icon?: IconName;
  /** The address of the app's own picture for it, drawn in place of `icon`. */
  image?: string;
  /** More about it, such as "You approve it on your phone". */
  note?: string;
  needsPhone?: boolean;
}

/** The phone number field of a method picker. */
export interface PhoneField {
  /** Its name in the form. */
  name?: string;
  label?: string;
  /** How to write the number. */
  hint?: string;
  /** What was typed before, to fill it again. */
  value?: string;
  /** What is wrong with it. */
  error?: string;
}

export type PaymentState =
  | "waiting"
  | "paid"
  | "failed"
  | "cancelled"
  | "expired"
  | "unconfirmed";

/** The picture and the English words of each state. */
export const PAYMENT_STATES: Record<
  PaymentState,
  { icon: IconName; title: string; message: string }
> = {
  waiting: {
    icon: "smartphone",
    title: "Approve the payment on your phone",
    message: "We sent a request to your phone. Open it and approve the payment.",
  },
  paid: {
    icon: "check-circle",
    title: "Payment received",
    message: "Thank you. Your payment is complete.",
  },
  failed: {
    icon: "close-circle",
    title: "The payment did not go through",
    message: "You can try again or pay another way.",
  },
  cancelled: {
    icon: "ban",
    title: "Payment cancelled",
    message: "It was stopped before it was made. You can start again.",
  },
  expired: {
    icon: "timer",
    title: "The payment request ran out of time",
    message: "It was not approved in time. You can start again.",
  },
  // Never shown as failed: a person who reads "failed" pays again.
  unconfirmed: {
    icon: "clock",
    title: "We could not confirm the payment yet",
    message:
      "It may have gone through, so please do not pay again. Check back in a few minutes.",
  },
};

/** The state a word names. A word that is no state is "unconfirmed", never "failed". */
export function paymentState(word: string): PaymentState {
  return Object.hasOwn(PAYMENT_STATES, word)
    ? (word as PaymentState)
    : "unconfirmed";
}

/** The heading tag of a level, held to 2 to 4. */
export function headingTag(level: number): "h2" | "h3" | "h4" {
  return level <= 2 ? "h2" : level === 3 ? "h3" : "h4";
}
