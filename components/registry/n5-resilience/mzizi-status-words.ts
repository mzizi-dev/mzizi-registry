/**
 * The words and pictures of `mzizi-error-page` and `mzizi-connection-notice`,
 * in one place, so the Astro and React builds say the same thing. An app in
 * another language passes its own words to the component.
 */

import type { IconName } from "./site-icons";

/** A status the server answered with, or "offline" for no connection. */
export type ErrorPageCode = 403 | 404 | 500 | 503 | "offline";

export interface StatusWords {
  icon: IconName;
  title: string;
  message: string;
}

export const ERROR_PAGES: Record<ErrorPageCode, StatusWords> = {
  403: {
    icon: "lock",
    title: "You can't open this page",
    message: "Ask the person who shared it to give you access.",
  },
  404: {
    icon: "search",
    title: "We can't find that page",
    message: "The address may be mistyped, or the page has moved.",
  },
  500: {
    icon: "alert-circle",
    title: "Something went wrong",
    message: "The fault is on our side. Try again in a moment.",
  },
  503: {
    icon: "cloud-off",
    title: "This page isn't answering",
    message: "It should be back soon. Try again in a moment.",
  },
  offline: {
    icon: "wifi-off",
    title: "You're offline",
    message:
      "This page isn't saved on your device. It opens again when you're back online.",
  },
};

/** What the app knows of its own connection. Without one, the notice watches the browser's. */
export type ConnectionState = "offline" | "saved" | "waiting";

export const CONNECTION_WORDS: Record<
  ConnectionState | "online",
  { icon: IconName; message: string }
> = {
  offline: {
    icon: "wifi-off",
    message: "You're offline. What you see may be out of date.",
  },
  saved: {
    icon: "cloud-off",
    message: "You're seeing a saved copy. It may be out of date.",
  },
  waiting: {
    icon: "cloud-upload",
    message: "Your changes are saved here. They'll be sent when you're online.",
  },
  online: { icon: "wifi", message: "You're back online." },
};
