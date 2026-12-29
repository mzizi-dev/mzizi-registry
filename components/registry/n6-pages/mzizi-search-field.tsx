/**
 * SearchField (React) — the box that searches one page's list, with its
 * picture. The label is read by a screen reader and is not drawn; every other
 * prop goes to the input, so `value`, `onChange` and `placeholder` all work.
 *
 * It carries no class: the look is in `styles/pattern/mzizi-workspace.css`,
 * which an app loads once.
 *
 * Implements contract `app/search-field` beside `mzizi-search-field.astro`,
 * with the same markup.
 */
import type { ComponentProps } from "react";

import { Icon } from "@/components/ui/site-icon";

interface SearchFieldProps extends Omit<ComponentProps<"input">, "type"> {
  /** What it searches, such as "Search tasks". Not drawn. */
  label: string;
}

function SearchField({ label, ...input }: SearchFieldProps) {
  return (
    <label data-slot="search-field">
      <Icon name="search" />
      <span data-slot="search-field-label">{label}</span>
      <input
        autoComplete="off"
        {...input}
        type="search"
        data-slot="search-field-input"
      />
    </label>
  );
}

export { SearchField, type SearchFieldProps };
