/**
 * What a seating plan takes, and what only a script can do for it: the arrow keys from seat to seat, and
 * the whole hall at once where it is wider than the page. Which seats can be picked and what they come
 * to are rules, and those are in Rust (`mzizi-rs/crates/mzizi-core`, `seating`).
 */

/** What a seat costs. It has a price in minor units (0 is free) or words in its place. */
export interface SeatingBand {
  id: string;
  /** "Front rows" */
  name?: string;
  priceMinor?: number;
  priceText?: string;
}

/** A row, from left to right as the plan is drawn. */
export interface SeatingRow {
  /** What is written beside it: "B". */
  label: string;
  /**
   * Its seats, a block at a time, with an aisle between each two: ["1-2", "3-6", "7-8"]. A block is
   * numbers and runs of them ("1-4", "8-5", "1,3,5"), and "_" is room with no seat in it.
   */
  seats: string | string[];
  /** What its seats cost, where that is not what the area's do. */
  band?: string;
}

/** Rows that stand together: the floor, or a balcony. */
export interface SeatingArea {
  /** Goes before the name of each of its seats ("balcony-A-1"). Two areas that both have a row A need one each. */
  id?: string;
  name?: string;
  band?: string;
  /** The nearest to the stage first. */
  rows: SeatingRow[];
}

/** A way in or out. */
export interface SeatingDoor {
  side: "left" | "right" | "back";
  /**
   * In a side wall, "front" is beside the stage, "back" is behind the last row, and a number is behind
   * so many areas. In the back wall it is "left", "middle" or "right".
   */
  at?: "front" | "back" | "left" | "middle" | "right" | number;
  way?: "exit" | "entrance";
  /** What it is called, where that is more than what it is for: "Fire exit". */
  label?: string;
  /** There is no step at it. */
  stepFree?: boolean;
}

/** The place. */
export interface SeatingHall {
  areas: SeatingArea[];
  /** What the stage is called. `false` is a hall with none. */
  stage?: string | false;
  doors?: SeatingDoor[];
}

const ready = new WeakSet<Element>();

/** Makes the plans on the page answer to the arrow keys, and shows a hall that is too wide at once. */
export function setupSeating(): void {
  for (const plan of document.querySelectorAll<HTMLElement>(
    '[data-slot="mzizi-seating-plan"]',
  )) {
    const frame = plan.querySelector<HTMLElement>(
      '[data-slot="seating-frame"]',
    );
    if (!frame || ready.has(plan)) continue;
    ready.add(plan);
    plan.setAttribute("data-ready", "");
    setupKeys(frame);
    setupWhole(plan, frame);
  }
}

/** One seat of the plan is reached with Tab, and the arrow keys go on from there. */
function setupKeys(frame: HTMLElement): void {
  const seats = [
    ...frame.querySelectorAll<HTMLInputElement>('input[name="seat"]'),
  ];
  if (!seats.length) return;
  const rows: HTMLInputElement[][] = [];
  let last: Element | null = null;
  for (const seat of seats) {
    const row = seat.closest("tr");
    if (row !== last) rows.push([]);
    rows.at(-1)!.push(seat);
    last = row;
    seat.tabIndex = -1;
  }
  let here = seats.find((seat) => seat.checked) ?? seats[0]!;
  here.tabIndex = 0;
  frame.addEventListener("focusin", (event) => {
    const seat = event.target as HTMLInputElement;
    if (seat.name !== "seat") return;
    here.tabIndex = -1;
    here = seat;
    here.tabIndex = 0;
  });
  frame.addEventListener("keydown", (event) => {
    if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey)
      return;
    const seat = event.target as HTMLInputElement;
    const at = rows.findIndex((row) => row.includes(seat));
    if (at < 0) return;
    const row = rows[at]!;
    const n = row.indexOf(seat);
    const middle = (one: Element) => {
      const { left, width } = one.getBoundingClientRect();
      return left + width / 2;
    };
    // The nearest seat of another row, as the eye sees it.
    const near = (to?: HTMLInputElement[]) =>
      to?.reduce((best, one) =>
        Math.abs(middle(one) - middle(seat)) <
        Math.abs(middle(best) - middle(seat))
          ? one
          : best,
      );
    const moves: Record<string, () => HTMLInputElement | undefined> = {
      ArrowLeft: () => row[n - 1],
      ArrowRight: () => row[n + 1],
      ArrowUp: () => near(rows[at - 1]),
      ArrowDown: () => near(rows[at + 1]),
      Home: () => row[0],
      End: () => row.at(-1),
    };
    const move = moves[event.key];
    if (!move) return;
    // At a wall it stays where it is, and the page does not scroll away from under it.
    event.preventDefault();
    move()?.focus();
  });
}

/**
 * All of a hall that is wider than the page, drawn small. It starts that way, so the stage, the aisles and
 * the ways out are seen first. A seat is too small to press there, so a press goes closer.
 */
function setupWhole(plan: HTMLElement, frame: HTMLElement): void {
  const button = plan.querySelector<HTMLButtonElement>("[data-whole]");
  const across = (to: number) => {
    frame.scrollLeft = to - frame.clientWidth / 2;
  };
  const middle = () => across(frame.scrollWidth / 2);
  middle();
  if (!button) return;
  const all = () => plan.hasAttribute("data-all");
  const whole = (on: boolean) => {
    plan.toggleAttribute("data-all", on);
    button.setAttribute("aria-pressed", String(on));
  };
  const fits = () => {
    if (!all()) button.hidden = frame.scrollWidth <= frame.clientWidth + 1;
  };
  const show = (seat: Element) =>
    seat.scrollIntoView?.({ block: "nearest", inline: "center" });
  fits();
  const mine = frame.querySelector("input:checked")?.parentElement;
  if (!button.hidden) {
    if (mine)
      across(
        frame.scrollLeft +
          mine.getBoundingClientRect().left -
          frame.getBoundingClientRect().left,
      );
    else whole(true);
  }
  // A phone that is turned, or a panel that is made wider.
  if (typeof ResizeObserver === "function")
    new ResizeObserver(fits).observe(frame);
  button.addEventListener("click", () => {
    whole(!all());
    if (!all()) middle();
  });
  // Whoever comes to a seat with the keys is taken to it at its own size.
  frame.addEventListener("focusin", (event) => {
    if (!all()) return;
    whole(false);
    show(event.target as Element);
  });
  frame.addEventListener("click", (event) => {
    // A press with no pointer, as a screen reader makes it, is on a seat and picks it.
    if (!all() || !event.detail) return;
    event.preventDefault();
    const hall = frame.firstElementChild!;
    const before = hall.getBoundingClientRect();
    const x = (event.clientX - before.left) / before.width;
    const y = (event.clientY - before.top) / before.height;
    whole(false);
    across(x * frame.scrollWidth);
    const after = hall.getBoundingClientRect();
    // What was pressed stays under the finger.
    window.scrollBy({ top: after.top + y * after.height - event.clientY });
  });
}
