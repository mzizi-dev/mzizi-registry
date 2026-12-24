import { describe, expect, it } from "vitest";
import {
  activityGroups,
  canSeeProfile,
  isChild,
  personName,
  profileInitials,
  profileVisibility,
  withChoice,
} from "@/components/registry/n13-identity/mzizi-identity";

describe("names", () => {
  it("shows one name: the full name wins over its parts", () => {
    expect(
      personName({ name: " Rudo  Moyo ", givenName: "R", familyName: "M" }),
    ).toBe("Rudo Moyo");
    expect(personName({ givenName: "Rudo", familyName: null })).toBe("Rudo");
    expect(personName({ name: "  " })).toBe("");
    expect(profileInitials("Rudo Tendai Moyo")).toBe("RM");
  });
});

describe("who can see a profile", () => {
  const adult = { child: false, whenUnset: "private" } as const;
  const child = { child: true, whenUnset: "public" } as const;

  it("never makes a child public, whatever was chosen or left unset", () => {
    expect(profileVisibility("public", child)).toBe("connections");
    expect(profileVisibility(null, child)).toBe("connections");
    expect(profileVisibility("private", child)).toBe("private");
  });

  it("follows the choice, the service when nothing was chosen, and hides what it does not know", () => {
    expect(profileVisibility("public", adult)).toBe("public");
    expect(profileVisibility("", adult)).toBe("private");
    expect(
      profileVisibility("followers", { ...adult, whenUnset: "public" }),
    ).toBe("private");
  });

  it("always lets a person see their own", () => {
    expect(canSeeProfile("private", "self")).toBe(true);
    expect(canSeeProfile("private", "connection")).toBe(false);
    expect(canSeeProfile("connections", "connection")).toBe(true);
    expect(canSeeProfile("connections", "anyone")).toBe(false);
    expect(canSeeProfile("public", "anyone")).toBe(true);
  });

  it("counts someone as a child until the day they turn 18", () => {
    expect(isChild("2008-12-25", new Date("2026-12-24T23:00:00Z"))).toBe(true);
    expect(isChild("2008-12-25", new Date("2026-12-25T00:00:00Z"))).toBe(false);
    expect(isChild("2008-02-30", new Date("2026-12-24"))).toBeUndefined();
    expect(isChild(undefined, new Date())).toBeUndefined();
  });
});

describe("choices", () => {
  it("changes one id and leaves the rest", () => {
    expect(withChoice(["a", "b"], "c", true)).toEqual(["a", "b", "c"]);
    expect(withChoice(["a", "b"], "a", true)).toEqual(["a", "b"]);
    expect(withChoice(["a", "b"], "a", false)).toEqual(["b"]);
  });

  it("does not repeat an activity that sits under two interests", () => {
    const walk = { id: "walk", label: "Walking" };
    const list = [
      { id: "x", label: "X", activities: [walk] },
      { id: "y", label: "Y", activities: [walk] },
    ];
    expect(activityGroups(list, ["x"], ["walk"]).others).toEqual([]);
    expect(activityGroups(list, [], ["walk"]).others).toEqual([walk]);
  });
});
