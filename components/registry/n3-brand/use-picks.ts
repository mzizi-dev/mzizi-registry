"use client";

/**
 * One list of picks, interests or activities, that behaves the same in every
 * app. What differs (who is signed in, how to read and save) is passed in, so
 * it holds no sign-in and knows no server.
 *
 *   - Signed out, picks are kept on this device.
 *   - Signing in adds them to the account once. From then on the account is
 *     what every app shows.
 *   - A pick shows as chosen only once it is saved. `onToggle` rejects when it
 *     was not, and the picker says so.
 *   - Coming back to the page reads the account again, so a change made in
 *     another app is there.
 *   - An account that could not be read is `failed`, never an empty list.
 */

import { useCallback, useEffect, useRef, useState } from "react";

/** What an app passes. */
export interface PicksSource {
  /** Where this device keeps picks made while signed out. */
  storageKey: string;
  /** The signed-in person, or null. */
  userId: string | null;
  /** Whether it is still unknown if someone is signed in. */
  authLoading: boolean;
  /** The account's picks. Rejects when they could not be read. */
  load: () => Promise<string[]>;
  /** Saves one pick on the account. Rejects when it was not saved. */
  save: (id: string, on: boolean) => Promise<void>;
  /** Whether the shared list holds this id. Others are never sent. */
  isKnown: (id: string) => boolean;
  /** Picks an app kept on this device before it had `storageKey`. */
  earlier?: () => readonly string[];
  /** Told the list whenever it is read or changed. */
  onChange?: (picks: string[]) => void;
}

/** What a picker needs, as `mzizi-pick-list` takes it. */
export interface Picks {
  selected: string[];
  onToggle: (id: string, on: boolean) => Promise<void>;
  loading: boolean;
  failed: boolean;
  onRetry: () => void;
}

/** This device's picks, or null when none were ever kept here. */
function readDevice(key: string): string[] | null {
  try {
    const raw = localStorage.getItem(key);
    if (raw === null) return null;
    const list: unknown = JSON.parse(raw);
    return Array.isArray(list)
      ? list.filter((id): id is string => typeof id === "string")
      : [];
  } catch {
    return null;
  }
}

/** What this device has: its own list, or what the app kept before that. */
function deviceList({ storageKey, earlier, isKnown }: PicksSource): string[] {
  return readDevice(storageKey) ?? (earlier?.() ?? []).filter(isKnown);
}

function writeDevice(key: string, picks: readonly string[]): boolean {
  try {
    localStorage.setItem(key, JSON.stringify(picks));
    return true;
  } catch {
    return false;
  }
}

/** Every open list, so a pick on one tab is there on the other at once. */
const openLists = new Set<(storageKey: string, picks: string[]) => void>();

/** The lists being added to an account now, so none is added twice. */
const carrying = new Map<string, Promise<number>>();

/**
 * Adds the picks made on this device while signed out to the account, once.
 * What could not be saved stays on the device for the next try. Answers how
 * many were added.
 */
export function carryOver({
  storageKey,
  isKnown,
  save,
}: Pick<PicksSource, "storageKey" | "isKnown" | "save">): Promise<number> {
  const running = carrying.get(storageKey);
  if (running) return running;
  const waiting = (readDevice(storageKey) ?? []).filter(isKnown);
  if (waiting.length === 0) return Promise.resolve(0);
  const run = (async () => {
    for (const id of waiting) await save(id, true);
    writeDevice(storageKey, []);
    return waiting.length;
  })().finally(() => carrying.delete(storageKey));
  carrying.set(storageKey, run);
  return run;
}

const withPick = (picks: readonly string[], id: string, on: boolean) => {
  const others = picks.filter((p) => p !== id);
  return on ? [...others, id] : others;
};

/** One list of picks, read and saved by the rules above. */
export function usePicks(source: PicksSource): Picks {
  const { storageKey, userId, authLoading } = source;
  const [state, setState] = useState<{
    phase: "loading" | "ready" | "failed";
    selected: string[];
  }>({ phase: "loading", selected: [] });

  // The latest source and list, for callbacks that outlive a render.
  const latest = useRef(source);
  const selected = useRef<string[]>([]);
  // Whether the list on screen is the whole list, so a press can add to it.
  const whole = useRef(false);
  // A read that started before a press would bring the old list back.
  const version = useRef(0);
  useEffect(() => {
    latest.current = source;
  });

  const show = useCallback((picks: string[]) => {
    selected.current = picks;
    whole.current = true;
    setState({ phase: "ready", selected: picks });
    latest.current.onChange?.(picks);
  }, []);

  const read = useCallback(
    async (quiet: boolean) => {
      const mine = ++version.current;
      const { load, save } = latest.current;
      if (!quiet) {
        whole.current = false;
        setState((s) => ({ ...s, phase: "loading" }));
      }
      const kept = deviceList(latest.current);
      if (!userId) {
        show(kept);
        return;
      }
      const earlier = readDevice(storageKey) === null ? kept : [];
      try {
        await carryOver(latest.current);
        let account = await load();
        // An app's earlier list may only be a copy of the account's, so it
        // counts when the account has none.
        if (account.length === 0) {
          for (const id of earlier) {
            await save(id, true);
            account = withPick(account, id, true);
          }
        }
        if (mine !== version.current) return;
        writeDevice(storageKey, []);
        show(account);
      } catch {
        // A quiet read keeps what is on screen.
        if (mine === version.current && !quiet) {
          setState((s) => ({ ...s, phase: "failed" }));
        }
      }
    },
    [storageKey, userId, show],
  );

  useEffect(() => {
    if (authLoading) return;
    // Not in the effect itself: the first render must match the server's.
    const start = setTimeout(() => void read(false), 0);
    const again = () => {
      if (document.visibilityState === "visible") void read(true);
    };
    document.addEventListener("visibilitychange", again);
    const reads = version;
    return () => {
      clearTimeout(start);
      document.removeEventListener("visibilitychange", again);
      reads.current++;
    };
  }, [authLoading, read]);

  useEffect(() => {
    const hear = (key: string, picks: string[]) => {
      if (key !== storageKey || picks === selected.current) return;
      version.current++;
      show(picks);
    };
    openLists.add(hear);
    return () => {
      openLists.delete(hear);
    };
  }, [storageKey, show]);

  const onToggle = useCallback(
    async (id: string, on: boolean) => {
      version.current++;
      if (userId) {
        await latest.current.save(id, on);
        // Pressed before the account was read: one pick is not the list.
        if (!whole.current) return read(false);
      }
      // Nor is it the list on a device that was not read yet.
      const now = whole.current ? selected.current : deviceList(latest.current);
      const next = withPick(now, id, on);
      if (!userId && !writeDevice(storageKey, next)) {
        throw new Error("This device could not keep the change.");
      }
      show(next);
      for (const hear of openLists) hear(storageKey, next);
    },
    [storageKey, userId, read, show],
  );

  return {
    selected: state.selected,
    onToggle,
    loading: authLoading || state.phase === "loading",
    failed: !authLoading && state.phase === "failed",
    onRetry: useCallback(() => void read(false), [read]),
  };
}
