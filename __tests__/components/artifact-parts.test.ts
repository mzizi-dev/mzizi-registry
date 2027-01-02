/**
 * The script of an artifact and of the panel it opens in, on the pages the Rust build draws
 * (`tests/goldens`), so what is tested is what an app serves.
 */
import { readFileSync } from "node:fs";
import path from "node:path";
import { beforeEach, describe, expect, test, vi } from "vitest";

import {
  nextSlide,
  setupArtifacts,
} from "@/components/registry/n3-brand/artifact-parts";
import { setupSidePanels } from "@/components/registry/n7-shell/shell-parts";

const GOLDENS = path.resolve(
  __dirname,
  "../../mzizi-rs/crates/mzizi-roots/tests/goldens/mzizi-artifact",
);
const page = (state: string) => {
  document.body.innerHTML = readFileSync(
    path.join(GOLDENS, `${state}.html`),
    "utf8",
  );
};
const one = <T extends HTMLElement>(css: string) =>
  document.querySelector<T>(css)!;
const key = (on: Element, name: string) =>
  on.dispatchEvent(
    new KeyboardEvent("keydown", {
      key: name,
      bubbles: true,
      cancelable: true,
    }),
  );

const copied = vi.fn<(text: string) => Promise<void>>();
beforeEach(() => {
  copied.mockReset().mockResolvedValue();
  vi.stubGlobal("navigator", { clipboard: { writeText: copied } });
  // What a browser does with a dialog, as far as the script asks.
  HTMLDialogElement.prototype.showModal = function () {
    this.open = true;
  };
  HTMLDialogElement.prototype.close = function () {
    this.open = false;
    this.dispatchEvent(new Event("close"));
  };
});

describe("the button that copies", () => {
  test("is there once it works, and copies what it was made from", async () => {
    page("code");
    const button = one<HTMLButtonElement>('[data-does="copy"]');
    expect(button.hidden).toBe(true);
    setupArtifacts();
    expect(button.hidden).toBe(false);
    button.click();
    await vi.waitFor(() =>
      expect(one('[data-slot="artifact-said"]').textContent).toBe("Copied"),
    );
    // The numbers of the lines are drawn, and not copied.
    expect(copied).toHaveBeenCalledWith(
      "def fare(km):\n    return 100 + 35 * km",
    );
  });

  test("gives a table to a sheet, with a tab between its columns", () => {
    page("table");
    setupArtifacts();
    one('[data-does="copy"]').click();
    expect(copied.mock.calls[0]![0].split("\n")).toEqual([
      "Gate\tSold",
      "North\t1,200",
      "South\t860",
      "Total\t2,060",
    ]);
  });

  test("says so where the browser refuses", async () => {
    copied.mockRejectedValue(new Error("no"));
    page("code");
    setupArtifacts();
    one('[data-does="copy"]').click();
    const said = one('[data-slot="artifact-said"]');
    await vi.waitFor(() => expect(said.textContent).toBe(said.dataset.failed));
  });
});

describe("slides, one at a time", () => {
  test("each key leads to a slide that is there, and the others to none", () => {
    expect(nextSlide(0, 3, "ArrowRight")).toBe(1);
    expect(nextSlide(2, 3, " ")).toBe(2);
    expect(nextSlide(0, 3, "PageUp")).toBe(0);
    expect(nextSlide(1, 3, "End")).toBe(2);
    expect(nextSlide(1, 3, "Home")).toBe(0);
    expect(nextSlide(1, 3, "a")).toBeNull();
  });

  test("they turn with the keys, and the focus goes back at the end", () => {
    page("slides");
    setupArtifacts();
    const button = one<HTMLButtonElement>('[data-does="present"]');
    button.click();
    const show = one<HTMLDialogElement>('[data-slot="artifact-show"]');
    const stage = one('[data-slot="show-stage"]');
    expect(show.open).toBe(true);
    expect(stage.textContent).toContain("Gwanza 2027");
    key(show, "ArrowRight");
    expect(stage.children).toHaveLength(1);
    expect(stage.textContent).toContain("Who comes");
    expect(one<HTMLButtonElement>('[data-show="next"]').disabled).toBe(true);
    one('[data-show="end"]').click();
    expect(show.open).toBe(false);
    expect(stage.children).toHaveLength(0);
    expect(document.activeElement).toBe(button);
    // The list of them has not changed.
    expect(document.querySelectorAll('ol > [data-slot="slide"]')).toHaveLength(
      2,
    );
  });
});

test("its panel is made wider with a button, which says whether it is", () => {
  page("default");
  const wide = one<HTMLButtonElement>('[data-slot="side-panel-wide"]');
  expect(wide.hidden).toBe(true);
  setupSidePanels();
  // Once only, however often a router asks.
  setupSidePanels();
  expect(wide.hidden).toBe(false);
  wide.click();
  expect(one('[data-holds="artifact"]').dataset.wide).toBe("");
  expect(wide.getAttribute("aria-pressed")).toBe("true");
});
