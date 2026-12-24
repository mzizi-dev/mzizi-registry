import * as React from "react";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, describe, expect, it, vi } from "vitest";

import {
  SettingsChoice,
  SettingsLinkRow,
  SettingsSection,
} from "@/components/registry/n2-primitives/settings-layout";
import {
  MziziProfileCard,
  profileInitials,
  useSaveProgress,
} from "@/components/registry/n13-identity/mzizi-profile-card";
import {
  AddressForm,
  AppList,
  DeviceList,
  ActivityPicker,
  InterestPicker,
  ThemeChoice,
  WelcomeStep,
} from "@/components/registry/n13-identity/mzizi-profile-parts";
import { MziziProfileTabs } from "@/components/registry/n13-identity/mzizi-profile-tabs";
import { MziziProfilePageLayout } from "@/components/registry/n13-identity/mzizi-profile-page-layout";
import { bunduAppsFor } from "@/components/registry/n7-shell/app-switcher";

const mounted: Root[] = [];
function render(ui: React.ReactElement) {
  const box = document.body.appendChild(document.createElement("div"));
  const root = createRoot(box);
  mounted.push(root);
  act(() => root.render(ui));
  return {
    box,
    rerender: (next: React.ReactElement) => act(() => root.render(next)),
  };
}
const press = (el: Element | null) =>
  act(async () => (el as HTMLElement).click());
const button = (box: Element, name: string) =>
  [...box.querySelectorAll("button")].find(
    (b) => (b.getAttribute("aria-label") ?? b.textContent) === name,
  )!;
const said = (box: Element) =>
  box.querySelector('[data-slot="save-status"]')!.textContent;
function type(input: HTMLInputElement, value: string) {
  const set = Object.getOwnPropertyDescriptor(
    HTMLInputElement.prototype,
    "value",
  )!.set!;
  act(() => {
    set.call(input, value);
    input.dispatchEvent(new Event("input", { bubbles: true }));
  });
}

afterEach(() => {
  for (const root of mounted.splice(0)) act(() => root.unmount());
  document.body.innerHTML = "";
});

