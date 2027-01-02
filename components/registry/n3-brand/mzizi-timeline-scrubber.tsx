"use client";

/**
 * TimelineScrubber (React) — moves a map through time: play and pause, one step
 * earlier or later, and the browser's own slider, so keys, touch and a screen
 * reader all work on it. The app gives each step its words, already in the time of
 * the place the map shows: this does no arithmetic on time and never reads the
 * viewer's clock.
 *
 * The app holds `value` and `playing`. Moving the slider by hand asks it to stop
 * playing. While it plays, the app moves `value`, because the app knows when the
 * next picture is there.
 *
 * It carries no class: the look is in `styles/pattern/mzizi-map.css`, which an app
 * loads once.
 *
 * Implements contract `ui/timeline-scrubber` beside
 * `mzizi-timeline-scrubber.astro`, with the same markup.
 */
import { useState } from "react";

import { Icon } from "@/components/ui/site-icon";
import {
  TIMELINE_LABELS,
  clampStep,
  type TimelineLabels,
  type TimelineStep,
} from "@/lib/map-parts";

interface TimelineScrubberProps {
  steps: TimelineStep[];
  /** The number of the step shown, from 0. */
  value?: number;
  onValueChange?: (value: number) => void;
  playing?: boolean;
  onPlayingChange?: (playing: boolean) => void;
  /** Whose time it is: "Harare time". */
  zoneLabel?: string;
  /** The words a screen reader says, for another language. */
  labels?: Partial<TimelineLabels>;
  /** The slider's name in a form. */
  name?: string;
}

function TimelineScrubber({
  steps,
  value = 0,
  onValueChange,
  playing = false,
  onPlayingChange,
  zoneLabel,
  labels,
  name,
}: TimelineScrubberProps) {
  const [said, setSaid] = useState("");
  const words = { ...TIMELINE_LABELS, ...labels };
  const at = clampStep(value, steps.length);
  const last = Math.max(steps.length - 1, 0);

  const play = (next: boolean) => {
    if (next === playing) return;
    setSaid(next ? words.playing : words.paused);
    onPlayingChange?.(next);
  };
  const go = (next: number) => {
    play(false);
    onValueChange?.(clampStep(next, steps.length));
  };

  // With no steps there is no time to move through.
  if (steps.length === 0) return null;

  return (
    <div
      data-slot="timeline-scrubber"
      role="group"
      aria-label={words.group}
      data-state={playing ? "playing" : "paused"}
    >
      <div data-slot="timeline-row">
        <button
          type="button"
          data-slot="timeline-play"
          aria-label={playing ? words.pause : words.play}
          data-play={words.play}
          data-pause={words.pause}
          onClick={() => play(!playing)}
        >
          <Icon name="play" />
          <Icon name="pause" />
        </button>
        <p data-slot="timeline-readout" aria-live={playing ? "off" : "polite"}>
          <span data-slot="timeline-label">{steps[at]?.label}</span>{" "}
          {zoneLabel && <span data-slot="timeline-zone">{zoneLabel}</span>}
        </p>
        <button
          type="button"
          data-slot="timeline-move"
          data-move="earlier"
          aria-label={words.earlier}
          disabled={at === 0}
          onClick={() => go(at - 1)}
        >
          <Icon name="chevron-left" />
        </button>
        <button
          type="button"
          data-slot="timeline-move"
          data-move="later"
          aria-label={words.later}
          disabled={at === last}
          onClick={() => go(at + 1)}
        >
          <Icon name="chevron-right" />
        </button>
      </div>
      <input
        data-slot="timeline-range"
        type="range"
        name={name}
        min="0"
        max={String(last)}
        step="1"
        value={String(at)}
        aria-label={words.slider}
        aria-valuetext={steps[at]?.valueText}
        onChange={(event) => go(Number(event.target.value))}
      />
      <div data-slot="timeline-steps" aria-hidden="true">
        {steps.map((s, i) => (
          <span
            key={i}
            data-slot="timeline-step"
            data-label={s.label}
            data-value-text={s.valueText}
            data-current={s.current ? "" : undefined}
          >
            {s.tick}
          </span>
        ))}
      </div>
      <span
        role="status"
        data-slot="timeline-said"
        data-playing={words.playing}
        data-paused={words.paused}
      >
        {said}
      </span>
    </div>
  );
}

export { TimelineScrubber, type TimelineScrubberProps };
