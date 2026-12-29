import * as React from "react";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, describe, expect, it } from "vitest";

import {
  DeviceList,
  ThemeChoice,
} from "@/components/registry/n13-identity/mzizi-profile-parts";
import {
  PROFILE_WORDS,
  ProfileWordsProvider,
  fillWords,
} from "@/components/ui/mzizi-profile-words";

const mounted: Root[] = [];
function text(ui: React.ReactElement) {
  const box = document.body.appendChild(document.createElement("div"));
  const root = createRoot(box);
  mounted.push(root);
  act(() => root.render(ui));
  return box.textContent;
}
afterEach(() => {
  for (const root of mounted.splice(0)) act(() => root.unmount());
  document.body.replaceChildren();
});

describe("the words of the profile pages", () => {
  it("are English until a page gives its own", () => {
    expect(
      text(<DeviceList devices={[]} onSignOut={async () => {}} />),
    ).toContain(PROFILE_WORDS.devicesEmpty);
  });

  it("change with the page's language, and stay English where a word is left out", () => {
    const shown = text(
      <ProfileWordsProvider
        words={{ devicesEmpty: "Hapana mamwe madivayisi.", themeDark: "" }}
      >
        <DeviceList devices={[]} onSignOut={async () => {}} />
        <ThemeChoice value="dark" onValueChange={() => {}} />
      </ProfileWordsProvider>,
    );
    expect(shown).toContain("Hapana mamwe madivayisi.");
    expect(shown).toContain("Dark");
  });

  it("put a name anywhere in the sentence, and leave an unknown gap as it is", () => {
    expect(fillWords("Budisa {name} ipapo", { name: "Pixel" })).toBe(
      "Budisa Pixel ipapo",
    );
    expect(fillWords("{other} {name}", { name: "$&" })).toBe("{other} $&");
  });

  it("are never empty", () => {
    for (const word of Object.values(PROFILE_WORDS))
      expect(word.trim()).not.toBe("");
  });
});
