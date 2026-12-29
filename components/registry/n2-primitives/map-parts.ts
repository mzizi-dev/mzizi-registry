/**
 * What the parts that lie on a map share (`map-zoom`, `mzizi-timeline-scrubber`,
 * `mzizi-map-sheet`): the shape of a step in time, of a layer and of a legend,
 * and the few lines of script that the Astro builds run, and that a page drawn
 * by the Rust builds can run too. Framework-free. It draws no map and does no
 * arithmetic on time: the app gives each step its words, already in the time of
 * the place the map shows.
 */
import type { IconName } from "./site-icons";

/** One place on the time slider. */
export interface TimelineStep {
  /** The time shown beside the play button: "Mon 13:00". */
  label: string;
  /** What a screen reader says for it: "Monday 13:00 Harare time, in 3 hours". */
  valueText: string;
  /** A word under the slider, for the few steps that need one: "Now", "Tue". */
  tick?: string;
  /** The step that is now. Its word takes the primary colour. */
  current?: boolean;
}

/** The words of a time slider that a screen reader says. */
export interface TimelineLabels {
  /** The group's name. */
  group: string;
  /** The slider's name. */
  slider: string;
  play: string;
  pause: string;
  earlier: string;
  later: string;
  /** Said when it starts and when it stops. */
  playing: string;
  paused: string;
}

export const TIMELINE_LABELS: TimelineLabels = {
  group: "Time on the map",
  slider: "Time",
  play: "Play",
  pause: "Pause",
  earlier: "Earlier",
  later: "Later",
  playing: "Playing",
  paused: "Paused",
};

/** One thing the map can show. */
export interface MapLayer {
  id: string;
  /** Always written, never a picture alone. */
  label: string;
  icon?: IconName;
}

/** The scale of what the map shows. */
export interface MapLegend {
  /** The colours, from the low end to the high end. `at` is a percentage; evenly spread when left out. */
  stops: { color: string; at?: number }[];
  /** The values under it, evenly spread. */
  ticks: string[];
  /** The same in a sentence, for a screen reader: "From 0 °C in blue to 40 °C in red". */
  text: string;
}

/** Where a colour stands on the scale, as a percentage. */
export function stopOffset(stops: MapLegend["stops"], i: number): string {
  const at =
    stops[i]?.at ?? (stops.length > 1 ? (i / (stops.length - 1)) * 100 : 0);
  return `${Math.round(at * 100) / 100}%`;
}

/** A place on the slider that exists: a whole number from 0 to the last step. */
export function clampStep(value: number, steps: number): number {
  return Math.max(0, Math.min(Math.round(value) || 0, steps - 1));
}

const part = <T extends HTMLElement>(
  root: HTMLElement,
  slot: string,
  more = "",
) => root.querySelector<T>(`[data-slot="${slot}"]${more}`);

/** Shows step `value` on a time slider on the page. The app calls it as its map plays; it tells nobody. */
export function showStep(root: HTMLElement, value: number): void {
  const range = part<HTMLInputElement>(root, "timeline-range");
  const steps = [
    ...root.querySelectorAll<HTMLElement>('[data-slot="timeline-step"]'),
  ];
  if (!range || !steps.length) return;
  const at = clampStep(value, steps.length);
  range.value = String(at);
  range.setAttribute("aria-valuetext", steps[at]?.dataset.valueText ?? "");
  const label = part(root, "timeline-label");
  if (label) label.textContent = steps[at]?.dataset.label ?? "";
  const earlier = part<HTMLButtonElement>(
    root,
    "timeline-move",
    '[data-move="earlier"]',
  );
  const later = part<HTMLButtonElement>(
    root,
    "timeline-move",
    '[data-move="later"]',
  );
  if (earlier) earlier.disabled = at === 0;
  if (later) later.disabled = at === steps.length - 1;
}

/** Shows a time slider on the page as playing or paused, and says which when `say` is set. */
export function showPlaying(
  root: HTMLElement,
  playing: boolean,
  say = false,
): void {
  root.dataset.state = playing ? "playing" : "paused";
  const button = part(root, "timeline-play");
  const name = playing ? button?.dataset.pause : button?.dataset.play;
  if (name) button?.setAttribute("aria-label", name);
  part(root, "timeline-readout")?.setAttribute(
    "aria-live",
    playing ? "off" : "polite",
  );
  const said = part(root, "timeline-said");
  if (say && said)
    said.textContent =
      (playing ? said.dataset.playing : said.dataset.paused) ?? "";
}

// Not a mark on the page: a router that puts a saved page back would keep the mark and lose the listeners.
const ready = new WeakSet<Element>();
let sheets = false;

/**
 * Makes every time slider on the page work. Each tells the app what was asked
 * with two events that bubble from it: `timeline-change` (`detail.value`, the
 * step's number) and `timeline-play` (`detail.playing`). While it plays, the app
 * moves it with `showStep`, because the app knows when the next picture is there.
 */
export function setupTimelines(): void {
  for (const root of document.querySelectorAll<HTMLElement>(
    '[data-slot="timeline-scrubber"]',
  )) {
    if (ready.has(root)) continue;
    ready.add(root);
    const range = part<HTMLInputElement>(root, "timeline-range");
    const tell = (name: string, detail: object) =>
      root.dispatchEvent(new CustomEvent(name, { bubbles: true, detail }));
    const play = (playing: boolean) => {
      if ((root.dataset.state === "playing") === playing) return;
      showPlaying(root, playing, true);
      tell("timeline-play", { playing });
    };
    const go = (value: number) => {
      play(false);
      showStep(root, value);
      tell("timeline-change", { value: Number(range?.value ?? 0) });
    };
    range?.addEventListener("input", () => go(Number(range.value)));
    part(root, "timeline-play")?.addEventListener("click", () =>
      play(root.dataset.state !== "playing"),
    );
    for (const [move, by] of [
      ["earlier", -1],
      ["later", 1],
    ] as const)
      part(root, "timeline-move", `[data-move="${move}"]`)?.addEventListener(
        "click",
        () => go(Number(range?.value ?? 0) + by),
      );
  }
}

/** Opens or closes a sheet, and keeps every button that names its body in `aria-controls` true to it. */
export function showSheet(root: HTMLElement, open: boolean): void {
  const body = part(root, "map-sheet-body");
  if (!body) return;
  body.hidden = !open;
  root.dataset.state = open ? "open" : "closed";
  for (const button of document.querySelectorAll(
    `button[aria-controls="${CSS.escape(body.id)}"]`,
  ))
    button.setAttribute("aria-expanded", String(open));
}

/**
 * Makes every map sheet on the page open and close: from its own button, and from
 * any other button on the page whose `aria-controls` is the id of the sheet's body.
 * The sheet tells the app with a `map-sheet-toggle` event (`detail.open`).
 */
export function setupMapSheets(): void {
  if (sheets) return;
  sheets = true;
  document.addEventListener("click", (event) => {
    const button =
      event.target instanceof Element
        ? event.target.closest("button[aria-controls]")
        : null;
    const body =
      button &&
      document.getElementById(button.getAttribute("aria-controls") ?? "");
    const root = body?.closest<HTMLElement>('[data-slot="map-sheet"]');
    if (!body || !root || body.dataset.slot !== "map-sheet-body") return;
    const open = Boolean(body.hidden);
    showSheet(root, open);
    root.dispatchEvent(
      new CustomEvent("map-sheet-toggle", { bubbles: true, detail: { open } }),
    );
  });
}
