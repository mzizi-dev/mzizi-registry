/**
 * What lies on a map: a step moves the slider's words with it, a hand on the
 * slider stops it playing, a closed sheet keeps its scale and its credit, and
 * map-view's buttons reach the app. The React builds and the script of the Astro
 * and Rust builds are held to the same.
 */
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { MapView } from "@/components/ui/map-view";
import { MapZoomControls } from "@/components/ui/map-zoom";
import { MapSheet } from "@/components/ui/mzizi-map-sheet";
import { TimelineScrubber } from "@/components/ui/mzizi-timeline-scrubber";
import {
  setupMapSheets,
  setupTimelines,
  showPlaying,
  showStep,
  stopOffset,
} from "@/lib/map-parts";

const steps = [
  { label: "Mon 13:00", valueText: "Monday 13:00", tick: "Now", current: true },
  { label: "Mon 14:00", valueText: "Monday 14:00" },
  { label: "Tue 00:00", valueText: "Tuesday 00:00", tick: "Tue" },
];
const legend = {
  stops: [{ color: "blue" }, { color: "red" }],
  ticks: ["0", "40"],
  text: "From 0 in blue to 40 in red",
};

let host: HTMLDivElement;
let root: Root;
const get = <T extends HTMLElement = HTMLElement>(css: string) =>
  host.querySelector<T>(css)!;
const draw = (node: React.ReactNode) => act(() => root.render(node));
const press = (css: string) => act(() => get(css).click());

