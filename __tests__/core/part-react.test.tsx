/**
 * The React door to the Mzizi parts (`mzizi-part-react.tsx`): in every state its
 * contract declares, the same elements, attributes and words as the Rust build, with no
 * warning from React; and what is put in a slot stays React.
 */
import { readFileSync } from "node:fs";
import path from "node:path";
import { act, useState } from "react";
import { createRoot, hydrateRoot } from "react-dom/client";
import { renderToString } from "react-dom/server";
import { afterEach, describe, expect, test, vi } from "vitest";

import { setupCore } from "@/components/registry/n2-primitives/mzizi-core";
import { MziziPart } from "@/components/registry/n2-primitives/mzizi-part-react";
import card from "@/contracts/ui/registration-card.contract.json";

const ROOT = path.resolve(__dirname, "../..");
const golden = (state: string) =>
  readFileSync(
    path.join(
      ROOT,
      `mzizi-rs/crates/mzizi-roots/tests/goldens/mzizi-registration-card/${state}.html`,
    ),
    "utf8",
  );

/** Elements, attributes in name order and words, as a browser reads them. */
function tree(html: string): unknown {
  const at = document.createElement("template");
  at.innerHTML = html;
  const read = (node: Node): unknown => {
    if (node.nodeType !== Node.ELEMENT_NODE) return node.textContent;
    const element = node as Element;
    return [
      element.tagName,
      [...element.attributes]
        .map((a) => [
          a.name,
          a.name === "data-core-props" ? JSON.parse(a.value) : a.value,
        ])
        .sort(([a], [b]) => (String(a) < String(b) ? -1 : 1)),
      [...element.childNodes].map(read),
    ];
  };
  return [...at.content.childNodes].map(read);
}

vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
const error = vi.spyOn(console, "error");
afterEach(() => {
  expect(error).not.toHaveBeenCalled();
  error.mockClear();
  document.body.innerHTML = "";
});

describe("a Mzizi part in React", () => {
  test.each(Object.entries(card.states))(
    "is the Rust build: %s",
    (state, { props }) => {
      const html = renderToString(
        <MziziPart name="mzizi-registration-card" props={props} />,
      );
      expect(tree(html)).toEqual(tree(golden(state)));
    },
  );

  test("keeps what is in its slot alive", async () => {
    function Count() {
      const [n, set] = useState(0);
      return <button onClick={() => set(n + 1)}>{n}</button>;
    }
    const page = (
      <MziziPart name="card" props={{ edge: "line" }}>
        <Count />
      </MziziPart>
    );
    document.body.innerHTML = renderToString(page);
    await act(async () => hydrateRoot(document.body, page));
    const button = document.querySelector<HTMLElement>(
      '[data-slot="card"] > button',
    )!;
    await act(async () => button.click());
    expect(button.textContent).toBe("1");
  });

  test("React leaves alone what the rules changed", async () => {
    const bytes = readFileSync(
      path.join(ROOT, "components/registry/assets/mzizi-core-tickets.wasm"),
    );
    vi.stubGlobal("fetch", async () => new Response(bytes));
    vi.stubGlobal("requestIdleCallback", (then: () => void) =>
      setTimeout(then),
    );
    const tiers = [{ id: "a", name: "A", priceMinor: 1000 }];
    let again = () => {};
    function Page() {
      const [n, set] = useState(0);
      again = () => set(n + 1);
      return (
        <div data-times={n}>
          <MziziPart
            name="mzizi-registration-card"
            props={{
              tiers,
              currency: "USD",
              locale: "en-US",
              coreSrc: "/core.wasm",
            }}
          />
        </div>
      );
    }
    const at = document.body.appendChild(document.createElement("div"));
    await act(async () => createRoot(at).render(<Page />));
    setupCore();
    const more = at.querySelector<HTMLElement>('[data-on-click="add"]')!;
    await vi.waitFor(() => expect(more.hidden).toBe(false));
    more.click();
    const total = () =>
      at.querySelector('[data-slot="registration-total-amount"]')!.textContent;
    const number = at.querySelector<HTMLInputElement>('[name="quantity"]')!;
    expect([number.value, total()]).toEqual(["2", "$20.00"]);
    await act(async () => again());
    expect(at.querySelector("[data-times='1']")).not.toBeNull();
    expect([number.value, total(), more.hidden]).toEqual([
      "2",
      "$20.00",
      false,
    ]);
  });

  test("says which prop is wrong", () => {
    expect(() =>
      renderToString(<MziziPart name="card" props={{ edge: "left" }} />),
    ).toThrow('card: edge can\'t be "left"');
    error.mockClear();
  });
});