describe("MziziProfileCard", () => {
  it("takes two initials, for any script and any number of names", () => {
    expect(profileInitials("Rudo Tendai Moyo")).toBe("RM");
    expect(profileInitials("  Rudo ")).toBe("R");
    expect(profileInitials("")).toBe("");
  });

  it("offers sign-in instead of a person when nobody is signed in", async () => {
    const go = vi.fn();
    const { box, rerender } = render(
      <MziziProfileCard
        name="Guest"
        photo="/someone.jpg"
        onNameSave={vi.fn()}
        onPhotoChange={vi.fn()}
        signIn={{ onSignIn: go }}
      />,
    );
    expect(box.querySelector("h1")!.textContent).toBe("You are not signed in");
    expect(box.textContent).not.toContain("Guest");
    expect(box.querySelector("img, input")).toBeNull();
    expect(button(box, "Change your name")).toBeUndefined();
    await press(button(box, "Sign in"));
    expect(go).toHaveBeenCalledOnce();

    rerender(
      <MziziProfileCard view="settings" signIn={{ href: "/sign-in" }} />,
    );
    expect(box.querySelector("h1")!.textContent).toBe("Settings");
    expect(box.querySelector('a[href="/sign-in"]')!.textContent).toBe(
      "Sign in",
    );

    rerender(<MziziProfileCard loading signIn={{ href: "/sign-in" }} />);
    expect(box.querySelector('a[href="/sign-in"]')).toBeNull();
  });

  it("forgets a half typed name when someone signs out", async () => {
    const { box, rerender } = render(
      <MziziProfileCard name="Rudo Moyo" onNameSave={vi.fn()} />,
    );
    await press(button(box, "Change your name"));
    type(box.querySelector("input")!, "Rudo Dube");
    rerender(<MziziProfileCard signIn={{ href: "/sign-in" }} />);
    rerender(<MziziProfileCard name="Tariro Ncube" onNameSave={vi.fn()} />);
    expect(box.querySelector("input")).toBeNull();
    expect(box.querySelector("h1")!.textContent).toBe("Tariro Ncube");
  });

  it("saves a changed name, and keeps the form open when that fails", async () => {
    const save = vi.fn().mockRejectedValueOnce(new Error("offline"));
    const { box } = render(
      <MziziProfileCard name="Rudo Moyo" onNameSave={save} />,
    );
    await press(button(box, "Change your name"));
    expect(button(box, "Save")).toBeUndefined();
    type(box.querySelector("input")!, "  Rudo   Dube ");
    await press(button(box, "Save"));
    expect(save).toHaveBeenCalledWith("Rudo Dube");
    expect(said(box)).toBe("Your name was not saved. Try again.");
    expect(box.querySelector("input")!.value).toContain("Dube");
    await press(button(box, "Save"));
    expect(said(box)).toBe("Saved");
    expect(box.querySelector("form")).toBeNull();
  });

  it("draws no control without its callback, and never an empty profile when the read failed", () => {
    const { box, rerender } = render(<MziziProfileCard name="Rudo Moyo" />);
    expect(box.querySelectorAll("button, a, input")).toHaveLength(0);
    rerender(<MziziProfileCard name="" failed onNameSave={() => {}} />);
    expect(box.querySelector('[role="alert"]')!.textContent).toBe(
      "Your details did not load.",
    );
    expect(button(box, "Change your name")).toBeUndefined();
  });

  it("is the same card in Settings, titled Settings, with the way back to Profile", () => {
    const { box } = render(
      <MziziProfileCard view="settings" name="Rudo Moyo" switchHref="/me" />,
    );
    expect(box.querySelector("h1")!.textContent).toBe("Settings");
    const link = box.querySelector("a")!;
    expect([link.textContent, link.getAttribute("href")]).toEqual([
      "Profile",
      "/me",
    ]);
  });
});

const TABS = [
  { id: "you", label: "You" },
  { id: "interests", label: "Interests" },
  { id: "mine", label: "My events" },
];

describe("MziziProfileTabs", () => {
  function Page() {
    const [tab, setTab] = React.useState("you");
    const [open, setOpen] = React.useState(false);
    return (
      <MziziProfileTabs
        tabs={TABS}
        activeTab={tab}
        onTabChange={setTab}
        section={
          open
            ? {
                id: "home",
                title: "Home address",
                onBack: () => setOpen(false),
              }
            : undefined
        }
      >
        {!open && (
          <SettingsLinkRow
            data-section="home"
            label="Home address"
            value="Avondale"
            onClick={() => setOpen(true)}
          />
        )}
      </MziziProfileTabs>
    );
  }
  const key = (name: string) =>
    act(
      () =>
        void document.activeElement!.dispatchEvent(
          new KeyboardEvent("keydown", { key: name, bubbles: true }),
        ),
    );

  it("moves between the tabs with the keyboard, and down into the page", () => {
    const { box } = render(<Page />);
    const chosen = () =>
      box.querySelector('[role="tab"][aria-selected="true"]')!.textContent;
    box.querySelector<HTMLElement>('[role="tab"]')!.focus();
    key("ArrowRight");
    expect(chosen()).toBe("Interests");
    key("End");
    expect(chosen()).toBe("My events");
    key("ArrowRight");
    expect(chosen()).toBe("You");
    expect(document.activeElement!.textContent).toBe("You");
    key("ArrowDown");
    expect(document.activeElement!.textContent).toContain("Home address");
  });

  it("opens a section on its title, and closes it on the row that opened it", async () => {
    const { box } = render(<Page />);
    const row = () => box.querySelector<HTMLElement>("[data-section]")!;
    row().focus();
    await press(row());
    expect(document.activeElement).toBe(box.querySelector("h2"));
    const back = box.querySelector<HTMLElement>(
      '[data-slot="profile-section-back"]',
    )!;
    expect(back.textContent).toBe("You");
    back.focus();
    await press(back);
    expect(document.activeElement).toBe(row());
  });
});

