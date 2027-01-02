/**
 * What the page script does for any part, with rules made up here: a picture that does not come, and
 * a part that an app put inside another.
 */
import { beforeEach, describe, expect, test, vi } from "vitest";

import {
  type Action,
  type Core,
  setupCore,
} from "@/components/registry/n2-primitives/mzizi-core";

type Input = { state?: string[]; action?: Action };

/** Every action each part was given, by its name. */
let asked: Record<string, Action[]>;

/** A module whose parts only keep what they were told. */
function core(): Core {
  const memory = { buffer: new ArrayBuffer(65536) };
  return {
    memory,
    alloc: () => 0,
    done: () => {},
    step: (at, len, name) => {
      const read = (from: number, size: number) =>
        new TextDecoder().decode(new Uint8Array(memory.buffer, from, size));
      const part = read(at, name);
      const { state = [], action } = JSON.parse(
        read(at + name, len - name),
      ) as Input;
      if (action) (asked[part] ??= []).push(action);
      const now = action ? [...state, action.do] : state;
      const answer = {
        view: { said: now.join(" ") },
        state: now,
        event: null,
        say: null,
      };
      const text = new TextEncoder().encode(JSON.stringify(answer));
      new DataView(memory.buffer).setUint32(at, text.length, true);
      new Uint8Array(memory.buffer, at + 4, text.length).set(text);
      return at;
    },
  };
}

const part = (name: string, inside: string) =>
  `<div data-core="${name}" data-core-src="/${name}.wasm"><p data-bind="text:said"></p>${inside}<i data-live hidden></i></div>`;

async function page(html: string) {
  document.body.innerHTML = html;
  setupCore();
  await vi.waitFor(() =>
    expect(document.querySelector("[data-live]")).toBeNull(),
  );
}

beforeEach(() => {
  asked = {};
  vi.stubGlobal("fetch", async () => new Response(new Uint8Array()));
  vi.stubGlobal("requestIdleCallback", (run: () => void) => setTimeout(run));
  vi.spyOn(WebAssembly, "instantiate").mockImplementation((async () => ({
    instance: { exports: core() },
  })) as never);
});

describe("a picture that does not come", () => {
  const picture = (src = "/a.jpg") =>
    `<img alt="" src="${src}" data-on-error="gone" data-value="1">`;

  test("does what it says, with its value, and once for each address", async () => {
    await page(part("album", picture()));
    const img = document.querySelector("img")!;
    for (const _ of [1, 2]) img.dispatchEvent(new Event("error"));
    expect(asked.album).toEqual([{ do: "gone", value: "1" }]);
    expect(document.querySelector("p")!.textContent).toBe("gone");
    img.src = "/b.jpg";
    img.dispatchEvent(new Event("error"));
    expect(asked.album).toHaveLength(2);
  });

  test("says it at the start where it failed before its rules were here", async () => {
    vi.spyOn(HTMLImageElement.prototype, "complete", "get").mockReturnValue(
      true,
    );
    const decode = vi.fn(async function (this: HTMLImageElement) {
      if (this.src.endsWith("/a.jpg")) throw new Error("it did not come");
    });
    HTMLImageElement.prototype.decode = decode;
    await page(part("early", picture() + picture("/here.jpg")));
    await vi.waitFor(() =>
      expect(asked.early).toEqual([{ do: "gone", value: "1" }]),
    );
    expect(decode).toHaveBeenCalledTimes(2);
  });
});

describe("a part inside another", () => {
  test("answers for itself, and the one around it does not hear it", async () => {
    const button = (name: string) =>
      `<button type="button" data-on-click="${name}" data-key="Enter">${name}</button>`;
    await page(part("outer", button("out") + part("inner", button("in"))));
    const [outer, inner] = document.querySelectorAll("button");
    inner!.click();
    expect(asked).toEqual({ inner: [{ do: "in", value: "" }] });
    outer!.click();
    expect(asked.outer).toEqual([{ do: "out", value: "" }]);
    expect(
      [...document.querySelectorAll("p")].map((p) => p.textContent),
    ).toEqual(["out", "in"]);
  });
});
