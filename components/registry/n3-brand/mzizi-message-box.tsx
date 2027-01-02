"use client";

/**
 * MessageBox (React) — where a message is written: a box that grows with what is
 * typed, a row of tools under it, and one round button that sends, or stops an
 * answer that is being written. Enter sends, Shift+Enter starts a new line, and
 * a message of spaces is not sent.
 *
 * It carries no class: the look is in `styles/pattern/mzizi-chat.css`, which an
 * app loads once.
 *
 * Implements contract `app/message-box` beside `mzizi-message-box.astro`, with
 * the same markup.
 */
import type { ReactNode } from "react";

import { Icon } from "@/components/ui/site-icon";

interface MessageBoxProps {
  /** Names the box, such as "Message Shamwari". Not drawn. */
  label: string;
  /** Unique on the page: the id of the text. The form's is `<id>-form`. */
  id: string;
  name?: string;
  placeholder?: string;
  /** With `onValueChange`, the text itself; without it, what the box starts with. */
  value?: string;
  onValueChange?: (value: string) => void;
  maxlength?: number;
  /** An answer is being written: the round button stops it. */
  busy?: boolean;
  sendLabel?: string;
  stopLabel?: string;
  /** Where the form goes when `onSend` is not given. */
  action?: string;
  method?: "get" | "post";
  /** Gets the words, and the box empties. Return false to keep them there. */
  onSend?: (value: string) => boolean | void;
  onStop?: () => void;
  /** A `mzizi-pick-list` that "/" opens over the box. */
  picks?: ReactNode;
  /** Chips over the text: offline, a picked skill. */
  notes?: ReactNode;
  attachments?: ReactNode;
  /** Under the text: add, choose a model. */
  tools?: ReactNode;
  /** Beside the round button: a microphone. */
  end?: ReactNode;
}

const has = (node: ReactNode) => node != null && node !== false;

function MessageBox({
  label,
  id,
  name = "message",
  placeholder,
  value,
  onValueChange,
  maxlength,
  busy = false,
  sendLabel = "Send",
  stopLabel = "Stop",
  action,
  method = "post",
  onSend,
  onStop,
  picks,
  notes,
  attachments,
  tools,
  end,
}: MessageBoxProps) {
  return (
    <form
      id={`${id}-form`}
      action={action}
      method={method}
      autoComplete="off"
      data-slot="mzizi-message-box"
      data-state={busy ? "busy" : "idle"}
      onSubmit={(e) => {
        const text = e.currentTarget.querySelector<HTMLTextAreaElement>(
          '[data-slot="message-box-text"]',
        );
        if (!text || e.defaultPrevented) return;
        // While an answer is written the words wait in the box.
        if (busy) return e.preventDefault();
        const said = text.value.trim();
        const attached = e.currentTarget.querySelector(
          '[data-slot="message-box-attachments"] > :not([hidden])',
        );
        if (!said && !attached) return e.preventDefault();
        if (!onSend) return;
        e.preventDefault();
        if (onSend(said) === false) return;
        if (onValueChange) onValueChange("");
        else text.value = "";
      }}
    >
      {picks}
      {has(notes) && <div data-slot="message-box-notes">{notes}</div>}
      {has(attachments) && (
        <div data-slot="message-box-attachments">{attachments}</div>
      )}
      <label htmlFor={id} data-slot="message-box-label">
        {label}
      </label>
      <textarea
        id={id}
        name={name}
        rows={1}
        placeholder={placeholder}
        maxLength={maxlength}
        enterKeyHint="send"
        data-slot="message-box-text"
        {...(onValueChange
          ? {
              value: value ?? "",
              onChange: (e) => onValueChange(e.currentTarget.value),
            }
          : { defaultValue: value ?? "" })}
        onKeyDown={(e) => {
          // Enter also picks a word in some keyboards: that one does not send.
          // Safari tells it by the key code alone.
          if (e.key !== "Enter" || e.shiftKey || e.defaultPrevented) return;
          if (e.nativeEvent.isComposing || e.keyCode === 229) return;
          e.preventDefault();
          e.currentTarget.form?.requestSubmit();
        }}
      />
      <div data-slot="message-box-bar">
        {has(tools) && <div data-slot="message-box-tools">{tools}</div>}
        <div data-slot="message-box-end">
          {end}
          <button
            type="submit"
            aria-label={sendLabel}
            data-slot="message-box-send"
          >
            <Icon name="arrow-up" />
          </button>
          <button
            type="button"
            aria-label={stopLabel}
            data-action="stop"
            data-slot="message-box-stop"
            onClick={onStop}
          >
            <Icon name="square" />
          </button>
        </div>
      </div>
    </form>
  );
}

export { MessageBox, type MessageBoxProps };
