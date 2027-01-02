/**
 * The builds that draw with TypeScript say what the Rust core says: the addresses, the apps, the
 * words, the error pages, the connection's words, the badges and where a key moves among tabs. Here
 * they answer the questions the Rust tests are held to (`mzizi-rs/crates/mzizi-core/tests/cases.rs`
 * writes them), so the two can't drift apart.
 */
import { type ComponentProps, createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, test } from "vitest";

import {
  fillWords,
  PROFILE_WORDS,
} from "@/components/registry/n3-brand/mzizi-profile-words";
import { MziziVerifiedBadge } from "@/components/registry/n3-brand/mzizi-verified-badge";
import { withParams } from "@/components/registry/n4-safety/server-table";
import {
  CONNECTION_WORDS,
  ERROR_PAGES,
  type ErrorPageCode,
} from "@/components/registry/n5-resilience/mzizi-status-words";
import { bunduAppsFor } from "@/components/registry/n7-shell/mzizi-footer";
import { nextTab } from "@/components/registry/n7-shell/shell-parts";
import { cases as address } from "../fixtures/core/address.cases.json";
import { cases as apps } from "../fixtures/core/apps.cases.json";
import { cases as connection } from "../fixtures/core/connection.cases.json";
import { cases as fault } from "../fixtures/core/fault.cases.json";
import { cases as tabs } from "../fixtures/core/tabs.cases.json";
import { cases as trust } from "../fixtures/core/trust.cases.json";
import { cases as words } from "../fixtures/core/words.cases.json";

interface Case {
  say: string;
  input: {
    props: Record<string, unknown>;
    state?: { focus: string };
    action?: { do: string; value?: string };
  };
  output: {
    error?: string;
    view: Record<string, unknown>;
    state?: { focus: string };
  };
}
const answered = (cases: unknown, of: (c: Case) => boolean = () => true) =>
  (cases as Case[])
    .filter((c) => !c.output.error && of(c))
    .map((c) => [c.say, c] as const);

describe("withParams gives the core's addresses", () => {
  // `withParams` is given a URL and answers with its path, so an address with a host is Rust's own.
  test.each(
    answered(address, (c) => String(c.input.props.address).startsWith("/")),
  )("%s", (_, { input, output }) => {
    const at = new URL(String(input.props.address), "https://app.example");
    expect(withParams(at, input.props.changes as Record<string, string>)).toBe(
      output.view.address,
    );
  });
});

describe("the list of apps is the core's", () => {
  test.each(answered(apps))("%s", (_, { input, output }) => {
    const shown = bunduAppsFor((input.props.memberOf as string[]) ?? []);
    const all = output.view.apps as {
      id: string;
      name: string;
      href: string;
      tone: string;
    }[];
    expect(
      shown.map(({ id, name, href, tone }) => ({ id, name, href, tone })),
    ).toEqual(
      all.map(({ id, name, href, tone }) => ({ id, name, href, tone })),
    );
  });
});

describe("the profile's words are the core's", () => {
  test("each word, in English", () => {
    expect(answered(words)[0]![1].output.view.words).toEqual(PROFILE_WORDS);
  });
  test.each(answered(words, (c) => Boolean(c.input.props.values)))(
    "%s",
    (_, { input, output }) => {
      expect(
        fillWords(
          String(input.props.text),
          input.props.values as Record<string, string>,
        ),
      ).toBe(output.view.said);
    },
  );
});

describe("the words for a failure are the core's", () => {
  test.each(answered(fault))("%s", (_, { output: { view } }) => {
    const code = (
      view.code === "offline" ? "offline" : Number(view.code)
    ) as ErrorPageCode;
    const { icon, title, message } = ERROR_PAGES[code];
    expect({ icon, title, message }).toEqual({
      icon: view.icon,
      title: view.title,
      message: view.message,
    });
  });
  const own = answered(
    connection,
    (c) => c.output.view.shown === true && !c.input.props.message,
  );
  test.each(own)("connection: %s", (_, { output: { view } }) => {
    const { icon, message } =
      CONNECTION_WORDS[view.state as keyof typeof CONNECTION_WORDS];
    expect({ icon, text: message }).toEqual({
      icon: view.icon,
      text: view.text,
    });
  });
});

describe("the verified badge says what the core says", () => {
  test.each(answered(trust))("%s", (_, { input, output }) => {
    const { via, checked, sourceNames, ...props } = input.props as Record<
      string,
      unknown
    > & {
      sourceNames?: { id: string; name: string }[];
    };
    const given = {
      ...props,
      ...(via || checked ? { provenanceWords: { via, checked } } : {}),
      ...(sourceNames
        ? {
            sourceNames: Object.fromEntries(
              sourceNames.map((s) => [s.id, s.name]),
            ),
          }
        : {}),
    } as unknown as ComponentProps<typeof MziziVerifiedBadge>;
    const page = new DOMParser().parseFromString(
      renderToStaticMarkup(createElement(MziziVerifiedBadge, given)),
      "text/html",
    );
    // Rust has the months of English only, and writes the day as 2026-09-04 in any other language.
    const line = (text: string | null) =>
      text && !String(props.locale ?? "en").startsWith("en")
        ? text.slice(0, text.indexOf(" 2026"))
        : text;
    const marks = [
      ...page.querySelectorAll('[data-slot="mzizi-verified-badge"]'),
    ];
    expect(
      marks.map((m) => [
        m.getAttribute("aria-label"),
        line(m.getAttribute("aria-description")),
      ]),
    ).toEqual(
      (output.view.marks as { spoken: string; origin: string | null }[]).map(
        (m) => [m.spoken, line(m.origin)],
      ),
    );
  });
});

describe("nextTab moves as the core does", () => {
  const keyed = answered(
    tabs,
    (c) => c.input.action?.do === "key" && c.input.action.value !== "Enter",
  );
  test.each(keyed)("%s", (_, { input, output }) => {
    const all = input.props.tabs as { id: string; disabled?: boolean }[];
    const at = all.findIndex((t) => t.id === input.state?.focus);
    const to = nextTab(
      all.map((t) => t.disabled === true),
      at,
      input.action!.value!,
      {
        vertical: input.props.vertical === true,
        rtl: input.props.rtl === true,
      },
    );
    expect(all[to ?? at]?.id ?? null).toBe(output.state!.focus);
  });
});
