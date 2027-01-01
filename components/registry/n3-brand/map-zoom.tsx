/**
 * MapZoomControls (React) — the two buttons that bring a map nearer and take it
 * farther: round buttons in one upright pill, with Mzizi's own plus and minus. It
 * draws no map and knows no map library, so it goes on a MapLibre map as well as
 * in `map-view`. The app puts it in its place with `className`.
 *
 * It carries no class of its own: the look is in `styles/pattern/mzizi-map.css`,
 * which an app loads once. For a map that can't mount a component, that sheet
 * draws MapLibre's own buttons the same way.
 *
 * Implements contract `ui/map-zoom` beside `map-zoom.astro`, with the same markup.
 */
import { Icon } from "@/components/ui/site-icon";

interface MapZoomControlsProps {
  onZoomIn?: () => void;
  onZoomOut?: () => void;
  /** False at the nearest the map goes. */
  canZoomIn?: boolean;
  /** False at the farthest the map goes. */
  canZoomOut?: boolean;
  /** The group's name. */
  label?: string;
  inLabel?: string;
  outLabel?: string;
  className?: string;
}

function MapZoomControls({
  onZoomIn,
  onZoomOut,
  canZoomIn = true,
  canZoomOut = true,
  label = "Zoom",
  inLabel = "Zoom in",
  outLabel = "Zoom out",
  className,
}: MapZoomControlsProps) {
  return (
    <div
      data-slot="map-zoom"
      role="group"
      aria-label={label}
      className={className}
    >
      <button
        type="button"
        data-slot="map-zoom-button"
        data-zoom="in"
        aria-label={inLabel}
        disabled={!canZoomIn}
        onClick={onZoomIn}
      >
        <Icon name="plus" />
      </button>
      <button
        type="button"
        data-slot="map-zoom-button"
        data-zoom="out"
        aria-label={outLabel}
        disabled={!canZoomOut}
        onClick={onZoomOut}
      >
        <Icon name="minus" />
      </button>
    </div>
  );
}

export { MapZoomControls, type MapZoomControlsProps };