it("keeps the tab bar reachable when the address names a tab that is not there", () => {
  const { box } = render(
    <MziziProfileTabs tabs={TABS} activeTab="gone" onTabChange={() => {}} />,
  );
  expect(box.querySelector('[tabindex="0"]')!.textContent).toBe("You");
});

describe("the parts", () => {
  it("says that a list is loading or did not load, never that it is empty", () => {
    const { box, rerender } = render(<DeviceList loading />);
    expect(box.textContent).toContain("Loading. Your devices");
    rerender(<DeviceList failed />);
    expect(box.textContent).toBe("Your devices did not load.");
    rerender(<DeviceList />);
    expect(box.textContent).toContain("No other devices are signed in.");
  });

  it("offers sign-out for every device but this one", () => {
    const { box } = render(
      <DeviceList
        onSignOut={() => {}}
        devices={[
          { id: "a", name: "Phone", current: true },
          { id: "b", name: "Computer" },
        ]}
      />,
    );
    expect(
      [...box.querySelectorAll("button")].map((b) =>
        b.getAttribute("aria-label"),
      ),
    ).toEqual(["Sign out Computer"]);
  });

  it("tells the app which interest changed, and marks the chosen ones", async () => {
    const toggle = vi.fn();
    const { box } = render(
      <InterestPicker
        interests={[
          { id: "sport", label: "Sport" },
          { id: "music", label: "Music" },
        ]}
        selected={["sport"]}
        onToggle={toggle}
      />,
    );
    expect(button(box, "Sport").getAttribute("aria-pressed")).toBe("true");
    await press(button(box, "Sport"));
    await press(button(box, "Music"));
    expect(toggle.mock.calls).toEqual([
      ["sport", false],
      ["music", true],
    ]);
  });

  const LIST = [
    {
      id: "sport",
      label: "Sport",
      activities: [{ id: "football", label: "Football" }],
    },
    {
      id: "music",
      label: "Music",
      activities: [
        { id: "choir", label: "Choir" },
        { id: "marimba", label: "Marimba" },
      ],
    },
    { id: "news", label: "News", activities: [] },
  ];

  it("groups activities by chosen interest, and keeps those left over last so they can be removed", async () => {
    const toggle = vi.fn();
    const { box } = render(
      <ActivityPicker
        groups={LIST}
        interests={["sport", "news"]}
        selected={["choir"]}
        onToggle={toggle}
      />,
    );
    expect([...box.querySelectorAll("h3")].map((h) => h.textContent)).toEqual([
      "Sport",
      "Other activities you chose",
    ]);
    expect(box.textContent).not.toContain("Marimba");
    await press(button(box, "Choir"));
    expect(toggle.mock.calls).toEqual([["choir", false]]);
  });

  it("says what to do when no interest is chosen, or none has activities", () => {
    const { box, rerender } = render(
      <ActivityPicker groups={LIST} interests={[]} />,
    );
    expect(box.textContent).toContain("Choose an interest first.");
    rerender(<ActivityPicker groups={LIST} interests={["news"]} />);
    expect(box.textContent).toContain("have no activities yet");
    // Without `interests`, the groups given are the chosen ones, as in 4.56.0.
    rerender(<ActivityPicker groups={LIST} />);
    expect(box.querySelectorAll("h3")).toHaveLength(2);
  });

  it("offers sign-in above the chips, the same in both tabs, only when asked", () => {
    const { box, rerender } = render(
      <InterestPicker interests={LIST} signIn={{ href: "/sign-in" }} />,
    );
    const line = "Sign in to keep these in News, Events and Weather";
    expect(box.textContent).toContain(line);
    expect(box.querySelector("a")!.getAttribute("href")).toBe("/sign-in");
    rerender(<ActivityPicker groups={LIST} signIn={{ href: "/sign-in" }} />);
    expect(box.textContent).toContain(line);
    rerender(<InterestPicker interests={LIST} />);
    expect(box.textContent).not.toContain(line);
  });

  it("still says that a change failed when a later one is saved", async () => {
    let refuse = () => {};
    const toggle = vi
      .fn()
      .mockImplementationOnce(
        () => new Promise((_, reject) => (refuse = () => reject(new Error()))),
      );
    const { box } = render(
      <InterestPicker
        interests={[
          { id: "sport", label: "Sport" },
          { id: "music", label: "Music" },
        ]}
        onToggle={toggle}
      />,
    );
    await press(button(box, "Sport"));
    await press(button(box, "Music"));
    expect(said(box)).toBe("Saving");
    await act(async () => refuse());
    expect(said(box)).toBe("That change was not saved. Try again.");
  });

  it("leaves out a section with no rows, and does not follow a disabled link", () => {
    const { box } = render(
      <>
        <SettingsSection title="Language" rows>
          {false}
        </SettingsSection>
        <SettingsLinkRow label="Help" href="/help" disabled />
      </>,
    );
    expect(box.querySelector("section")).toBeNull();
    expect(box.querySelector("a")).toBeNull();
    expect(box.querySelector("button")!.disabled).toBe(true);
  });

  it("offers one theme and one choice at a time", async () => {
    const theme = vi.fn();
    const choice = vi.fn();
    const { box } = render(
      <>
        <ThemeChoice value="system" onValueChange={theme} />
        <SettingsChoice
          label="Who can see your profile"
          value="me"
          onValueChange={choice}
          options={[
            { value: "me", label: "Only me" },
            { value: "all", label: "Everyone" },
          ]}
        />
      </>,
    );
    await press(box.querySelector('input[value="dark"]'));
    await press(box.querySelector('input[value="all"]'));
    expect(theme).toHaveBeenCalledWith("dark");
    expect(choice).toHaveBeenCalledWith("all");
  });

  it("lists Bundu Family only for its members, and does not link the app you are in", () => {
    expect(bunduAppsFor().map((a) => a.id)).not.toContain("bundu-family");
    const { box } = render(
      <AppList apps={bunduAppsFor(["bundu-family"])} currentApp="news" />,
    );
    expect(box.querySelectorAll("li")).toHaveLength(4);
    expect(box.querySelectorAll("a")).toHaveLength(3);
    expect(box.querySelector('[aria-current="true"]')!.textContent).toContain(
      "Mukoko News",
    );
  });
});

