/**
 * `app-nav.ts` and `mzizi-identity.ts` have the same rules as the Rust core, for the
 * builds that draw with TypeScript. Here they answer the questions the Rust tests are
 * held to (`mzizi-rs/crates/mzizi-core/tests/cases.rs` writes them), so the two can't
 * drift apart.
 */
import { describe, expect, test } from "vitest";

import {
  containsHref,
  countText,
  currentHref,
  currentView,
  groupNav,
  type NavEntry,
  type NavGroup,
  type NavItem,
  searchNav,
} from "@/components/registry/n7-shell/app-nav";
import {
  activityGroups,
  canSeeProfile,
  type IdentityActivityGroup,
  isChild,
  type PersonName,
  personName,
  profileInitials,
  type ProfileViewer,
  type ProfileVisibility,
  profileVisibility,
  withChoice,
} from "@/components/registry/n13-identity/mzizi-identity";
import { cases as people } from "../fixtures/core/person.cases.json";
import { cases as places } from "../fixtures/core/places.cases.json";

/** The questions that have an answer. What a wrong prop is told is Rust's own. */
const answered = <Case extends { say: string }>(cases: unknown) =>
  (cases as (Case & { output: { error?: string } })[])
    .filter((c) => !c.output.error)
    .map((c) => [c.say, c] as const);

interface ShownPlace {
  label: string;
  current: boolean;
  open: boolean;
  count: string | null;
  children: ShownPlace[];
}
interface PlacesCase {
  say: string;
  input: {
    props: {
      path: string;
      current?: string;
      views?: boolean;
      groups?: NavGroup[];
      entries?: NavEntry[];
      items?: NavItem[];
      order?: string[];
    };
  };
  output: {
    view: {
      current: string | null;
      groups: { label: string | null; items: ShownPlace[] }[];
      found: { label: string; group: string | null }[];
    };
    state: { query: string };
  };
}
interface Choices {
  interests?: string[];
  activities?: string[];
}
interface PersonCase {
  say: string;
  input: {
    props: PersonName &
      Choices & {
        birthdate?: string;
        today?: string;
        child?: boolean;
        visibility?: string;
        whenUnset?: ProfileVisibility;
        viewer?: ProfileViewer;
        list?: IdentityActivityGroup[];
      };
    state?: Choices;
    action?: { do: "interest" | "activity"; value: string; on: boolean };
  };
  output: {
    view: {
      name: string;
      initials: string;
      child: boolean | null;
      visibility: ProfileVisibility | null;
      canSee: boolean | null;
      groups: string[];
      others: string[];
    };
    state: Required<Choices>;
  };
}

describe("app-nav.ts gives the core's answers", () => {
  const groupsOf = ({ groups, entries, items, order }: PlacesCase["input"]["props"]): NavGroup[] =>
    groups ?? (entries ? groupNav(entries, order) : [{ items: items ?? [] }]);

  test.each(answered<PlacesCase>(places))("%s", (_, { input, output }) => {
    const { props } = input;
    const groups = groupsOf(props);
    const url = new URL(props.path, "https://app.example");
    const current =
      props.current ??
      (props.views
        ? currentView(
            url,
            groups.flatMap((g) => g.items.map((i) => i.href)),
          )
        : currentHref(props.path, groups));
    expect(current).toBe(output.view.current);

    const show = (item: NavItem): unknown => ({
      label: item.label,
      current: !item.locked && item.href === current,
      open: !item.locked && containsHref(item, current),
      count: item.count ? countText(item.count) : null,
      children: item.locked ? [] : (item.children ?? []).map(show),
    });
    const shown = (item: ShownPlace): unknown => ({
      label: item.label,
      current: item.current,
      open: item.open,
      count: item.count,
      children: item.children.map(shown),
    });
    expect(groups.map((g) => [g.label ?? null, g.items.map(show)])).toEqual(
      output.view.groups.map((g) => [g.label, g.items.map(shown)]),
    );

    expect(searchNav(groups, output.state.query).map((i) => [i.label, i.group ?? null])).toEqual(
      output.view.found.map((i) => [i.label, i.group]),
    );
  });
});

describe("mzizi-identity.ts gives the core's answers", () => {
  test.each(answered<PersonCase>(people))("%s", (_, { input, output }) => {
    const { props, state, action } = input;
    const { view } = output;
    const name = personName(props);
    expect([name, profileInitials(name)]).toEqual([view.name, view.initials]);

    const child = isChild(props.birthdate, new Date(`${props.today ?? "2027-01-01"}T00:00:00Z`));
    expect(child ?? null).toBe(view.child);

    if (props.whenUnset) {
      const open = profileVisibility(props.visibility, {
        child: child ?? props.child!,
        whenUnset: props.whenUnset,
      });
      expect(open).toBe(view.visibility);
      expect(canSeeProfile(open, props.viewer ?? "anyone")).toBe(view.canSee);
    }

    const chosen = {
      interest: (state ?? props).interests ?? [],
      activity: (state ?? props).activities ?? [],
    };
    if (action) {
      chosen[action.do] = withChoice(chosen[action.do], action.value, action.on);
    }
    expect(output.state).toEqual({ interests: chosen.interest, activities: chosen.activity });
    const { groups, others } = activityGroups(props.list ?? [], chosen.interest, chosen.activity);
    expect([groups.map((g) => g.id), others.map((a) => a.id)]).toEqual([view.groups, view.others]);
  });
});
