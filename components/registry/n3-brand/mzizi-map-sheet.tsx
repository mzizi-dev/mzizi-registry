"use client";

/**
 * MapSheet (React) — the sheet that floats over a map's foot: what the map shows,
 * its unit and its scale, always in view; under them the layers to choose from and
 * the app's own rows, such as a TimelineScrubber, which fold away; and last the
 * map's credit, which never does, because a licence asks for it.
 *
 * It stands in a box with `position: relative` that the map fills, or in
 * `map-page`'s `bottomSheet`. With `onOpenChange` the app holds `open`, so another
 * button of the app can open and close it: give that button `aria-expanded`, and
 * `<id>-body` as its `aria-controls`. Without it the sheet keeps count itself.
 *
 * It carries no class: the look is in `styles/pattern/mzizi-map.css`, which an app
 * loads once.
 *
 * Implements contract `ui/map-sheet` beside `mzizi-map-sheet.astro`, with the same
 * markup.
 */
import { useState, type ReactNode } from "react";

import { Icon, type IconName } from "@/components/ui/site-icon";
import { stopOffset, type MapLayer, type MapLegend } from "@/lib/map-parts";

interface MapSheetProps {
  /** What the map shows: "Temperature". */
  title: string;
  /** The unit it is in: "°C". */
  unit?: string;
  icon?: IconName;
  legend?: MapLegend;
  /** What the map can show instead. */
  layers?: MapLayer[];
  /** The id of the layer shown. */
  layer?: string;
  onLayerChange?: (id: string) => void;
  /** The layers' name for a screen reader. */
  layersLabel?: string;
  /** The layers' name in a form. */
  name?: string;
  open?: boolean;
  onOpenChange?: (open: boolean) => void;
  /** The name of the button that opens and closes it. */
  toggleLabel?: string;
  /** The id the parts' are built from. */
  id?: string;
  /** The app's own rows, under the layers. */
  children?: ReactNode;
  /** The map's credit. It stays when the sheet is closed. */
  credit?: ReactNode;
}

function MapSheet({
  title,
  unit,
  icon,
  legend,
  layers = [],
  layer,
  onLayerChange,
  layersLabel = "Layers",
  name = "layer",
  open = true,
  onOpenChange,
  toggleLabel = "Map controls",
  id = "map-sheet",
  children,
  credit,
}: MapSheetProps) {
  const [own, setOwn] = useState(open);
  const shown = onOpenChange ? open : own;

  return (
    <section
      data-slot="map-sheet"
      id={id}
      aria-labelledby={`${id}-title`}
      data-state={shown ? "open" : "closed"}
    >
      <div data-slot="map-sheet-head">
        {icon && <Icon name={icon} />}
        <h2 data-slot="map-sheet-title" id={`${id}-title`}>
          {title}
          {unit && (
            <>
              {" "}
              <span data-slot="map-sheet-unit">{unit}</span>
            </>
          )}
        </h2>
        <button
          type="button"
          data-slot="map-sheet-toggle"
          aria-label={toggleLabel}
          aria-expanded={shown}
          aria-controls={`${id}-body`}
          onClick={() => (onOpenChange ? onOpenChange(!open) : setOwn(!own))}
        >
          <Icon name="chevron-down" />
        </button>
      </div>
      {legend && (
        <div data-slot="map-legend">
          <svg
            data-slot="map-legend-scale"
            viewBox="0 0 100 9"
            preserveAspectRatio="none"
            aria-hidden="true"
          >
            <defs>
              <linearGradient id={`${id}-scale`}>
                {legend.stops.map((s, i) => (
                  <stop
                    key={i}
                    offset={stopOffset(legend.stops, i)}
                    stopColor={s.color}
                  />
                ))}
              </linearGradient>
            </defs>
            <rect width="100" height="9" fill={`url(#${id}-scale)`} />
          </svg>
          <div data-slot="map-legend-ticks" aria-hidden="true">
            {legend.ticks.map((t, i) => (
              <span key={i}>{t}</span>
            ))}
          </div>
          <p data-slot="map-legend-text">{legend.text}</p>
        </div>
      )}
      <div data-slot="map-sheet-body" id={`${id}-body`} hidden={!shown}>
        {layers.length > 0 && (
          <fieldset data-slot="map-layers">
            <legend data-slot="map-layers-legend">{layersLabel}</legend>
            <div data-slot="map-layers-row">
              {layers.map((l) => (
                <label key={l.id} data-slot="map-layer">
                  <input
                    type="radio"
                    name={name}
                    value={l.id}
                    {...(onLayerChange
                      ? {
                          checked: l.id === layer,
                          onChange: () => onLayerChange(l.id),
                        }
                      : { defaultChecked: l.id === layer })}
                  />
                  {l.icon && <Icon name={l.icon} />}
                  <span>{l.label}</span>
                </label>
              ))}
            </div>
          </fieldset>
        )}
        {children}
      </div>
      {credit && <div data-slot="map-sheet-credit">{credit}</div>}
    </section>
  );
}

export { MapSheet, type MapSheetProps };
