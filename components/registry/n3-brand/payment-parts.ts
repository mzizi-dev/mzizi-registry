/**
 * What the payment parts share (`order-summary`, `payment-method-picker`,
 * `payment-method-card`, `subscription-status`, `invoice`, `plan-picker`, `usage-meter`,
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

export type SubscriptionState =
  | "trial"
  | "active"
  | "past_due"
  | "paused"
  | "cancelled"
  | "expired"
  | "unconfirmed";

/** The picture and the English words of each state of a subscription, and the word beside its date. */
export const SUBSCRIPTION_STATES: Record<
  SubscriptionState,
  { icon: IconName; title: string; message: string; dateLabel: string }
> = {
  trial: {
    icon: "hourglass",
    title: "Your trial is running",
    message: "Choose a plan before it ends to carry on.",
    dateLabel: "Trial ends",
  },
  active: {
    icon: "check-circle",
    title: "Your plan is active",
    message: "",
    dateLabel: "Renews",
  },
  past_due: {
    icon: "alert-circle",
    title: "A payment is due",
    message: "Your last payment has not come through. Pay to keep your plan.",
    dateLabel: "Pay by",
  },
  paused: {
    icon: "pause",
    title: "Your plan is on hold",
    message: "",
    dateLabel: "Starts again",
  },
  cancelled: {
    icon: "ban",
    title: "Your plan is cancelled",
    message: "You can use it until it ends. It will not renew.",
    dateLabel: "Ends",
  },
  expired: {
    icon: "timer",
    title: "Your plan has ended",
    message: "Choose a plan to start again.",
    dateLabel: "Ended",
  },
  // Never shown as ended: a person who reads "ended" pays for a second plan.
  unconfirmed: {
    icon: "clock",
    title: "We could not check your plan",
    message: "Please look again in a few minutes, before you pay anything.",
    dateLabel: "",
  },
};

/** The state a word names. A word that is no state is "unconfirmed", never "expired". */
export function subscriptionState(word: string): SubscriptionState {
  return Object.hasOwn(SUBSCRIPTION_STATES, word)
    ? (word as SubscriptionState)
    : "unconfirmed";
}

export type InvoiceState = "draft" | "open" | "paid" | "overdue" | "void";

/** The English word of each state of an invoice. */
export const INVOICE_STATES: Record<InvoiceState, string> = {
  draft: "Draft",
  open: "To pay",
  paid: "Paid",
  overdue: "Overdue",
  void: "Cancelled",
};

/** The state a word names, or none: an invoice in a state nobody knows says nothing about it. */
export function invoiceState(
  word: string | undefined,
): InvoiceState | undefined {
  return word !== undefined && Object.hasOwn(INVOICE_STATES, word)
    ? (word as InvoiceState)
    : undefined;
}

/** Who an invoice is from or to. */
export interface InvoiceParty {
  name: string;
  /** The lines under the name, such as an address and a tax number. */
  lines?: string[];
}

export type PlanInterval = "day" | "week" | "month" | "year";

/** The English words after a price that is charged again and again. */
export const PLAN_PER: Record<PlanInterval, string> = {
  day: "per day",
  week: "per week",
  month: "per month",
  year: "per year",
};

/** One plan to choose. */
export interface PlanOption {
  /** What the form sends when it is chosen. */
  id: string;
  label: string;
  /** Who it is for, or what sets it apart. */
  note?: string;
  /** A word or two about it, such as "Your plan". */
  tag?: string;
  /** Its price in the minor unit of the picker's currency, as an integer. */
  amountMinor?: number;
  /** The words in place of a price, such as "Free" or "Ask us". */
  priceText?: string;
  /** How often the price is charged. Without it, once. */
  interval?: PlanInterval;
  /** What it includes. */
  features?: string[];
}

export type UsageState = "ok" | "near" | "full" | "over";

/** The English words of a limit that is close, reached or passed. */
export const USAGE_WORDS: Record<UsageState, string> = {
  ok: "",
  near: "Nearly used up",
  full: "All used",
  over: "Over the limit",
};

/** How close `value` is to `max`: near from four fifths of it. With no limit, always "ok". */
export function usageState(value: number, max?: number): UsageState {
  if (max === undefined || !(max >= 0)) return "ok";
  if (value > max) return "over";
  if (value === max) return "full";
  return value / max >= 0.8 ? "near" : "ok";
}
