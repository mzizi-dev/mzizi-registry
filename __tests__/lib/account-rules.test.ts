/**
 * The account family has the same rules in Rust and in TypeScript. Here the
 * TypeScript answers the questions the Rust tests are held to
 * (`mzizi-rs/crates/mzizi-core/tests/account.rs` writes the answers), so the two
 * can't drift apart.
 */
import { describe, expect, test } from "vitest";

import { areasOf } from "@/components/registry/n3-brand/address-areas";
import {
  type ClientHints,
  deviceLabel,
  parseUserAgent,
  webPlatform,
} from "@/components/registry/n3-brand/device-info";
import { activityGroups } from "@/components/registry/n3-brand/mzizi-identity";
import {
  isActivityId,
  isInterestId,
  SHARED_INTERESTS,
} from "@/components/registry/n3-brand/shared-interests";
import {
  type Ask,
  backTo,
  type Grant,
  grantFor,
  isOrigin,
  isVerifier,
  readAsk,
  redeem,
} from "@/components/registry/n4-safety/server-account-handover";
import { cases as addresses } from "../fixtures/account/address.cases.json";
import { cases as devices } from "../fixtures/account/device.cases.json";
import { cases as handovers } from "../fixtures/account/handover.cases.json";
import { interests } from "../fixtures/account/interests.cases.json";

interface Case<Input> {
  say: string;
  input: Input;
  output: unknown;
}
const named = <Input>(cases: unknown) =>
  (cases as Case<Input>[]).map((c) => [c.say, c] as const);

describe("the shared interests", () => {
  test("the list is the one every app shows", () => {
    expect(SHARED_INTERESTS).toEqual(interests);
  });

  test("no id is used twice in one list", () => {
    const ids = SHARED_INTERESTS.map((i) => i.id);
    const activities = SHARED_INTERESTS.flatMap((i) =>
      i.activities.map((a) => a.id),
    );
    expect(new Set(ids).size).toBe(ids.length);
    expect(new Set(activities).size).toBe(activities.length);
  });

  test("an activity is not an interest, and an id that is gone is neither", () => {
    expect(isInterestId("technology")).toBe(true);
    expect(isActivityId("technology")).toBe(false);
    expect(isActivityId("drone-flying")).toBe(true);
    expect(isInterestId("gone") || isActivityId("gone")).toBe(false);
  });

  test("it goes straight into the rules of an Activities page", () => {
    const shown = activityGroups(
      SHARED_INTERESTS,
      ["technology", "crypto-web3"],
      ["mining"],
    );
    expect(shown.groups.map((g) => g.id)).toEqual(["technology"]);
    expect(shown.others).toEqual([{ id: "mining", label: "Mining" }]);
  });
});

describe("a device", () => {
  test.each(named<{ userAgent: string; hints?: ClientHints }>(devices))(
    "%s",
    (_say, { input, output }) => {
      const device = parseUserAgent(input.userAgent, input.hints);
      expect({
        ...device,
        label: deviceLabel(device),
        webPlatform: webPlatform(device),
      }).toEqual(output);
    },
  );
});

describe("the area of an address", () => {
  test.each(named<string>(addresses))("%s", (_say, { input, output }) => {
    expect(areasOf(input)).toEqual(output);
  });
});

describe("a sign-in handed over", () => {
  interface Input {
    ask?: Ask;
    grant?: {
      ask: Ask;
      who: Record<"accessToken" | "id" | "email", string> & {
        firstName: string;
        lastName: string;
      };
      now: number;
    };
    redeem?: { grant: Grant; challenge: string; now: number };
    verifier?: string;
    origin?: string;
  }
  const ask = ({ site, state, challenge }: Ask) =>
    readAsk(new URLSearchParams({ site, state, code_challenge: challenge }), [
      "https://account.example.org",
      "",
      "http://plain.example.org",
    ]);
  const APP = "https://app.example.org";
  const answer = ({
    origin,
    verifier,
    redeem: back,
    grant,
    ...input
  }: Input) => {
    if (origin !== undefined) return isOrigin(origin);
    if (verifier !== undefined) return isVerifier(verifier);
    if (back) return redeem(back.grant, back.challenge, back.now * 1000);
    if (grant) {
      const { accessToken, ...user } = grant.who;
      return grantFor(ask(grant.ask)!, { accessToken, user }, grant.now * 1000);
    }
    const asked = ask(input.ask!);
    return asked && [backTo(asked, APP, null), backTo(asked, APP, "c0de")];
  };
  test.each(named<Input>(handovers))("%s", (_say, { input, output }) => {
    expect(answer(input)).toEqual(output);
  });
});