beforeEach(() => {
  (
    globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }
  ).IS_REACT_ACT_ENVIRONMENT = true;
  host = document.body.appendChild(document.createElement("div"));
  root = createRoot(host);
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

describe("the zoom buttons", () => {
  it("tell the app, and turn off at the end of the range", () => {
    const nearer = vi.fn();
    const farther = vi.fn();
    draw(
      <MapZoomControls
        onZoomIn={nearer}
        onZoomOut={farther}
        canZoomOut={false}
      />,
    );
    press('[data-zoom="in"]');
    press('[data-zoom="out"]');
    expect(nearer).toHaveBeenCalledOnce();
    expect(farther).not.toHaveBeenCalled();
    expect(get('[data-zoom="in"]').getAttribute("aria-label")).toBe("Zoom in");
  });

  it("reach the app from map-view", () => {
    vi.useFakeTimers();
    const nearer = vi.fn();
    draw(
      <MapView
        onZoomIn={nearer}
        canZoomOut={false}
        zoomLabels={{ inLabel: "Swededza" }}
      />,
    );
    act(() => vi.advanceTimersByTime(400));
    vi.useRealTimers();
    press('[data-slot="map-zoom"] [data-zoom="in"]');
    expect(nearer).toHaveBeenCalledOnce();
    expect(get('[data-zoom="in"]').getAttribute("aria-label")).toBe("Swededza");
    expect(get<HTMLButtonElement>('[data-zoom="out"]').disabled).toBe(true);
  });
});

describe("the time slider, in React", () => {
  it("says the whole time, marks now, and stops at both ends", () => {
    draw(<TimelineScrubber steps={steps} value={0} zoneLabel="Harare time" />);
    const range = get<HTMLInputElement>('[data-slot="timeline-range"]');
    expect(range.getAttribute("aria-valuetext")).toBe("Monday 13:00");
    expect(get('[data-slot="timeline-readout"]').textContent).toBe(
      "Mon 13:00 Harare time",
    );
    expect(get('[data-slot="timeline-step"][data-current]').textContent).toBe(
      "Now",
    );
    expect(get<HTMLButtonElement>('[data-move="earlier"]').disabled).toBe(true);
    draw(<TimelineScrubber steps={steps} value={9} />);
    expect(range.value).toBe("2");
    expect(get<HTMLButtonElement>('[data-move="later"]').disabled).toBe(true);
  });

  it("is quiet while it plays, and a step by hand stops it", () => {
    const moved = vi.fn();
    const played = vi.fn();
    draw(
      <TimelineScrubber
        steps={steps}
        value={1}
        playing
        onValueChange={moved}
        onPlayingChange={played}
      />,
    );
    expect(
      get('[data-slot="timeline-readout"]').getAttribute("aria-live"),
    ).toBe("off");
    press('[data-move="later"]');
    expect(played).toHaveBeenCalledWith(false);
    expect(moved).toHaveBeenCalledWith(2);
    expect(get('[data-slot="timeline-said"]').textContent).toBe("Paused");
  });
});

describe("the time slider, by its script", () => {
  it("moves, stops when a hand moves it, and tells the app", () => {
    host.insertAdjacentHTML(
      "beforeend",
      `<div id="page">${renderToStaticMarkup(<TimelineScrubber steps={steps} value={1} />)}</div>`,
    );
    const bar = get('#page [data-slot="timeline-scrubber"]');
    const heard: unknown[] = [];
    for (const name of ["timeline-change", "timeline-play"])
      host.addEventListener(name, (e) =>
        heard.push([name, (e as CustomEvent).detail]),
      );
    setupTimelines();
    setupTimelines();

    get('#page [data-slot="timeline-play"]').click();
    expect(bar.dataset.state).toBe("playing");
    expect(
      get('#page [data-slot="timeline-play"]').getAttribute("aria-label"),
    ).toBe("Pause");
    get('#page [data-move="later"]').click();
    expect(heard).toEqual([
      ["timeline-play", { playing: true }],
      ["timeline-play", { playing: false }],
      ["timeline-change", { value: 2 }],
    ]);
    expect(get('#page [data-slot="timeline-said"]').textContent).toBe("Paused");
    expect(get<HTMLButtonElement>('#page [data-move="later"]').disabled).toBe(
      true,
    );

    // The app's own moves tell nobody.
    showStep(bar, 0);
    showPlaying(bar, true);
    expect(heard).toHaveLength(3);
    expect(
      get('#page [data-slot="timeline-range"]').getAttribute("aria-valuetext"),
    ).toBe("Monday 13:00");
  });
});

describe("the sheet", () => {
  const sheet = (
    <MapSheet
      id="s"
      title="Temperature"
      unit="°C"
      legend={legend}
      layers={[
        { id: "t", label: "Temperature" },
        { id: "r", label: "Rain" },
      ]}
      layer="t"
      credit="© the map's makers"
    />
  );

  it("keeps its scale and its credit when it is closed", () => {
    draw(sheet);
    expect(get("section").getAttribute("aria-labelledby")).toBe("s-title");
    expect(get<HTMLInputElement>('input[value="t"]').checked).toBe(true);
    press('[data-slot="map-sheet-toggle"]');
    expect(get("#s-body").hidden).toBe(true);
    expect(
      get('[data-slot="map-sheet-toggle"]').getAttribute("aria-expanded"),
    ).toBe("false");
    for (const slot of ["map-legend", "map-sheet-credit"])
      expect(get(`[data-slot="${slot}"]`).closest("[hidden]"), slot).toBeNull();
  });

  it("tells the app which layer was chosen, and lets the app hold it open", () => {
    const chosen = vi.fn();
    const toggled = vi.fn();
    draw(
      <MapSheet
        id="s"
        title="Rain"
        layers={[
          { id: "t", label: "Temperature" },
          { id: "r", label: "Rain" },
        ]}
        layer="t"
        onLayerChange={chosen}
        open
        onOpenChange={toggled}
      />,
    );
    press('input[value="r"]');
    expect(chosen).toHaveBeenCalledWith("r");
    press('[data-slot="map-sheet-toggle"]');
    expect(toggled).toHaveBeenCalledWith(false);
    expect(get("#s-body").hidden).toBe(false);
  });

  it("opens and closes by its script, from any button that names its body", () => {
    host.insertAdjacentHTML(
      "beforeend",
      `<button id="mine" aria-controls="s-body" aria-expanded="true">Layers</button><div id="page">${renderToStaticMarkup(sheet)}</div>`,
    );
    setupMapSheets();
    setupMapSheets();
    get("#mine").click();
    expect(get("#s-body").hidden).toBe(true);
    for (const css of ["#mine", '#page [data-slot="map-sheet-toggle"]'])
      expect(get(css).getAttribute("aria-expanded"), css).toBe("false");
    get('#page [data-slot="map-sheet-toggle"]').click();
    expect(get("#s-body").hidden).toBe(false);
    expect(get("#mine").getAttribute("aria-expanded")).toBe("true");
  });

  it("spreads its colours evenly, or puts them where it is told", () => {
    expect(
      stopOffset([{ color: "a" }, { color: "b" }, { color: "c" }], 1),
    ).toBe("50%");
    expect(stopOffset([{ color: "a", at: 12.345 }], 0)).toBe("12.35%");
  });
});
