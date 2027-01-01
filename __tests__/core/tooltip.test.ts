// @vitest-environment jsdom
/** Escape puts a tooltip away, and it comes back once its control was left (WCAG 1.4.13). */
import { beforeAll, beforeEach, expect, test } from "vitest";
import { setupCore } from "../../components/registry/n2-primitives/mzizi-core";

beforeAll(() => setupCore());
beforeEach(() => {
  document.body.innerHTML = `
    <span data-slot="tooltip" id="a"><button>Save</button><span role="tooltip" data-slot="tooltip-content">Save for later</span></span>
    <span data-slot="tooltip" id="b"><button>Share</button><span role="tooltip" data-slot="tooltip-content">Share it</span></span>`;
});

const press = (key: string) => document.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true }));
const quiet = (id: string) => document.getElementById(id)!.hasAttribute("data-quiet");
const control = (id: string) => document.querySelector<HTMLElement>(`#${id} button`)!;

test("Escape puts away the one in use, and no other", () => {
  control("a").focus();
  press("a");
  expect(quiet("a")).toBe(false);
  press("Escape");
  expect([quiet("a"), quiet("b")]).toEqual([true, false]);
});

test("it comes back after the focus has left", () => {
  control("a").focus();
  press("Escape");
  control("b").focus();
  expect(quiet("a")).toBe(false);
});

test("calling setupCore again listens no second time", () => {
  setupCore();
  control("a").focus();
  press("Escape");
  expect(quiet("a")).toBe(true);
});
