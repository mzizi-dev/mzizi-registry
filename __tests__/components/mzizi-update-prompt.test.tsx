import * as React from "react";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { MziziUpdatePrompt, useUpdateFormGuard } from "@/components/registry/n7-shell/mzizi-update-prompt";
import contract from "../../contracts/app/update-prompt.contract.json";
import { type Contract, evaluateClauses } from "../../contracts/runner";

const mounted: Root[] = [];

/** Mount into jsdom with React's own act — no extra test dependency. */
function render(ui: React.ReactElement) {
  const container = document.createElement("div");
  document.body.appendChild(container);
  const root = createRoot(container);
  mounted.push(root);
  act(() => root.render(ui));
  return {
    root: () => container.querySelector('[data-slot="mzizi-update-prompt"]')!,
    status: () => container.querySelector('[role="status"]'),
    button: (name: string) =>
      [...container.querySelectorAll("button")].find(
        (b) => b.textContent === name,
      ),
    rerender: (next: React.ReactElement) => act(() => root.render(next)),
  };
}

// jsdom has no matchMedia, and the harness reads the motion preference with it.
beforeEach(() => vi.stubGlobal("matchMedia", () => ({ matches: false })));

afterEach(() => {
  vi.unstubAllGlobals();
  for (const root of mounted.splice(0)) act(() => root.unmount());
  document.body.innerHTML = "";
});

describe("MziziUpdatePrompt", () => {
  it("keeps one live region mounted, so showing the prompt is announced", () => {
    const view = render(<MziziUpdatePrompt />);
    const region = view.status();
    expect(region).not.toBeNull();
    expect(region!.textContent).toBe("");
    expect(view.root().className).toBe("sr-only");
    expect(view.button("Update")).toBeUndefined();

    view.rerender(<MziziUpdatePrompt visible version="4.55.0" />);
    expect(view.status()).toBe(region);
    expect(region!.textContent).toContain("Version 4.55.0 is ready.");
  });

  it("names both releases in foreground text and clears a previous comparison", () => {
    const view = render(
      <MziziUpdatePrompt visible version="0.25.0" currentVersion="0.24.1" />,
    );
    const line = view.status()!.querySelector("p + p")!;
    expect(line.textContent).toBe("Version 0.25.0 is ready. You have 0.24.1.");
    // 14px is the floor for a line of text.
    expect(line.className).toMatch(/(^|\s)text-(sm|caption|base|body)(\s|$)/);
    expect(line.classList.contains("text-foreground")).toBe(true);
    view.rerender(<MziziUpdatePrompt visible version="0.26.0" />);
    expect(line.textContent).toBe("Version 0.26.0 is ready. Refresh to get the latest improvements.");
    view.rerender(<MziziUpdatePrompt visible size="compact" currentVersion="0.24.1" />);
    expect(view.status()!.textContent).toBe("Update available");
  });

  it("defers after edits until navigation, ignoring search and text blur", () => {
    function Host({ page }: { page: string }) {
      return <MziziUpdatePrompt visible={!useUpdateFormGuard(page)} />;
    }
    const view = render(<Host page="/one" />);
    const input = document.body.appendChild(document.createElement("input"));
    input.type = "search";
    act(() => { input.dispatchEvent(new Event("input")); });
    input.type = "text";
    act(() => { input.dispatchEvent(new Event("change")); });
    expect(view.button("Update")).toBeDefined();
    act(() => { input.dispatchEvent(new Event("input")); });
    expect(view.button("Update")).toBeUndefined();
    view.rerender(<Host page="/two" />);
    expect(view.button("Update")).toBeDefined();
    const select = document.body.appendChild(document.createElement("select"));
    act(() => { select.dispatchEvent(new Event("change")); });
    expect(view.button("Update")).toBeUndefined();
  });

  it("never takes focus for an update that can wait", () => {
    const input = document.body.appendChild(document.createElement("input"));
    input.focus();
    const view = render(<MziziUpdatePrompt visible onDismiss={vi.fn()} />);
    expect(document.activeElement).toBe(input);
    expect(view.root().getAttribute("role")).toBe("group");
  });

  it("compact is one row: what it is, the version, and both choices", () => {
    const onUpdate = vi.fn();
    const onDismiss = vi.fn();
    const view = render(
      <MziziUpdatePrompt
        visible
        size="compact"
        version="4.55.0"
        onUpdate={onUpdate}
        onDismiss={onDismiss}
      />,
    );
    expect(view.root().getAttribute("data-size")).toBe("compact");
    expect(view.status()!.textContent).toBe("Update availableVersion 4.55.0");
    // The whole hit region is drawn, so it holds in an app without `hit-area`.
    for (const name of ["Update", "Later"])
      expect(view.button(name)!.className).toContain("min-h-[45px]");
    act(() => view.button("Update")!.click());
    act(() => view.button("Later")!.click());
    expect(onUpdate).toHaveBeenCalledTimes(1);
    expect(onDismiss).toHaveBeenCalledTimes(1);
  });

  it("compact says nothing about a version it was not given", () => {
    const view = render(<MziziUpdatePrompt visible size="compact" />);
    expect(view.status()!.textContent).toBe("Update available");
  });

  it("a critical update is a described alertdialog, focused, with no way past it", () => {
    const view = render(
      <MziziUpdatePrompt
        visible
        isCritical
        size="compact"
        onDismiss={vi.fn()}
      />,
    );
    const root = view.root();
    expect(root.getAttribute("role")).toBe("alertdialog");
    expect(root.getAttribute("data-size")).toBe("default");
    const text = (attr: string) =>
      document.getElementById(root.getAttribute(attr)!)?.textContent;
    expect(text("aria-labelledby")).toBe("Critical update required");
    expect(text("aria-describedby")).toContain("required to continue");
    expect(document.activeElement).toBe(view.button("Update"));
    expect(view.button("Later")).toBeUndefined();
  });

  it("says the same words in the same roles as the Astro build", () => {
    const rendered = Object.fromEntries(
      Object.entries(contract.states).map(([name, state]) => [
        name,
        renderToStaticMarkup(
          <MziziUpdatePrompt
            {...(state.props as React.ComponentProps<typeof MziziUpdatePrompt>)}
            onDismiss={vi.fn()}
          />,
        ),
      ]),
    );
    expect(evaluateClauses(contract as unknown as Contract, rendered)).toEqual(
      [],
    );
  });

  it("draws nothing inline and no coloured side stripe", () => {
    const view = render(<MziziUpdatePrompt visible size="compact" />);
    expect(view.root().hasAttribute("style")).toBe(false);
    expect(view.root().className).not.toMatch(/\bborder-[ls]-/);
  });
});
