/// <reference types="vite/client" />
/**
 * The Astro update prompt's one script, run on the markup the component
 * renders: a page opens the prompt with an event, and hears which button was
 * pressed. What each state says is in `contracts/app/update-prompt`.
 */
import { readFileSync } from "node:fs";
import path from "node:path";
import { experimental_AstroContainer as AstroContainer } from "astro/container";
import ts from "typescript";
import { beforeAll, describe, expect, it } from "vitest";

const mods = import.meta.glob<{ default: unknown }>(
  "../../components/registry/n7-shell/mzizi-update-prompt.astro",
  { eager: true },
);
type Component = Parameters<AstroContainer["renderToString"]>[0];
const UpdatePrompt = Object.values(mods)[0]!.default as Component;

const source = readFileSync(
  path.resolve(
    __dirname,
    "../../components/registry/n7-shell/mzizi-update-prompt.astro",
  ),
  "utf8",
);
const script = ts.transpile(
  source.split("<script>")[1]!.split("</script>")[0]!,
  { target: ts.ScriptTarget.ES2022 },
);

// jsdom ships no types, and the Astro container needs the Node environment, so the page is made here.
type Page = Window & typeof globalThis;
type JSDOM = new (
  html: string,
  options: { runScripts: "outside-only" },
) => { window: Page };
let JSDOM: JSDOM;

let container: AstroContainer;
beforeAll(async () => {
  const jsdom: string = "jsdom";
  JSDOM = ((await import(/* @vite-ignore */ jsdom)) as { JSDOM: JSDOM }).JSDOM;
  container = await AstroContainer.create();
});

/** A page with a field in focus and the prompt on it, its script run. */
async function open(props: Record<string, unknown>) {
  const html = await container.renderToString(UpdatePrompt, { props });
  const { window } = new JSDOM(`<input>${html}`, {
    runScripts: "outside-only",
  });
  const { document } = window;
  document.querySelector("input")!.focus();
  window.eval(script);
  const prompt = document.getElementById("update-prompt")!;
  const heard: string[] = [];
  for (const name of ["update", "dismiss"])
    document.addEventListener(`update-prompt:${name}`, () => heard.push(name));
  return {
    document,
    prompt,
    heard,
    region: document.querySelector('[data-slot="update-prompt-text"]')!,
    actions: document.querySelector<HTMLElement>(
      '[data-slot="update-prompt-actions"]',
    )!,
    button: (name: string) =>
      [...document.querySelectorAll("button")].find(
        (b) => b.textContent === name,
      ),
    send: (name: string, detail?: unknown) =>
      prompt.dispatchEvent(
        new window.CustomEvent(`update-prompt:${name}`, { detail }),
      ),
  };
}

describe("mzizi-update-prompt.astro's script", () => {
  it("opens the badge as the server would have drawn it, in the region that was already there", async () => {
    const page = await open({ size: "compact" });
    const { region } = page;
    page.send("show", { version: "4.64.0" });
    expect(page.document.querySelector('[role="status"]')).toBe(region);
    const drawn = await open({
      size: "compact",
      visible: true,
      version: "4.64.0",
    });
    expect(page.prompt.isEqualNode(drawn.prompt)).toBe(true);
  });

  it.each([{}, { size: "compact" }, { isCritical: true, size: "compact" }])(
    "matches the server when both versions arrive and forgets them on the next offer (%o)",
    async (props) => {
      const versions = { version: "0.25.0", currentVersion: "0.24.1" };
      const page = await open(props);
      page.send("show", versions);
      const drawn = await open({ ...props, visible: true, ...versions });
      expect(page.prompt.isEqualNode(drawn.prompt)).toBe(true);
      expect(page.region.textContent).toContain(
        "Version 0.25.0 is ready. You have 0.24.1.",
      );
      page.send("show", { version: "0.26.0" });
      expect(page.region.textContent).not.toContain("You have");
      page.send("show", { currentVersion: "0.24.1" });
      expect(page.region.textContent).not.toContain("0.24.1");
    },
  );

  it("treats both values as literal text, even if they look like placeholders", async () => {
    const page = await open({});
    page.send("show", {
      version: "{currentVersion}",
      currentVersion: "<b>$&</b>",
    });
    expect(page.region.textContent).toContain(
      "Version {currentVersion} is ready. You have <b>$&</b>.",
    );
    expect(page.region.querySelector("b")).toBeNull();
  });

  it("never takes focus for an update that can wait", async () => {
    const page = await open({ size: "compact" });
    page.send("show");
    expect(page.region.textContent).toBe("Update available");
    expect(page.document.activeElement!.tagName).toBe("INPUT");
  });

  it("puts a version in as words, whatever it holds", async () => {
    const page = await open({});
    page.send("show", { version: "<b>$&</b>" });
    expect(page.region.textContent).toContain("Version <b>$&</b> is ready.");
    expect(page.region.querySelector("b")).toBeNull();
  });

  it("Update tells the page and leaves the prompt open; Later closes it and tells the page", async () => {
    const page = await open({ size: "compact" });
    page.send("show", { version: "4.64.0" });
    page.button("Update")!.click();
    expect(page.heard).toEqual(["update"]);
    expect(page.prompt.dataset.state).toBe("open");
    page.button("Later")!.click();
    expect(page.heard).toEqual(["update", "dismiss"]);
    expect(
      page.prompt.isEqualNode((await open({ size: "compact" })).prompt),
    ).toBe(true);
  });

  it("the page can close it, and open it again for a newer version", async () => {
    const page = await open({});
    page.send("show", { version: "4.64.0" });
    page.send("hide");
    expect(page.region.childElementCount).toBe(0);
    expect(page.actions.hidden).toBe(true);
    page.send("show", { version: "4.65.0" });
    expect(page.region.textContent).toContain("Version 4.65.0 is ready.");
    expect(page.region.querySelectorAll("p")).toHaveLength(2);
  });

  it("a critical update takes focus, opened by the page or from the start", async () => {
    const page = await open({ isCritical: true });
    page.send("show", { version: "4.64.0" });
    expect(page.prompt.getAttribute("role")).toBe("alertdialog");
    expect(
      page.document.getElementById(
        page.prompt.getAttribute("aria-describedby")!,
      )!.textContent,
    ).toContain("required to continue");
    expect(page.document.activeElement).toBe(page.button("Update"));
    expect(page.button("Later")).toBeUndefined();
    const from = await open({ isCritical: true, visible: true });
    expect(from.document.activeElement).toBe(from.button("Update"));
  });
});
