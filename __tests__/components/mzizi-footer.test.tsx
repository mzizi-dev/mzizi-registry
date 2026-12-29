import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";

import {
  bunduAppsFor,
  FOOTER_LINK,
  MziziFooter,
  MziziFooterLanguages,
} from "@/components/registry/n7-shell/mzizi-footer";

const draw = (ui: React.ReactElement) => {
  const box = document.createElement("div");
  box.innerHTML = renderToStaticMarkup(ui);
  return box;
};
const sections = [
  { title: "Weather", links: [{ label: "Explore", href: "/explore" }] },
];

describe("MziziFooter", () => {
  it("lists every app but the invited one, and does not link the app a person is in", () => {
    const box = draw(
      <MziziFooter appName="Mukoko Weather" currentApp="weather" />,
    );
    const row = box.querySelector('[data-slot="mzizi-footer-apps"]')!;
    expect(row.querySelectorAll("li")).toHaveLength(bunduAppsFor().length);
    expect([...row.querySelectorAll("a")].map((a) => a.textContent)).toEqual([
      "News",
      "Events",
      "Kweli",
      "Lingo",
      "BushTrade",
    ]);
    expect(row.querySelector('[aria-current="true"]')!.textContent).toBe(
      "WeatherYou are here",
    );
  });

  it("moves between the apps in the same tab, with a referrer to count the move by", () => {
    const box = draw(<MziziFooter appName="Mukoko Weather" />);
    for (const a of box.querySelectorAll('[data-slot="mzizi-footer-apps"] a')) {
      expect(a.hasAttribute("target")).toBe(false);
      expect(a.hasAttribute("rel")).toBe(false);
    }
  });

  it("ends every app's columns with the same Ecosystem links, in a new tab that is announced", () => {
    const box = draw(
      <MziziFooter appName="Mukoko Weather" sections={sections} />,
    );
    const navs = [...box.querySelectorAll("nav")].map((n) =>
      n.getAttribute("aria-label"),
    );
    expect(navs).toEqual(["Mukoko apps", "Weather", "Ecosystem"]);
    const links = [...box.querySelectorAll('nav[aria-label="Ecosystem"] a')];
    expect(links).toHaveLength(5);
    for (const a of links) {
      expect(a.getAttribute("target")).toBe("_blank");
      expect(a.textContent).toContain("(opens in a new tab)");
    }
  });

  it("names the company in full and Mukoko as a link, in the reader's language", () => {
    const english = draw(<MziziFooter appName="Mukoko Kweli" year={2026} />);
    expect(english.textContent).toContain(
      "© 2026 Nyuchi Africa (Private) Limited, company number 98066A0242026. Mukoko Kweli is part of Mukoko.",
    );
    const chinese = draw(
      <MziziFooter
        appName="Mukoko Kweli"
        year={2026}
        labels={{
          apps: "Mukoko 应用",
          legal: "© {year} {app} 隶属于 {mukoko}。",
        }}
      />,
    );
    expect(chinese.textContent).toContain(
      "© 2026 Mukoko Kweli 隶属于 Mukoko。",
    );
    expect(
      chinese.querySelector('nav[aria-label="Mukoko 应用"]'),
    ).not.toBeNull();
  });

  it("writes the keys as keys, and the search's own only when the text names it", () => {
    const keys = (ui: React.ReactElement) =>
      [...draw(ui).querySelectorAll("kbd")].map((k) => k.textContent);
    expect(keys(<MziziFooter appName="Mukoko Weather" />)).toEqual([
      "Tab",
      "Shift+Tab",
      "Enter",
    ]);
    expect(
      keys(
        <MziziFooter
          appName="Mukoko Kweli"
          labels={{ keyboard: "{search} opens the search." }}
        />,
      ),
    ).toEqual(["Ctrl+K"]);
  });

  it("leaves out what an app does not have, and keeps the credits it owes", () => {
    const plain = draw(<MziziFooter appName="Mukoko Events" />);
    expect(
      plain.querySelector('[data-slot="mzizi-footer-controls"]'),
    ).toBeNull();
    expect(
      plain.querySelector('[data-slot="mzizi-footer-credits"]'),
    ).toBeNull();
    const full = draw(
      <MziziFooter
        appName="Mukoko Weather"
        credits="Weather data: ECMWF"
        languages={
          <MziziFooterLanguages
            languages={[
              { code: "en", name: "English", href: "?lang=en", current: true },
              { code: "sn", name: "ChiShona", href: "?lang=sn" },
            ]}
          />
        }
      />,
    );
    expect(full.textContent).toContain("Weather data: ECMWF");
    const shona = full.querySelector('a[lang="sn"]')!;
    expect(shona.getAttribute("href")).toBe("?lang=sn");
    expect(
      full.querySelector('a[lang="en"]')!.getAttribute("aria-current"),
    ).toBe("true");
  });

  it("gives a finger 45px", () => {
    expect(FOOTER_LINK).toContain("min-h-[45px]");
  });
});
