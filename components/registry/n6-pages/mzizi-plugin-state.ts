/**
 * The states a plugin can be in, with the picture and the words of each. Shared
 * by the Astro and React builds of `mzizi-plugin-item`. Tied to no product's
 * records: an app says which of its own states is which.
 */
import type { IconName } from "./site-icons";

export type PluginState =
  "available" | "connecting" | "connected" | "reconnect" | "failed" | "off";

export const PLUGIN_STATES: Record<
  PluginState,
  { icon: IconName; label: string }
> = {
  available: { icon: "circle", label: "Not connected" },
  connecting: { icon: "loader", label: "Connecting" },
  connected: { icon: "check-circle", label: "Connected" },
  reconnect: { icon: "alert-circle", label: "Signed out" },
  failed: { icon: "close-circle", label: "Not working" },
  off: { icon: "pause", label: "Turned off" },
};
