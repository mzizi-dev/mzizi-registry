/**
 * How a message is doing, with the picture and the words of each. Shared by the
 * Astro and React builds of `mzizi-chat-message`. Messages between people use the
 * first six, a question to an assistant the others too: an app says which of its
 * own states is which.
 */
import type { IconName } from "./site-icons";

export type MessageReceipt =
  | "queued"
  | "sending"
  | "sent"
  | "delivered"
  | "read"
  | "failed"
  | "kept"
  | "working"
  | "answered";

export const MESSAGE_RECEIPTS: Record<
  MessageReceipt,
  { icon: IconName; label: string }
> = {
  queued: { icon: "clock", label: "Waiting to send" },
  sending: { icon: "loader", label: "Sending" },
  sent: { icon: "check", label: "Sent" },
  delivered: { icon: "check-check", label: "Delivered" },
  read: { icon: "eye", label: "Read" },
  failed: { icon: "alert-circle", label: "Not sent" },
  kept: { icon: "smartphone", label: "Kept on this device" },
  working: { icon: "loader", label: "Being answered" },
  answered: { icon: "check", label: "Answered" },
};
