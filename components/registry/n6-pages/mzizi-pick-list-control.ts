/**
 * The behaviour of `mzizi-pick-list`, shared by its Astro and React builds and
 * by an app that fills the list from a script. Focus stays in the field a
 * person types in: the list is the WAI-ARIA listbox pattern with
 * `aria-activedescendant`. Nothing here talks to the network.
 */
export interface PickItem {
  /** What the app gets back when it is picked. */
  value: string;
  label: string;
  /** A line under the label: what it is for. */
  about?: string;
  /** A word at the far side: a shortcut, "On". */
  hint?: string;
  /** The heading it sits under. Items of one group follow each other. */
  group?: string;
  /** More words it is found by. */
  find?: string;
}

/** What `mzizi-pick` carries, on the list. */
export interface PickDetail {
  value: string;
}

/** Without capitals and accents, so "Bulawayó" is found by "bulawayo". */
const fold = (text: string) =>
  text
    .normalize("NFD")
    .replace(/\p{Diacritic}/gu, "")
    .toLowerCase();

/** Everything an item is found by. */
export const pickWords = (item: PickItem): string =>
  [item.label, item.hint, item.group, item.find].filter(Boolean).join(" ");

/** Items beside those of the same group, in the order given. */
export function groupPicks(items: PickItem[]) {
  const groups: { label: string; items: { item: PickItem; at: number }[] }[] =
    [];
  items.forEach((item, at) => {
    const label = item.group ?? "";
    const last = groups.at(-1);
    if (last?.label === label) last.items.push({ item, at });
    else groups.push({ label, items: [{ item, at }] });
  });
  return groups;
}

/** The "/word" being typed: at the start or after a space, up to the cursor. */
export function typedPick(
  text: string,
  cursor: number,
  trigger: string,
): { at: number; word: string } | null {
  const before = text.slice(0, cursor);
  const at = before.lastIndexOf(trigger);
  if (at < 0 || (at > 0 && !/\s/.test(before[at - 1]!))) return null;
  const word = before.slice(at + trigger.length);
  return /^[\p{L}\p{N}-]*$/u.test(word) ? { at, word } : null;
}

/** Draws items into a list from a script, with the markup of the component. */
export function fillPicks(list: HTMLElement, items: PickItem[]): void {
  const make = (tag: string, slot: string, text?: string) => {
    const el = document.createElement(tag);
    el.dataset.slot = slot;
    if (text !== undefined) el.textContent = text;
    return el;
  };
  const drawn = groupPicks(items).map((group) => {
    const box = make("div", "pick-group");
    box.setAttribute("role", "group");
    if (group.label) {
      box.setAttribute("aria-label", group.label);
      const title = make("div", "pick-title", group.label);
      title.setAttribute("aria-hidden", "true");
      box.append(title);
    }
    for (const { item, at } of group.items) {
      const option = make("div", "pick-item");
      option.id = `${list.id}-${at}`;
      option.setAttribute("role", "option");
      option.setAttribute("aria-selected", "false");
      option.dataset.value = item.value;
      option.dataset.find = pickWords(item);
      const text = make("span", "pick-text");
      text.append(make("span", "pick-label", item.label));
      if (item.about) text.append(make("span", "pick-about", item.about));
      option.append(text);
      if (item.hint) option.append(make("span", "pick-hint", item.hint));
      box.append(option);
    }
    return box;
  });
  for (const old of list.querySelectorAll('[data-slot="pick-group"]'))
    old.remove();
  list.prepend(...drawn);
}

export interface PickControl {
  /** Reads the field again, after the items have changed. */
  refresh(): void;
  close(): void;
  /** Takes every listener away. */
  stop(): void;
}

/**
 * Ties a list to its field. With `data-trigger` on the list it opens over the
 * field while a "/word" is typed, and a pick takes only that word away. Without
 * it the list is always there, and the whole field narrows it.
 */