describe("MziziProfilePageLayout", () => {
  it("draws the card it is given over the tab bar", () => {
    const { box } = render(
      <MziziProfilePageLayout
        card={<MziziProfileCard name="Rudo Moyo" />}
        tabs={TABS}
      >
        Page
      </MziziProfilePageLayout>,
    );
    expect(box.querySelectorAll("h1")).toHaveLength(1);
    expect(box.querySelectorAll('[role="tab"]')).toHaveLength(3);
  });
});

describe("the welcome step", () => {
  const field = (box: Element) =>
    box.querySelector<HTMLInputElement>('input[autocomplete="name"]')!;

  it("fills in a name that arrives late, but not over what is being typed", () => {
    const { box, rerender } = render(<WelcomeStep onDone={() => {}} />);
    rerender(<WelcomeStep name="Tariro" onDone={() => {}} />);
    expect(field(box).value).toBe("Tariro");
    act(() => {
      Object.getOwnPropertyDescriptor(
        HTMLInputElement.prototype,
        "value",
      )!.set!.call(field(box), "Tariro M");
      field(box).dispatchEvent(new Event("input", { bubbles: true }));
    });
    rerender(<WelcomeStep name="Tariro Moyo" onDone={() => {}} />);
    expect(field(box).value).toBe("Tariro M");
  });

  it("waits for a photo to open before it can be sent", async () => {
    let fail = () => {};
    vi.stubGlobal(
      "createImageBitmap",
      () => new Promise((_, no) => (fail = () => no(new Error("HEIC")))),
    );
    const onDone = vi.fn();
    const { box } = render(<WelcomeStep name="Tariro" onDone={onDone} />);
    const file = box.querySelector<HTMLInputElement>('input[type="file"]')!;
    Object.defineProperty(file, "files", {
      value: [new File(["x"], "a.heic")],
    });
    await act(async () => {
      file.dispatchEvent(new Event("change", { bubbles: true }));
    });
    expect(button(box, "Continue").disabled).toBe(true);
    await act(async () => fail());
    expect(button(box, "Continue").disabled).toBe(false);
    vi.unstubAllGlobals();
  });

  it("says when a photo cannot be opened, and does not send it", async () => {
    vi.stubGlobal("createImageBitmap", () => Promise.reject(new Error("HEIC")));
    const onDone = vi.fn();
    const { box } = render(<WelcomeStep name="Tariro" onDone={onDone} />);
    const file = box.querySelector<HTMLInputElement>('input[type="file"]')!;
    Object.defineProperty(file, "files", {
      value: [new File(["x"], "a.heic")],
    });
    await act(async () => {
      file.dispatchEvent(new Event("change", { bubbles: true }));
    });
    expect(box.querySelector('[role="alert"]')!.textContent).toContain(
      "could not be opened",
    );
    await act(async () => box.querySelector("form")!.requestSubmit());
    expect(onDone).toHaveBeenCalledWith({ name: "Tariro", photo: undefined });
    vi.unstubAllGlobals();
  });
});

