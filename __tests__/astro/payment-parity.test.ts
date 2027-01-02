/// <reference types="vite/client" />
/**
 * The Astro build of each part below is the Rust build: in every state its
 * contract declares, the same elements, attributes and words. The Rust markup
 * is the goldens `mzizi-rs/crates/mzizi-roots/tests/components.rs` holds it to
 * (`tests/goldens/<name>/<state>.html`). Classes are left out: Roots writes none.
 */
import { readFileSync } from "node:fs";
import path from "node:path";
import { experimental_AstroContainer as AstroContainer } from "astro/container";
import { isTag, isText, type AnyNode } from "domhandler";
import { parseDocument } from "htmlparser2";
import { describe, expect, test } from "vitest";

import { hydrate } from "../../contracts/runner";
import { loadContracts } from "../contracts/contract-files";

const GOLDENS = path.resolve(
  __dirname,
  "../../mzizi-rs/crates/mzizi-roots/tests/goldens",
);
const PARTS = [
  "app-money",
  "invoice",
  "device-code",
  "markdown-renderer",
  "safe-area-frame",
  "status-badge",
  "order-summary",
  "payment-method-card",
  "payment-method-picker",
  "payment-receipt",
  "payment-status",
  "plan-picker",
  "subscription-status",
  "usage-meter",
  "map-zoom",
  "mzizi-map-sheet",
  "mzizi-timeline-scrubber",
  "avatar",
  "mzizi-artifact",
  "mzizi-avatar-stack",
  "mzizi-content-composer",
  "mzizi-diagram",
  "mzizi-group-card",
  "mzizi-leaderboard-row",
  "mzizi-listing-card",
  "mzizi-meta-tile",
  "mzizi-place-card",
  "mzizi-programme-item",
  "mzizi-registration-card",
  "mzizi-review-card",
  "mzizi-rsvp-button",
  "mzizi-seating-plan",
  "mzizi-ticket-card",
  "mzizi-timeline",
  "qr-code",
  "stats-card",
  "table",
  "app-account-panel",
  "app-pagination",
  "app-shell",
  "app-side-nav",
  "app-tab-nav",
  "discover-category-chip",
  "discover-category-chips",
  "discover-detail-hero",
  "discover-hero",
  "mzizi-bottom-nav",
  "mzizi-connection-notice",
  "mzizi-error-page",
  "mzizi-footer",
  "mzizi-header",
  "mzizi-profile-card",
  "mzizi-profile-page-layout",
  "mzizi-profile-tabs",
  "mzizi-settings-group",
  "mzizi-settings-row",
  "mzizi-verified-badge",
  "kanban-board",
  "task-board",
  "todo-item",
  "time-tracker",
  "note-card",
  "note-editor",
  "assignee-picker",
  "mzizi-job-card",
  "mzizi-application-tracker",
  "mzizi-lesson-card",
  "mzizi-phrase-card",
  "job-board-page",
  "learning-page",
  "appointment-card",
  "vitals-display",
  "health-record-summary",
  "medication-reminder",
  "mzizi-health-dashboard",
  "symptom-checker",
  "telemedicine-widget",
  "health-dashboard-page",
  "code-block",
  "code-tabs",
  "code-editor",
  "api-key-display",
  "api-usage-meter",
  "audit-log-entry",
  "deployment-status-card",
  "endpoint-card",
  "env-editor",
  "feature-flag-toggle",
  "json-viewer",
  "log-viewer",
  "node-status-card",
  "schema-viewer",
  "service-health-card",
  "webhook-card",
  "api-explorer-page",
  "console-dashboard-page",
  "infrastructure-page",
  "logs-page",
];
const modules = import.meta.glob<{ default: unknown }>(
  "/components/registry/*/*.astro",
  { eager: true },
);

/** An element as its tag, its attributes in name order and its children; spaces between elements left out. */
function tree(nodes: AnyNode[]): unknown[] {
  return nodes.flatMap((n): unknown[] => {
    if (isText(n)) return n.data.trim() ? [n.data.trim()] : [];
    // Astro writes the part's script beside it. A Rust page loads its own.
    if (!isTag(n) || n.name === "script") return [];
    const attrs = Object.entries(n.attribs)
      // The styled icon sizes itself with a class, the Roots icon with width and height.
      .filter(
        ([k]) =>
          k !== "class" &&
          !k.startsWith("data-astro-") &&
          // Where the rules are is the app's own address in Rust, and the build's in Astro.
          k !== "data-core-src" &&
          !(n.name === "svg" && (k === "width" || k === "height")),
      )
      .map(([k, v]) => [k, k === "data-core-props" ? JSON.parse(v) : v])
      .sort(([a], [b]) => (a < b ? -1 : 1));
    // The mark of a brand is a part of its own, and a page drawn in Rust passes it in.
    const mark = n.attribs["data-slot"] === "header-logo";
    return [[n.name, attrs, mark ? [] : tree(n.children)]];
  });
}
/** The fields of an example in name order, as the Rust tests read them: a part that shows data keeps its order. */
function byName(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(byName);
  if (value === null || typeof value !== "object" || value instanceof URL)
    return value;
  return Object.fromEntries(
    Object.entries(value)
      .sort(([a], [b]) => (a < b ? -1 : 1))
      .map(([name, one]) => [name, byName(one)]),
  );
}
const parse = (html: string) => tree(parseDocument(html).children);

const contracts = loadContracts();
const states = PARTS.flatMap((name) => {
  const contract = contracts.find(
    (c) => c.implementations.astro?.registry === name,
  )!;
  return Object.entries(contract.states).map(
    ([state, body]) => [name, state, body] as const,
  );
});

describe("the Astro build is the Rust build", () => {
  test.each(states)("%s, %s", async (name, state, body) => {
    const container = await AstroContainer.create();
    const html = await container.renderToString(
      Object.entries(modules).find(([file]) =>
        file.endsWith(`/${name}.astro`),
      )![1].default as Parameters<AstroContainer["renderToString"]>[0],
      {
        props: byName(hydrate(body.props)) as Record<string, unknown>,
        slots: body.slots ?? {},
      },
    );
    const golden = readFileSync(
      path.join(GOLDENS, name, `${state}.html`),
      "utf8",
    );
    expect(parse(html)).toEqual(parse(golden));
  });
});
