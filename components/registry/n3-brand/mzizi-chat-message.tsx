/**
 * ChatMessage (React) — one message in a chat, between people or with an
 * assistant. The reader's own is a tinted block at the far side; another
 * person's is a card at the near side; an assistant's answer has no block, as it
 * is a page to read. Who wrote it is always in words, for a screen reader where
 * it is not drawn.
 *
 * Put the messages in one element with `data-slot="chat-messages"` and
 * `role="log"`: it spaces them and a screen reader hears a new one.
 *
 * It carries no class: the look is in `styles/pattern/mzizi-chat.css`, which an
 * app loads once.
 *
 * Implements contract `app/chat-message` beside `mzizi-chat-message.astro`, with
 * the same markup.
 */
import type { ReactNode } from "react";

import { Icon } from "@/components/ui/site-icon";
import {
  MESSAGE_RECEIPTS,
  type MessageReceipt,
} from "@/lib/mzizi-message-receipt";

interface ChatMessageProps {
  /** "me" is the reader, "other" another person, "assistant" an AI. */
  from: "me" | "other" | "assistant";
  /** Who wrote it, such as "You" or "Tendai". Drawn for another person, and with `showName`. */
  name: string;
  showName?: boolean;
  receipt?: MessageReceipt | null;
  /** The receipt in the reader's language. */
  receiptLabel?: string;
  /** When, in short words, such as "14:05". */
  time?: string;
  /** The same moment for a machine, such as "2026-12-29T14:05+02:00". */
  datetime?: string;
  /** The app's own id for it, on `data-message`. */
  message?: string;
  /** What it says. */
  children?: ReactNode;
  /** Over the text. */
  attachments?: ReactNode;
  /** Under it: copy, share, rate. */
  actions?: ReactNode;
}

const has = (node: ReactNode) => node != null && node !== false;

function ChatMessage({
  from,
  name,
  showName = from === "other",
  receipt = null,
  receiptLabel,
  time,
  datetime,
  message,
  children,
  attachments,
  actions,
}: ChatMessageProps) {
  const state = receipt === null ? null : MESSAGE_RECEIPTS[receipt];
  return (
    <div data-slot="mzizi-chat-message" data-from={from} data-message={message}>
      <span data-slot="message-name" data-drawn={showName ? "" : undefined}>
        {name}
      </span>
      {has(attachments) && (
        <div data-slot="message-attachments">{attachments}</div>
      )}
      <div data-slot="message-text">{children}</div>
      {time && (
        <time dateTime={datetime} data-slot="message-time">
          {time}
        </time>
      )}
      {state && (
        <span
          data-slot="message-receipt"
          data-state={receipt}
          title={receiptLabel ?? state.label}
        >
          <Icon name={state.icon} />
          <span data-slot="message-receipt-label">
            {receiptLabel ?? state.label}
          </span>
        </span>
      )}
      {has(actions) && <div data-slot="message-actions">{actions}</div>}
    </div>
  );
}

export { ChatMessage, type ChatMessageProps };