it("moves along the tabs from the first one when the address names none", () => {
  const onTabChange = vi.fn();
  const { box } = render(
    <MziziProfileTabs
      tabs={["a", "b", "c"].map((id) => ({ id, label: id }))}
      activeTab="nothing"
      onTabChange={onTabChange}
    />,
  );
  const first = box.querySelector<HTMLElement>('[role="tab"]')!;
  first.focus();
  for (const key of ["ArrowRight", "ArrowLeft"])
    act(
      () =>
        void first.dispatchEvent(
          new KeyboardEvent("keydown", { key, bubbles: true }),
        ),
    );
  expect(onTabChange.mock.calls).toEqual([["b"], ["c"]]);
});

it("keeps saying that a change is on its way until it is done", async () => {
  let done = () => {};
  let hook!: ReturnType<typeof useSaveProgress>;
  const Probe = () => {
    hook = useSaveProgress();
    return null;
  };
  render(<Probe />);
  act(() => {
    void hook.run(() => new Promise<void>((ok) => (done = ok)), "Saved", "Not");
  });
  act(() => hook.clear());
  expect(hook.saving).toBe(true);
  await act(async () => done());
  expect(hook.progress?.text).toBe("Saved");
  act(() => hook.clear());
  expect(hook.progress).toBeUndefined();
});

it("shows the address as the app kept it, and offers no second save", async () => {
  const onSave = vi.fn();
  const form = (value: string) => (
    <AddressForm label="Home address" value={value} onSave={onSave} />
  );
  const { box, rerender } = render(form(""));
  const input = box.querySelector("input")!;
  type(input, "12 Foo");
  await press(button(box, "Save"));
  expect(onSave).toHaveBeenCalledWith("12 Foo");
  rerender(form("12 Foo, Harare"));
  expect(input.value).toBe("12 Foo, Harare");
  expect(button(box, "Save")).toBeUndefined();
  type(input, "34 Bar");
  rerender(form("56 Baz"));
  expect(input.value).toBe("34 Bar");
});

it("keeps an address that was not saved when the app's value changes", async () => {
  const onSave = vi.fn(() => Promise.reject(new Error("offline")));
  const form = (value: string) => (
    <AddressForm label="Home address" value={value} onSave={onSave} />
  );
  const { box, rerender } = render(form("1 Old"));
  const input = box.querySelector("input")!;
  type(input, "12 Foo");
  await press(button(box, "Save"));
  rerender(form("2 Other"));
  expect(input.value).toBe("12 Foo");
});