export function controlPicks(
  list: HTMLElement,
  field: HTMLInputElement | HTMLTextAreaElement,
): PickControl {
  const off = new AbortController();
  const { signal } = off;
  const trigger = list.dataset.trigger;
  /** Where the "/" that Escape closed sits: it stays closed until that is gone. */
  let dismissed = -1;
  let active: HTMLElement | null = null;
  // The field stays a plain one, so how many there are is said beside it.
  const status = document.createElement("span");
  status.dataset.slot = "pick-status";
  status.setAttribute("role", "status");
  field.after(status);

  const all = () => [
    ...list.querySelectorAll<HTMLElement>('[data-slot="pick-item"]'),
  ];
  const shown = () => all().filter((option) => !option.hidden);
  const typed = () =>
    trigger
      ? typedPick(field.value, field.selectionStart ?? 0, trigger)
      : { at: 0, word: field.value };

  const select = (option: HTMLElement | null, scroll = true) => {
    active = option;
    for (const o of all())
      o.setAttribute("aria-selected", String(o === option));
    if (!option) return field.removeAttribute("aria-activedescendant");
    field.setAttribute("aria-activedescendant", option.id);
    if (scroll) option.scrollIntoView({ block: "nearest" });
  };
  const close = () => {
    if (!trigger || list.hidden) return;
    list.hidden = true;
    active = null;
    status.textContent = "";
    for (const a of ["controls", "activedescendant", "autocomplete"])
      field.removeAttribute(`aria-${a}`);
  };
  const refresh = (keep = false) => {
    const now = typed();
    if (now?.at !== dismissed) dismissed = -1;
    if (!now || (trigger && dismissed >= 0)) return close();
    const words = fold(now.word).split(/\s+/).filter(Boolean);
    let count = 0;
    for (const option of all()) {
      const text = fold(option.dataset.find ?? "");
      option.hidden = !words.every((word) => text.includes(word));
      if (!option.hidden) count += 1;
    }
    for (const group of list.querySelectorAll<HTMLElement>(
      '[data-slot="pick-group"]',
    ))
      group.hidden = !group.querySelector(
        '[data-slot="pick-item"]:not([hidden])',
      );
    const empty = list.querySelector<HTMLElement>('[data-slot="pick-empty"]');
    if (empty) empty.hidden = count > 0;
    // With nothing that matches, "/" is only a character.
    if (trigger && count === 0) return close();
    if (trigger && list.hidden) {
      list.hidden = false;
      // Between the top of what can be seen, the keyboard may be up, and the field.
      const box = list.offsetParent ?? field;
      const room =
        box.getBoundingClientRect().top -
        (window.visualViewport?.offsetTop ?? 0);
      list.style.maxHeight = `${Math.round(Math.max(room * 0.9, 120))}px`;
    }
    field.setAttribute("aria-controls", list.id);
    field.setAttribute("aria-autocomplete", "list");
    const said = count
      ? `${list.getAttribute("aria-label") ?? ""}: ${count}`
      : (empty?.textContent ?? "");
    if (status.textContent !== said) status.textContent = said;
    // New items under a person who is moving through them leave them where they are.
    const stay = keep && active && list.contains(active) && !active.hidden;
    select(stay ? active : (shown()[0] ?? null), !stay);
  };
  const pick = (option: HTMLElement) => {
    const now = typed();
    if (trigger) {
      close();
      if (now) {
        field.setRangeText("", now.at, field.selectionStart ?? now.at, "end");
        field.dispatchEvent(new Event("input", { bubbles: true }));
      }
    }
    list.dispatchEvent(
      new CustomEvent<PickDetail>("mzizi-pick", {
        bubbles: true,
        detail: { value: option.dataset.value ?? "" },
      }),
    );
  };

  const stop = () => {
    off.abort();
    close();
    status.remove();
  };

  field.addEventListener("input", () => refresh(), { signal });
  if (trigger)
    for (const leave of ["blur", "click"])
      field.addEventListener(leave, close, { signal });
  // Before the field's own keys: while the list is open, Enter picks and does not send.
  field.addEventListener(
    "keydown",
    (event) => {
      const e = event as KeyboardEvent;
      // A page that swapped the list and kept the field gets its keys back.
      if (!list.isConnected) return stop();
      // Safari tells an Enter that picks a word in a keyboard by the key code alone.
      if (list.hidden || e.isComposing || e.keyCode === 229) return;
      const take = () => {
        e.preventDefault();
        e.stopImmediatePropagation();
      };
      if (e.key === "Escape" && trigger) {
        take();
        dismissed = typed()?.at ?? -1;
        close();
      } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
        const options = shown();
        if (!options.length) return;
        take();
        const step = e.key === "ArrowDown" ? 1 : -1;
        const at = active ? options.indexOf(active) : -1;
        select(options[(at + step + options.length) % options.length]!);
      } else if (e.key === "Enter" && !e.shiftKey && (active || !trigger)) {
        take();
        if (active) pick(active);
      } else if (
        trigger &&
        ["ArrowLeft", "ArrowRight", "Home", "End"].includes(e.key)
      ) {
        close(); // the cursor leaves the word
      }
    },
    { signal, capture: true },
  );
  const optionOf = (e: Event) =>
    (e.target as Element).closest<HTMLElement>('[data-slot="pick-item"]');
  // A press on an option must not take focus from the field being typed in.
  list.addEventListener("mousedown", (e) => e.preventDefault(), { signal });
  list.addEventListener(
    "click",
    (e) => {
      const option = optionOf(e);
      if (option) pick(option);
    },
    { signal },
  );
  list.addEventListener(
    "mousemove",
    (e) => {
      const option = optionOf(e);
      if (option && option !== active) select(option, false);
    },
    { signal },
  );
  if (!trigger) refresh();
  return {
    refresh: () => (trigger && list.hidden ? undefined : refresh(true)),
    close,
    stop,
  };
}
