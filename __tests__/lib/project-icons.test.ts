import { describe, expect, it } from "vitest";

import {
  PROJECT_ICONS,
  PROJECT_TONES,
  projectIcon,
} from "../../components/registry/n2-primitives/project-icons";
import { ICON_PATHS } from "../../components/registry/n2-primitives/site-icons";

describe("project icons", () => {
  it("has forty subjects, each with an id and a drawing of its own", () => {
    expect(PROJECT_ICONS).toHaveLength(40);
    expect(new Set(PROJECT_ICONS.map((one) => one.id)).size).toBe(40);
    expect(new Set(PROJECT_ICONS.map((one) => one.icon)).size).toBe(40);
  });

  it("draws every icon from the shared set, in a colour from the palette", () => {
    for (const one of PROJECT_ICONS) {
      expect(ICON_PATHS).toHaveProperty(one.icon);
      expect(PROJECT_TONES).toContain(one.tone);
      expect(one.id).toMatch(/^[a-z][a-z0-9-]*$/);
    }
  });

  it("answers nothing for an id it does not know, so the app can draw a folder", () => {
    expect(projectIcon("football")?.icon).toBe("football");
    expect(projectIcon("not-a-subject")).toBeUndefined();
    expect(projectIcon(undefined)).toBeUndefined();
  });
});
