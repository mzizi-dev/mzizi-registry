"use client";

/**
 * ConnectionNotice (React) — says that the device is offline, that the page is
 * a saved copy, or that changes wait to be sent. It never covers the page's own
 * controls: it stands at the foot of the screen, above the phone menu, and a
 * person can close it.
 *
 * Without `state` it watches the browser's connection: hidden until the
 * connection drops, then a line that says so, and five seconds of "You're back
 * online". With `state` the app says what it knows.
 *
 * It carries no class: the look is in `styles/pattern/mzizi-status.css`, which
 * an app loads once. The registry's older `offline-banner` is the Tailwind
 * build, across the top of the screen.
 *
 * Implements contract `app/connection-notice` beside
 * `mzizi-connection-notice.astro`, with the same markup.
 */
import { useEffect, useState } from "react";

import { Icon } from "@/components/ui/site-icon";
import {
  CONNECTION_WORDS,
  type ConnectionState,
} from "@/lib/mzizi-status-words";

interface ConnectionNoticeProps {
  /** What the app knows. Without it, the notice watches the browser's connection. */
  state?: ConnectionState;
  /** Its words, in place of the state's own. */
  message?: string;
  /** Said for five seconds when the connection is back. */
  onlineMessage?: string;
  closeLabel?: string;
}

function ConnectionNotice({
  state,
  message,
  onlineMessage = CONNECTION_WORDS.online.message,
  closeLabel = "Close",
}: ConnectionNoticeProps) {
  const [seen, setSeen] = useState<"watching" | "offline" | "online">(
    "watching",
  );
  const [open, setOpen] = useState(true);
  const [ready, setReady] = useState(false);

  useEffect(() => setReady(true), []);
  // A new state from the app opens it again after it was closed.
  useEffect(() => setOpen(true), [state]);
  useEffect(() => {
    if (state) return;
    let clear: ReturnType<typeof setTimeout> | undefined;
    let dropped = false;
    const drop = () => {
      clearTimeout(clear);
      dropped = true;
      setSeen("offline");
      setOpen(true);
    };
    const back = () => {
      if (!dropped) return;
      dropped = false;
      setSeen("online");
      setOpen(true);
      clear = setTimeout(() => setOpen(false), 5000);
    };
    addEventListener("offline", drop);
    addEventListener("online", back);
    if (!navigator.onLine) drop();
    return () => {
      clearTimeout(clear);
      removeEventListener("offline", drop);
      removeEventListener("online", back);
    };
  }, [state]);

  const words = CONNECTION_WORDS[state ?? "offline"];
  const said = message ?? words.message;
  const line =
    state || seen === "offline" ? said : seen === "online" ? onlineMessage : "";
  return (
    <div
      role="status"
      data-slot="connection-notice"
      data-state={state ?? seen}
      data-offline={state ? undefined : said}
      data-online={state ? undefined : onlineMessage}
    >
      <p data-slot="connection-notice-line" hidden={!open || !line}>
        <span
          data-slot="connection-notice-picture"
          hidden={!state && seen === "online"}
        >
          <Icon name={words.icon} />
        </span>
        {!state && (
          <span
            data-slot="connection-notice-picture"
            data-online="true"
            hidden={seen !== "online"}
          >
            <Icon name={CONNECTION_WORDS.online.icon} />
          </span>
        )}
        <span data-slot="connection-notice-text">{line}</span>
        <button
          type="button"
          aria-label={closeLabel}
          data-slot="connection-notice-close"
          hidden={!ready}
          onClick={() => setOpen(false)}
        >
          <Icon name="close" />
        </button>
      </p>
    </div>
  );
}

export { ConnectionNotice, type ConnectionNoticeProps };
