"use client";

/**
 * PickList (React) — a list to pick from while typing: what "/" offers in a message
 * box, or the commands under a search box. It narrows as a person types, Up and
 * Down move, Enter picks, Escape closes, and focus stays in the field.
 *
 * With `trigger` it opens over its field while a "/word" is typed: put it in the
 * `picks` slot of `mzizi-message-box`. Without it the list is always there. For
 * commands, put a search box and the list in one
 * `<dialog data-slot="command-dialog">`.
 *
 * It carries no class: the look is in `styles/pattern/mzizi-chat.css`, which an
 * app loads once.
 *
 * Implements contract `app/pick-list` beside `mzizi-pick-list.astro`, with the
 * same markup and the same behaviour, from `mzizi-pick-list-control`.
 */
import { useEffect, useRef } from "react";

import {
  controlPicks,
  groupPicks,
  pickWords,
  type PickControl,
  type PickDetail,
  type PickItem,
} from "@/lib/mzizi-pick-list-control";

interface PickListProps {
  /** Unique on the page. */
  id: string;
  /** Names the list, such as "Skills". */
  label: string;
  items?: PickItem[];
  /** The id of the field it serves. */
  field: string;
  /** Opens the list while a word after it is typed, such as "/". */
  trigger?: string;
  /** Shown when nothing matches. With `trigger` the list closes instead. */
  empty?: string;
  onPick?: (value: string) => void;
}

const NONE: PickItem[] = [];

function PickList({
  id,
  label,
  items = NONE,
  field,
  trigger,
  empty = "Nothing matches.",
  onPick,
}: PickListProps) {
  const list = useRef<HTMLDivElement>(null);
  const control = useRef<PickControl | null>(null);
  const picked = useRef(onPick);
  useEffect(() => {
    picked.current = onPick;
  });
  useEffect(() => {
    const el = list.current;
    const input = document.getElementById(field);
    if (
      !el ||
      !(
        input instanceof HTMLInputElement ||
        input instanceof HTMLTextAreaElement
      )
    )
      return;
    // The control owns `hidden`: React writes it once, as the page is drawn.
    el.hidden = Boolean(trigger);
    const tell = (e: Event) =>
      picked.current?.((e as CustomEvent<PickDetail>).detail.value);
    el.addEventListener("mzizi-pick", tell);
    control.current = controlPicks(el, input);
    return () => {
      el.removeEventListener("mzizi-pick", tell);
      control.current?.stop();
      control.current = null;
    };
  }, [field, trigger]);
  useEffect(() => control.current?.refresh(), [items]);

  return (
    <div
      ref={list}
      id={id}
      role="listbox"
      aria-label={label}
      data-slot="mzizi-pick-list"
      data-field={field}
      data-trigger={trigger}
      hidden={trigger ? true : undefined}
    >
      {groupPicks(items).map((group) => (
        <div
          key={group.items[0]!.item.value}
          role="group"
          aria-label={group.label || undefined}
          data-slot="pick-group"
        >
          {group.label && (
            <div aria-hidden="true" data-slot="pick-title">
              {group.label}
            </div>
          )}
          {group.items.map(({ item, at }) => (
            <div
              key={item.value}
              id={`${id}-${at}`}
              role="option"
              aria-selected="false"
              data-slot="pick-item"
              data-value={item.value}
              data-find={pickWords(item)}
            >
              <span data-slot="pick-text">
                <span data-slot="pick-label">{item.label}</span>
                {item.about && <span data-slot="pick-about">{item.about}</span>}
              </span>
              {item.hint && <span data-slot="pick-hint">{item.hint}</span>}
            </div>
          ))}
        </div>
      ))}
      {!trigger && (
        <div
          data-slot="pick-empty"
          hidden={items.length > 0 ? true : undefined}
        >
          {empty}
        </div>
      )}
    </div>
  );
}

export { PickList, type PickListProps };
