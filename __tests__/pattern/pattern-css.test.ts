/**
 * The pattern stylesheets (issue #708, pattern PR), held to the owner's rules:
 *
 *   tokens.css     values only: custom properties under :root, [data-theme="dark"] and the
 *                  colour-scheme query. No other selector, no rule, no Tailwind.
 *   floor.css      the identity-neutral minimums. Reads only tokens.css variables, sets no
 *                  colour, radius, font, padding or identity-bearing value.
 *   mzizi-theme.css  targets the button's attributes only, and reads only tokens.css variables.
 *   mzizi-profile.css  targets the profile and settings pages' data-slot names, and reads only
 *                  tokens.css variables. mzizi-tv-nav.css, mzizi-tv-settings.css, mzizi-reading-page.css,
 *                  card-deck.css, mzizi-workspace.css, mzizi-page.css, mzizi-sidebar.css,
 *                  mzizi-navigation.css, mzizi-payment.css and mzizi-map.css do the same.
 *
 * And the Bundu floor the sizes must keep, resolved from tokens.css: 45px hit region on touch, 24px on a
 * desktop with a fine pointer; the three control heights in the contract (49/56, 36/40, 32).
 */
import { readdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { describe, expect, test } from "vitest";
import { registryFile } from "../helpers/registry-file";

const DIR = path.resolve(__dirname, "../../styles/pattern");
const read = (f: string) => readFileSync(path.join(DIR, f), "utf8");

/** Top-level rules of a stylesheet: prelude and body, comments removed. */
function rules(css: string): { prelude: string; body: string }[] {
  const src = css.replace(/\/\*[\s\S]*?\*\//g, "");
  const out: { prelude: string; body: string }[] = [];
  let depth = 0;
  let boundary = 0;
  let open = -1;
  for (let i = 0; i < src.length; i += 1) {
    const c = src[i];
    if (c === "{") {
      if (depth === 0) open = i;
      depth += 1;
    } else if (c === "}") {
      depth -= 1;
      if (depth === 0) {
        out.push({
          prelude: src.slice(boundary, open).trim(),
          body: src.slice(open + 1, i),
        });
        boundary = i + 1;
      }
    } else if (c === ";" && depth === 0) boundary = i + 1;
  }
  return out;
}

/** Declarations (`prop: value`) of a body, at its own level. */
function declarations(body: string): { prop: string; value: string }[] {
  const out: { prop: string; value: string }[] = [];
  let depth = 0;
  let cur = "";
  for (const ch of body) {
    if (ch === "{") depth += 1;
    if (ch === "}") depth -= 1;
    if (depth === 0 && ch === ";") {
      const m = /^\s*([a-z-]+|--[\w-]+)\s*:\s*([\s\S]*)$/i.exec(cur);
      if (m) out.push({ prop: m[1]!, value: m[2]!.trim() });
      cur = "";
    } else if (depth === 0) cur += ch;
  }
  return out;
}

const tokens = read("tokens.css");
const floor = read("floor.css");
const theme = read("mzizi-theme.css");
const profile = read("mzizi-profile.css");

describe("tokens.css is values only", () => {
  test("every rule is :root, [data-theme=dark], or a colour-scheme or size query of :root", () => {
    for (const r of rules(tokens)) {
      const sel = r.prelude;
      if (sel === ":root" || sel === '[data-theme="dark"]') continue;
      if (sel === "@media (prefers-color-scheme: dark)") {
        const inner = rules(r.body);
        // scoped to a page with no data-theme, so an explicit data-theme always wins
        expect(inner.map((x) => x.prelude)).toEqual([
          ":root:not([data-theme])",
        ]);
        continue;
      }
      expect(sel, `unexpected rule ${sel}`).toMatch(/^@media \(/);
      const inner = rules(r.body);
      // what a device asks for holds in both themes, so it is set on each theme's own rule
      if (/prefers-(contrast|reduced-transparency)/.test(sel)) {
        expect(inner.map((x) => x.prelude)).toEqual([
          ':root, [data-theme="dark"], :root:not([data-theme])',
        ]);
        continue;
      }
      expect(
        inner.map((x) => x.prelude),
        `inside ${sel}`,
      ).toEqual([":root"]);
    }
  });

  test("every declaration is a custom property, and no brand block or Tailwind rule is left", () => {
    for (const r of rules(tokens)) {
      for (const d of declarations(r.body))
        expect(d.prop.startsWith("--"), `${d.prop}`).toBe(true);
      for (const inner of rules(r.body))
        for (const d of declarations(inner.body))
          expect(d.prop.startsWith("--")).toBe(true);
    }
    expect(tokens).not.toMatch(/data-brand|@theme|@import|@layer|@utility/);
  });
});

/** The custom properties a stylesheet defines, by name. */
/** Whether the property is the sheet's own: it has the value from the sheet and not from tokens.css. */
const sets = (css: string, name: string) =>
  !defined(tokens).has(name) && defined(css).has(name);

function defined(css: string): Set<string> {
  const names = new Set<string>();
  for (const r of rules(css)) {
    for (const d of declarations(r.body))
      if (d.prop.startsWith("--")) names.add(d.prop);
    for (const inner of rules(r.body))
      for (const d of declarations(inner.body))
        if (d.prop.startsWith("--")) names.add(d.prop);
  }
  return names;
}

describe("floor.css reads only tokens.css and sets no identity", () => {
  const TOKENS = defined(tokens);
  const ALLOWED = new Set([
    "position",
    "min-height",
    "content",
    "top",
    "left",
    "width",
    "height",
    "transform",
    "outline",
    "outline-offset",
    "transition",
    "color-scheme",
  ]);

  test("only the minimums are declared", () => {
    const props = new Set<string>();
    for (const r of rules(floor)) {
      for (const d of declarations(r.body)) props.add(d.prop);
      for (const inner of rules(r.body))
        for (const d of declarations(inner.body)) props.add(d.prop);
    }
    expect([...props].filter((p) => !ALLOWED.has(p))).toEqual([]);
  });

  test("it reads only custom properties that tokens.css defines", () => {
    for (const v of floor.matchAll(/var\((--[\w-]+)/g))
      expect(TOKENS.has(v[1]!), v[1]).toBe(true);
  });

  test("the browser draws its own controls for the theme the page is in", () => {
    const scheme = (theme: string) =>
      rules(floor).find((r) => r.prelude === theme)?.body;
    expect(scheme(":root")).toContain("color-scheme: light");
    expect(scheme('[data-theme="dark"]')).toContain("color-scheme: dark");
    expect(scheme("@media (prefers-color-scheme: dark)")).toMatch(
      /:root:not\(\[data-theme\]\) \{ color-scheme: dark/,
    );
  });

  test("it carries no colour literal", () => {
    expect(floor).not.toMatch(
      /#[0-9a-f]{3,8}\b|rgb\(|hsl\(|oklab\(|color-mix\(/i,
    );
  });
});

describe("every pattern stylesheet", () => {
  // An app with no Tailwind has tokens.css and nothing else, so a name from elsewhere draws nothing.
  const sheets = readdirSync(DIR).filter((f) => f.endsWith(".css"));
  test.each(sheets)(
    "%s reads only values that tokens.css or the sheet sets, or says what to use instead",
    (f) => {
      const css = read(f).replace(/\/\*[\s\S]*?\*\//g, "");
      const known = new Set(
        [...`${tokens}${css}`.matchAll(/(--[\w-]+)\s*:/g)].map((m) => m[1]),
      );
      const bare = [...css.matchAll(/var\(\s*(--[\w-]+)\s*\)/g)].map(
        (m) => m[1],
      );
      // `var(--a, var(--b))` may end on a name an app brings.
      const ends = new Set(
        [
          ...css.matchAll(/var\(\s*--[\w-]+\s*,\s*var\(\s*(--[\w-]+)\s*\)/g),
        ].map((m) => m[1]),
      );
      expect(bare.filter((n) => !known.has(n) && !ends.has(n))).toEqual([]);
    },
  );
});

describe("mzizi-theme.css targets the button's attributes", () => {
  test("every rule is keyed on the button's data-slot", () => {
    for (const r of rules(theme))
      expect(r.prelude, r.prelude).toMatch(/^\[data-slot="button"\]/);
  });

  test("it reads only custom properties that tokens.css defines", () => {
    const TOKENS = defined(tokens);
    for (const v of theme.matchAll(/var\((--[\w-]+)/g))
      expect(TOKENS.has(v[1]!), v[1]).toBe(true);
  });
});

describe("mzizi-profile.css draws the profile and settings pages", () => {
  const COMPONENTS = [
    "mzizi-profile-card.tsx",
    "mzizi-profile-tabs.tsx",
    "mzizi-profile-parts.tsx",
    "mzizi-profile-page-layout.astro",
    "mzizi-settings-group.tsx",
    "mzizi-settings-row.tsx",
    "mzizi-profile-parts.rs",
    "mzizi-profile-tabs.rs",
    "mzizi-verified-badge.rs",
    "mzizi-badge-display.rs",
    "settings-layout.rs",
  ]
    .map((file) => readFileSync(registryFile(file), "utf8"))
    .join("\n");

  test("every slot it targets is one that the components emit", () => {
    const slots = new Set(
      [...profile.matchAll(/data-slot="([\w-]+)"/g)].map((m) => m[1]!),
    );
    expect(slots.size).toBeGreaterThan(20);
    expect(
      [...slots].filter((slot) => !COMPONENTS.includes(`"${slot}"`)),
    ).toEqual([]);
  });

  test("it reads only custom properties that tokens.css defines, and carries no hex colour", () => {
    const TOKENS = defined(tokens);
    expect(
      [...profile.matchAll(/var\((--[\w-]+)/g)]
        .map((v) => v[1]!)
        .filter((v) => !TOKENS.has(v) && !sets(profile, v)),
    ).toEqual([]);
    expect(profile).not.toMatch(/#[0-9a-f]{3,8}\b/i);
  });

  test("its own controls are 45px or more", () => {
    for (const slot of [
      "profile-tab",
      "profile-chip",
      "profile-card-switch",
      "profile-section-back",
      "profile-row",
      "mzizi-settings-row",
      "settings-nav-item",
    ]) {
      const body = new RegExp(
        `(?:^|\\n)(?:\\[[^\\]]*\\] )?\\[data-slot="${slot}"\\] \\{([^}]*)`,
      ).exec(profile)![1]!;
      expect(
        Number(/min-height: ([\d.]+)rem/.exec(body)![1]) * 16,
        slot,
      ).toBeGreaterThanOrEqual(45);
    }
  });
});

describe.each([
  ["mzizi-tv-nav.css", "n7-shell/mzizi-tv-nav.tsx", ["tv-nav-item"]],
  [
    "mzizi-tv-settings.css",
    "n6-pages/mzizi-tv-settings.tsx",
    ["tv-settings-section"],
  ],
  [
    "mzizi-reading-page.css",
    "n6-pages/mzizi-reading-page.tsx",
    ["page-body-back"],
  ],
  [
    "card-deck.css",
    "n2-primitives/card-deck.tsx n2-primitives/card-deck.rs",
    ["card-deck-turn"],
  ],
  [
    "mzizi-workspace.css",
    "n3-brand/kanban-board.rs n3-brand/mzizi-task-item.rs n2-primitives/mzizi-search-field.tsx n3-brand/mzizi-task-item.tsx n3-brand/mzizi-task-column.tsx n3-brand/mzizi-plugin-item.tsx n2-primitives/mzizi-side-panel.tsx n2-primitives/mzizi-action-menu.tsx n2-primitives/mzizi-icon-picker.tsx n2-primitives/mzizi-copy-button.tsx n7-shell/app-shell.tsx",
    [
      "search-field",
      "search-field-input",
      "task-tick",
      "task-text",
      "plugin-text",
      "plugin-action",
      "action-menu-item",
      "icon-picker-tone",
      "icon-picker-icon",
      "copy-button-press",
    ],
  ],
  [
    "mzizi-status.css",
    "n6-pages/mzizi-error-page.tsx n5-resilience/mzizi-connection-notice.tsx n7-shell/mzizi-bottom-nav.tsx n7-shell/app-shell.tsx",
    ["error-page-action", "connection-notice-close"],
  ],
  [
    "mzizi-page.css",
    "n2-primitives/app-page-header.tsx n2-primitives/app-page-header.rs n2-primitives/app-empty-state.tsx n2-primitives/app-state-message.tsx",
    ["docs-pill"],
  ],
  [
    "mzizi-sidebar.css",
    "n7-shell/app-shell.tsx n7-shell/app-side-nav.tsx n7-shell/app-side-nav.rs",
    ["topbar-menu"],
  ],
  [
    "mzizi-navigation.css",
    "n7-shell/app-switcher.rs n7-shell/mzizi-footer.rs n2-primitives/app-pagination.rs n2-primitives/tabs.rs n3-brand/mzizi-search-view.rs",
    [
      "app-switcher-button",
      "app-switcher-app",
      "foot-app",
      "foot-home",
      "pagination-link",
      "search-view-field",
      "search-view-item",
    ],
  ],
  [
    "mzizi-chat.css",
    "n3-brand/mzizi-chat-message.tsx n3-brand/mzizi-message-box.tsx n2-primitives/mzizi-pick-list.tsx n2-primitives/mzizi-pick-list-control.ts",
    ["message-box-text", "message-box-send", "pick-item"],
  ],
  [
    "mzizi-payment.css",
    "n3-brand/order-summary.tsx n3-brand/payment-method-picker.tsx n3-brand/payment-status.tsx n3-brand/payment-receipt.tsx n3-brand/payment-method-card.tsx n3-brand/plan-picker.tsx n3-brand/subscription-status.tsx n3-brand/usage-meter.tsx n3-brand/invoice.tsx",
    ["payment-method", "payment-phone-input", "plan-option-choice"],
  ],
  [
    "mzizi-map.css",
    "n3-brand/map-zoom.tsx n3-brand/mzizi-timeline-scrubber.tsx n3-brand/mzizi-map-sheet.tsx",
    ["timeline-range", "map-layer"],
  ],
  [
    "mzizi-events.css",
    "n3-brand/mzizi-registration-card.rs n3-brand/mzizi-rsvp-button.rs n3-brand/mzizi-ticket-card.rs n3-brand/mzizi-programme-item.rs n1-tokens/qr-code.rs ../../mzizi-rs/crates/mzizi-roots/src/kit.rs",
    ["registration-tier"],
  ],
  [
    "mzizi-seating.css",
    "n3-brand/mzizi-seating-plan.rs n3-brand/mzizi-artifact.rs ../../mzizi-rs/crates/mzizi-roots/src/kit.rs",
    [],
  ],
  ["mzizi-device-code.css", "n3-brand/device-code.rs", []],
  ["mzizi-markdown.css", "n3-brand/markdown-renderer.rs", []],
  [
    "mzizi-parts.css",
    "n1-tokens/qr-code.rs n2-primitives/status-badge.rs n3-brand/device-code.rs n3-brand/safe-area-frame.rs n2-primitives/avatar.rs n3-brand/mzizi-avatar-stack.rs n2-primitives/stats-card.rs n3-brand/mzizi-rsvp-button.rs n3-brand/mzizi-group-card.rs ../../mzizi-rs/crates/mzizi-roots/src/kit.rs",
    [],
  ],
  [
    "mzizi-artifact.css",
    "n3-brand/mzizi-artifact.rs n2-primitives/mzizi-diagram.rs n2-primitives/dropdown-menu.rs n3-brand/markdown-renderer.rs n2-primitives/app-bar-chart.rs n7-shell/app-shell.rs",
    [],
  ],
  [
    "mzizi-cards.css",
    "n3-brand/mzizi-place-card.rs n3-brand/mzizi-listing-card.rs n3-brand/mzizi-group-card.rs n3-brand/mzizi-review-card.rs n3-brand/mzizi-content-composer.rs n2-primitives/avatar.rs ../../mzizi-rs/crates/mzizi-roots/src/kit.rs",
    ["composer-text"],
  ],
  [
    "mzizi-data.css",
    "n2-primitives/table.rs n2-primitives/app-data-table.rs n2-primitives/app-detail-panel.rs n2-primitives/app-bar-chart.rs n2-primitives/stats-card.rs n3-brand/mzizi-leaderboard-row.rs n3-brand/mzizi-meta-tile.rs n3-brand/mzizi-timeline.rs ../../mzizi-rs/crates/mzizi-roots/src/kit.rs",
    ["chart-figures"],
  ],
  [
    "mzizi-actions.css",
    "n2-primitives/toggle.rs n2-primitives/toggle-group.rs n2-primitives/filter-bar.rs",
    // A toggle's height is a token, and the tokens are held to the floor below.
    [],
  ],
  [
    "mzizi-forms.css",
    "n2-primitives/input.rs n2-primitives/label.rs n2-primitives/select.rs n2-primitives/textarea.rs n2-primitives/checkbox.rs n2-primitives/switch.rs n2-primitives/radio-group.rs n2-primitives/rating.rs n2-primitives/filter-bar.rs n2-primitives/calendar.rs n2-primitives/app-form-field.rs n2-primitives/app-form-layout.rs n2-primitives/alert.rs n3-brand/mzizi-calendar.rs n3-brand/mzizi-create-listing.rs ../../mzizi-rs/crates/mzizi-roots/src/parts.rs",
    ["calendar-day"],
  ],
  [
    "mzizi-feedback.css",
    "n2-primitives/skeleton.rs n2-primitives/badge.rs n2-primitives/progress.rs n2-primitives/spinner.rs n2-primitives/empty.rs n3-brand/mzizi-empty-state.rs n3-brand/mzizi-alert-banner.rs n3-brand/mzizi-notification-item.rs n2-primitives/sonner.rs ../../mzizi-rs/crates/mzizi-roots/src/parts.rs",
    [],
  ],
  [
    "mzizi-discover.css",
    "n3-brand/discover-hero.rs n3-brand/discover-category-chip.rs n3-brand/discover-category-chips.rs n3-brand/discover-card.rs n3-brand/discover-search.rs n3-brand/discover-section.rs n3-brand/discover-result-grid.rs n3-brand/discover-meta-list.rs n3-brand/discover-detail-hero.rs n3-brand/discover-detail-actions.rs",
    [
      "category-chip-link",
      "discover-card-app",
      "discover-search-submit",
      "discover-section-all",
      "detail-actions-link",
      "detail-actions-share-link",
    ],
  ],
  [
    "mzizi-layout.css",
    "n2-primitives/card.rs n2-primitives/separator.rs n2-primitives/lazy-section.rs n3-brand/mzizi-cover-wash-header.rs n3-brand/site-mineral-strip.rs n3-brand/app-brand-mark.rs n7-shell/docs-shell.rs",
    [],
  ],
  [
    "mzizi-overlays.css",
    "n2-primitives/dialog.rs n2-primitives/sheet.rs n2-primitives/drawer.rs n3-brand/mzizi-action-sheet.rs n2-primitives/popover.rs n2-primitives/dropdown-menu.rs n2-primitives/tooltip.rs n7-shell/app-quick-search.rs",
    [
      "dialog-close",
      "sheet-close",
      "drawer-close",
      "action-sheet-item",
      "quick-search",
    ],
  ],
  [
    "mzizi-site.css",
    "n3-brand/site-section-header.rs n3-brand/site-breadcrumb.rs n3-brand/discover-breadcrumb.rs n3-brand/site-social-icon.rs",
    [],
  ],
  [
    "mzizi-records.css",
    "n3-brand/task-board.rs n3-brand/mzizi-job-card.rs n6-pages/job-board-page.rs n6-pages/console-dashboard-page.rs ../../mzizi-rs/crates/mzizi-roots/src/record.rs",
    [],
  ],
  [
    "mzizi-work.css",
    "n3-brand/task-board.rs n3-brand/todo-item.rs n3-brand/time-tracker.rs n3-brand/note-card.rs n3-brand/note-editor.rs n3-brand/assignee-picker.rs n3-brand/mzizi-job-card.rs n3-brand/mzizi-application-tracker.rs n3-brand/mzizi-lesson-card.rs n3-brand/mzizi-phrase-card.rs n6-pages/job-board-page.rs n6-pages/learning-page.rs ../../mzizi-rs/crates/mzizi-roots/src/record.rs ../../mzizi-rs/crates/mzizi-roots/src/kit.rs",
    ["assignee-now", "assignee-option"],
  ],
  [
    "mzizi-health.css",
    "n3-brand/appointment-card.rs n3-brand/vitals-display.rs n3-brand/health-record-summary.rs n3-brand/medication-reminder.rs n3-brand/mzizi-health-dashboard.rs n3-brand/symptom-checker.rs n3-brand/telemedicine-widget.rs n6-pages/health-dashboard-page.rs ../../mzizi-rs/crates/mzizi-roots/src/record.rs ../../mzizi-rs/crates/mzizi-roots/src/kit.rs",
    ["symptom-choice"],
  ],
  [
    "mzizi-developer.css",
    "n3-brand/code-block.rs n3-brand/code-tabs.rs n3-brand/code-editor.rs n3-brand/api-key-display.rs n3-brand/api-usage-meter.rs n3-brand/audit-log-entry.rs n3-brand/deployment-status-card.rs n3-brand/endpoint-card.rs n3-brand/env-editor.rs n3-brand/feature-flag-toggle.rs n3-brand/json-viewer.rs n3-brand/log-viewer.rs n3-brand/node-status-card.rs n3-brand/schema-viewer.rs n3-brand/service-health-card.rs n3-brand/webhook-card.rs n6-pages/api-explorer-page.rs n6-pages/console-dashboard-page.rs n6-pages/infrastructure-page.rs n6-pages/logs-page.rs ../../mzizi-rs/crates/mzizi-roots/src/record.rs ../../mzizi-rs/crates/mzizi-roots/src/kit.rs",
    ["code-head", "flag-switch", "log-choice", "endpoint-link"],
  ],
])("%s draws its components", (sheet, components, controls) => {
  const css = read(sheet);
  const source = components
    .split(" ")
    .map((file) =>
      readFileSync(path.join(DIR, "../../components/registry", file), "utf8"),
    )
    .join("\n");

  test("every slot it targets is one that the component emits", () => {
    const slots = new Set(
      [...css.matchAll(/data-slot="([\w-]+)"/g)].map((m) => m[1]!),
    );
    expect(slots.size).toBeGreaterThan(3);
    expect([...slots].filter((slot) => !source.includes(`"${slot}"`))).toEqual(
      [],
    );
  });

  test("it reads only custom properties that tokens.css defines, and carries no hex colour", () => {
    const TOKENS = defined(tokens);
    expect(
      [...css.matchAll(/var\((--[\w-]+)/g)]
        .map((v) => v[1]!)
        // Set by the mineral strip where a page has one, or by the sheet itself, not by the app.
        .filter(
          (v) =>
            !TOKENS.has(v) &&
            !["--strip-room", "--cover"].includes(v!) &&
            !sets(css, v),
        ),
    ).toEqual([]);
    expect(css).not.toMatch(/#[0-9a-f]{3,8}\b/i);
  });

  test("its own controls are 45px or more", () => {
    for (const slot of controls) {
      const body = new RegExp(
        // A part that shares its name with a build that has classes is drawn inside a layer.
        `(?:^|\\n) *(?:\\[[^\\]]*\\] )?\\[data-slot="${slot}"\\],?(?: \\{|\\n)([^}]*)`,
      ).exec(css)![1]!;
      // A control's own height, or the token that is one: 45px on touch, less on a mouse.
      const height = /min-height: (?:([\d.]+)rem|var\((--[\w-]+)\))/.exec(
        body,
      )!;
      const touch = new RegExp(`\\n  ${height[2]}: ([\\d.]+)rem`).exec(tokens);
      expect(Number(height[1] ?? touch![1]) * 16, slot).toBeGreaterThanOrEqual(
        45,
      );
    }
  });
});

describe("mzizi-shell.css draws the Astro header, phone menu, update prompt and sidebar", () => {
  const css = read("mzizi-shell.css");
  const emitted = [
    "n7-shell/mzizi-header.astro",
    "n7-shell/mzizi-bottom-nav.astro",
    "n7-shell/app-shell.astro",
    "n7-shell/app-account-panel.astro",
    "n7-shell/app-tab-nav.astro",
    "n7-shell/app-tab-nav.rs",
    "n7-shell/app-notice.astro",
    "n7-shell/mzizi-update-prompt.astro",
    "n3-brand/app-brand-mark.astro",
  ]
    .map((f) =>
      readFileSync(path.join(DIR, "../../components/registry", f), "utf8"),
    )
    .join("\n");

  test("every slot it targets is one that they emit", () => {
    const slots = new Set(
      [...css.matchAll(/data-slot="([\w-]+)"/g)].map((m) => m[1]!),
    );
    expect(slots.size).toBeGreaterThan(15);
    expect([...slots].filter((slot) => !emitted.includes(`"${slot}"`))).toEqual(
      [],
    );
  });

  test("it reads the tokens it lists, the strip's seven colours and its own accent, and carries no hex colour", () => {
    const used = [
      ...new Set([...css.matchAll(/var\((--[a-z0-9-]+)/g)].map((m) => m[1]!)),
    ];
    // its own, AppShell's, and the mineral strip's
    const own = [
      "--shell-accent",
      "--app-sidebar-w",
      "--strip-room",
      "--row-start",
      "--row-end",
      "--tab-row",
      "--tab-room",
    ];
    const tokens7 = used
      .filter((v) => !v.startsWith("--color-") && !own.includes(v))
      .sort();
    const list = css.slice(
      css.indexOf("Tokens an app must define"),
      css.indexOf("*/"),
    );
    expect([...list.matchAll(/--[a-z][a-z0-9-]*/g)].map((m) => m[0])).toEqual(
      tokens7,
    );
    for (const token of tokens7) expect(tokens, token).toContain(`${token}:`);
    expect(used.filter((v) => v.startsWith("--color-"))).toHaveLength(7);
    expect(css).not.toMatch(/#[0-9a-f]{3,8}\b/i);
  });

  test("its own controls are 45px or more on touch", () => {
    for (const [slot, prop] of [
      ["header-collapse-label", "height"],
      ["header-home", "min-height"],
      ["header-section", "min-height"],
      ["header-row", "min-height"],
      ["bottom-nav-item", "min-height"],
      ["account-panel-button", "min-height"],
      ["tab-nav-item", "min-height"],
    ]) {
      const body = new RegExp(
        `(?:^|\\n)(?:\\[[^\\]]*\\] )?\\[data-slot="${slot}"\\] \\{([^}]*)`,
      ).exec(css)![1]!;
      // A height may be capped in pixels, so that larger text does not grow it: min(3.125rem, 50px) is 50px at most.
      const [, rem, px] = new RegExp(
        `(?:^|\\s)${prop}: (?:min\\()?([\\d.]+)rem(?:, ([\\d.]+)px\\))?`,
      ).exec(body)!;
      expect(
        Math.min(Number(rem) * 16, px ? Number(px) : Infinity),
        slot,
      ).toBeGreaterThanOrEqual(45);
    }
  });

  test("the version line inherits foreground text of 14px or more and wraps long tags", () => {
    const card = css
      .split('[data-slot="mzizi-update-prompt"][data-look="shell"] {')[1]!
      .split("&[")[0]!;
    const size = Number(/font-size: ([\d.]+)rem;/.exec(card)?.[1]) * 16;
    expect(size).toBeGreaterThanOrEqual(14);
    expect(card).toContain("color: var(--foreground);");
    expect(css).toContain(
      '[data-slot="update-prompt-body"] { margin-top: 0.3125rem; overflow-wrap: anywhere; }',
    );
  });

  test("the update prompt's buttons are 48px in the card and 45px in the badge, and it stands clear of the phone menu", () => {
    expect(css).toMatch(
      /\[data-slot="update-prompt-update"\],\n\[data-slot="update-prompt-later"\] \{\s+min-height: 3rem;/,
    );
    expect(css).toMatch(
      /\[data-slot="update-prompt-actions"\] > button \{\s+flex: none;\s+min-height: 2\.8125rem;/,
    );
    // The menu's top edge: 16px off the bottom and 68px tall.
    const above = [
      ...css.matchAll(
        /body:has\([^{]*mzizi-update-prompt[^{]*\{\s+bottom: calc\(([\d.]+)rem/g,
      ),
    ].map((m) => Number(m[1]) * 16);
    expect(above).toHaveLength(3);
    for (const bottom of above) expect(bottom).toBeGreaterThan(16 + 68);
  });

  test("the current place's words mix in the text colour, in the menu and the sidebar", () => {
    const mixed =
      "color: color-mix(in oklab, var(--shell-accent) 70%, var(--foreground));";
    expect(css.split(mixed)).toHaveLength(3);
  });

  test("the phone menu gives every place an equal share, however many there are", () => {
    const item = /(?:^|\n)\[data-slot="bottom-nav-item"\] \{([^}]*)/.exec(
      css,
    )![1]!;
    // Each starts at its share and all give way together, so a long name takes a little from the
    // others and the last place never runs past the pill.
    expect(item).toContain("flex: 1 1 auto;");
    expect(item).toContain("min-width: 0;");
    const shares = [
      ...css.matchAll(
        /::before \{ content: ""; width: ([\d.]+)cqi|nth-child\((\d)\)\)[^{]*::before \{ width: ([\d.]+)cqi/g,
      ),
    ];
    expect(
      shares.map((m) => [Number(m[2] ?? 2), Number(m[1] ?? m[3])]),
    ).toEqual([
      [2, 50],
      [3, 33.33],
      [4, 25],
      [5, 20],
    ]);
  });

  test("its reset carries no weight, so that the header's icons keep their own ink", () => {
    const reset = /:where\(([^)]*)\) \{\s+color: inherit;/.exec(css)![1]!;
    // Its own parts only, or a button in the `actions` slot would lose its look.
    expect(
      reset
        .split(",")
        .every((part) => /^\s*\[data-slot="header-[\w-]+"\]\s*$/.test(part)),
    ).toBe(true);
    expect(reset).toContain("header-icon");
  });

  test("a collapsed AppShell keeps every row's name for a screen reader", () => {
    for (const f of ["app-shell.astro", "app-shell.tsx"]) {
      const shell = readFileSync(registryFile(f), "utf8");
      const hidden = /:is\(([^{]*)\)\s*\{\s*display: none !important/.exec(
        shell,
      )![1]!;
      expect(hidden, f).not.toMatch(/(^|,)\s*\[data-nav-text\]/);
      expect(hidden, f).not.toContain("brand-wordmark");
    }
  });

  test("the React builds, which draw themselves, never carry the attribute it is scoped to", () => {
    for (const f of [
      "mzizi-header.tsx",
      "mzizi-bottom-nav.tsx",
      "mzizi-update-prompt.tsx",
    ])
      expect(readFileSync(registryFile(f), "utf8")).not.toContain("data-look");
  });
});

/** A token's px value from tokens.css at a given tier: the root block, or the named media block. */
function px(name: string, tier: "touch" | "desktop"): number {
  const scan = (css: string): string | undefined => {
    const m = new RegExp(`${name}:\\s*([^;]+);`).exec(css);
    return m?.[1];
  };
  let value: string | undefined;
  if (tier === "desktop") {
    const media = rules(tokens).find(
      (r) =>
        r.prelude.includes("min-width: 64rem") &&
        r.prelude.includes("pointer: fine"),
    );
    value = media ? scan(media.body) : undefined;
  }
  value ??= scan(tokens);
  if (!value) throw new Error(`${name} is not in tokens.css`);
  const rem = /^([\d.]+)rem$/.exec(value.trim());
  if (rem) return Number(rem[1]) * 16;
  const pxm = /^([\d.]+)px$/.exec(value.trim());
  if (pxm) return Number(pxm[1]);
  throw new Error(`${name} = ${value}: not a length this test reads`);
}

describe("the Bundu floor, resolved from tokens.css", () => {
  test("the hit region is 45px on touch and 24px on a desktop with a fine pointer (owner 2026-11-19)", () => {
    expect(px("--target-floor", "touch")).toBe(45);
    expect(px("--target-floor", "desktop")).toBe(24);
  });

  test("the control heights match the contract: 42/36 default, 42/33 sm, 49/41 lg, 42/36 icon, 42/33 icon-sm (owner 2026-12-22)", () => {
    expect([
      px("--size-control", "touch"),
      px("--size-control", "desktop"),
    ]).toEqual([42, 36]);
    expect([
      px("--size-control-sm", "touch"),
      px("--size-control-sm", "desktop"),
    ]).toEqual([42, 33]);
    expect([
      px("--size-control-lg", "touch"),
      px("--size-control-lg", "desktop"),
    ]).toEqual([49, 42]);
    expect([
      px("--size-control-icon", "touch"),
      px("--size-control-icon", "desktop"),
    ]).toEqual([42, 36]);
  });

  test("the floor never stretches an icon button: its drawn minimum is under every square size (#947)", () => {
    const min = /min-height: min\(var\((--[\w-]+)\), var\((--[\w-]+)\)\);/.exec(
      floor,
    )!;
    for (const tier of ["touch", "desktop"] as const) {
      const drawn = Math.min(px(min[1]!, tier), px(min[2]!, tier));
      expect(drawn, tier).toBe(tier === "touch" ? 42 : 28);
      for (const size of ["--size-control-icon", "--size-control-sm"])
        expect(drawn, `${size} on ${tier}`).toBeLessThanOrEqual(px(size, tier));
    }
    // The tap area is the pseudo-element's.
    expect(floor).toMatch(
      /::after \{[^}]*width: max\(100%, var\(--target-floor\)\);\s*height: max\(100%, var\(--target-floor\)\);/,
    );
  });

  test("the map's round buttons are square too, and take no height from the tap area", () => {
    const map = read("mzizi-map.css");
    const body = /\[data-slot="timeline-move"\] \{([^}]*)/.exec(map)![1]!;
    expect(body).toContain("width: var(--size-control-icon);");
    expect(body).toContain("height: var(--size-control-icon);");
    expect(body).not.toContain("min-height");
  });

  test("the theme sizes the button from those tokens, never from a literal height", () => {
    const sized = rules(theme)
      .flatMap((r) => rules(r.body))
      .filter((r) => r.prelude.includes("data-size"));
    expect(sized.length).toBeGreaterThan(0);
    for (const r of sized) {
      for (const d of declarations(r.body)) {
        if (d.prop === "height" || d.prop === "width")
          expect(d.value, `${r.prelude} ${d.prop}`).toMatch(/^var\(--size-/);
      }
    }
    expect(theme).toMatch(/height:\s*var\(--size-control\)/);
  });
});

describe("the tokens a page's stylesheet needs", () => {
  test.each([
    "mzizi-profile",
    "mzizi-tv-nav",
    "mzizi-tv-settings",
    "mzizi-reading-page",
    "mzizi-workspace",
    "mzizi-page",
    "mzizi-sidebar",
    "mzizi-chat",
    "mzizi-payment",
    "mzizi-map",
    "mzizi-parts",
    "mzizi-cards",
    "mzizi-data",
    "mzizi-events",
    "mzizi-device-code",
    "mzizi-markdown",
    "mzizi-discover",
    "mzizi-layout",
    "mzizi-overlays",
    "mzizi-site",
    "mzizi-records",
    "mzizi-work",
    "mzizi-health",
    "mzizi-developer",
    "mzizi-status",
    "mzizi-actions",
    "mzizi-forms",
    "mzizi-feedback",
  ])(
    "%s.css lists every token it reads, and tokens.css defines each",
    (name) => {
      const css = read(`${name}.css`);
      const used = [
        ...new Set([...css.matchAll(/var\((--[a-z0-9-]+)/g)].map((m) => m[1])),
      ]
        // Set by the mineral strip where a page has one, or by the sheet itself, not by the app.
        .filter(
          (v) => !["--strip-room", "--cover"].includes(v!) && !sets(css, v!),
        )
        .sort();
      const list = css.slice(
        css.indexOf("Tokens an app must define"),
        css.indexOf("*/"),
      );
      expect([...list.matchAll(/--[a-z][a-z0-9-]*/g)].map((m) => m[0])).toEqual(
        used,
      );
      for (const token of used) expect(tokens, token).toContain(`${token}:`);
    },
  );
});

describe("a row of tabs", () => {
  const sheets = ["mzizi-navigation", "mzizi-profile", "mzizi-shell"].map(
    (name) => [name, readFileSync(path.join(DIR, `${name}.css`), "utf8")],
  );
  const ASKS = [
    "(prefers-reduced-motion: no-preference)",
    "(forced-colors: none)",
    "(not (prefers-contrast: more))",
    "(min-width: calc((1rem - 28px) * 9999))",
  ];

  test.each(sheets)(
    "%s: it wraps unless every ask and the script allow one row, and only that row fades",
    (_, css) => {
      const rows = css!.split('&[data-row="scroll"] {');
      expect(rows.length).toBeGreaterThan(1);
      for (const [i, after] of rows.slice(1).entries()) {
        const before = rows[i]!;
        const asked = before.slice(before.lastIndexOf("@media"));
        for (const ask of ASKS) expect(asked).toContain(ask);
        expect(asked).toContain("@supports (animation-timeline: scroll())");
        expect(after.slice(0, after.indexOf("}"))).toMatch(
          /--tab-row: nowrap;\s+animation: tab-row auto linear both;\s+animation-timeline: scroll\(self inline\);/,
        );
      }
      expect(css!.split("--tab-row: nowrap;").length).toBe(rows.length);
      expect(css!.split("animation: tab-row").length).toBe(rows.length);
      expect(css!.split("flex-wrap: var(--tab-row);").length).toBe(rows.length);
    },
  );
});
