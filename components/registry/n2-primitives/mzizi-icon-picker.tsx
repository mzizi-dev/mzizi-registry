/**
 * IconPicker (React) — choosing the picture and the colour of something a
 * person names: a channel, a project, a group. Two sets of radio buttons that
 * post with their form (`<name>-icon` and `<name>-tone`), and the chosen
 * picture shows in the chosen colour at once, with no script. Put it in a
 * FormLayout under the FormFields for the name and description. An app that
 * keeps its own state listens to `onChange` on the form.
 *
 * The forty pictures and five colours are `project-icons`: store the ids it
 * posts, never the drawing or a hex value, so both follow the theme.
 *
 * It carries no class: the look is in `styles/pattern/mzizi-workspace.css`,
 * which an app loads once.
 *
 * Implements contract `app/icon-picker` beside `mzizi-icon-picker.astro`, with
 * the same markup.
 */
import { Icon } from "@/components/ui/site-icon";
import {
  PROJECT_ICONS,
  PROJECT_TONES,
  type ProjectIcon,
  type ProjectTone,
} from "@/lib/project-icons";

interface IconPickerProps {
  /** What the two fields are called: `<name>-icon` and `<name>-tone`. Unique in the form. */
  name: string;
  /** The picture chosen now, by its id. */
  icon?: string;
  /** The colour chosen now. The chosen picture's own when left out. */
  tone?: ProjectTone;
  /** The pictures to choose from. */
  icons?: readonly ProjectIcon[];
  /** The colours to choose from. */
  tones?: readonly ProjectTone[];
  /** The legend over the pictures. */
  iconLabel?: string;
  /** The legend over the colours. */
  toneLabel?: string;
}

function IconPicker({
  name,
  icon,
  tone,
  icons = PROJECT_ICONS,
  tones = PROJECT_TONES,
  iconLabel = "Icon",
  toneLabel = "Colour",
}: IconPickerProps) {
  const chosen =
    tone ?? icons.find((one) => one.id === icon)?.tone ?? tones[0];
  return (
    <div data-slot="mzizi-icon-picker">
      <fieldset data-slot="icon-picker-set">
        <legend data-slot="icon-picker-legend">{toneLabel}</legend>
        <div data-slot="icon-picker-tones">
          {tones.map((one) => (
            <label key={one} data-slot="icon-picker-tone" data-tone={one}>
              <input
                type="radio"
                name={`${name}-tone`}
                value={one}
                defaultChecked={one === chosen}
              />
              <span>{one[0].toUpperCase() + one.slice(1)}</span>
            </label>
          ))}
        </div>
      </fieldset>
      <fieldset data-slot="icon-picker-set">
        <legend data-slot="icon-picker-legend">{iconLabel}</legend>
        <div data-slot="icon-picker-icons">
          {icons.map((one) => (
            <label key={one.id} data-slot="icon-picker-icon" title={one.name}>
              <input
                type="radio"
                name={`${name}-icon`}
                value={one.id}
                defaultChecked={one.id === icon}
                aria-label={one.name}
              />
              <Icon name={one.icon} />
            </label>
          ))}
        </div>
      </fieldset>
    </div>
  );
}

export { IconPicker, type IconPickerProps };
