import { describe, expect, it } from "vitest";
import {
  scrubEvent,
  sentryClient,
  sentryServer,
} from "@/components/registry/n4-safety/server-sentry";

const dsn = "https://publickey@errors.example.com/42";

describe("the options", () => {
  it("send no personal data, and carry what the app gave", () => {
    const marker = { name: "tracing" };
    const got = sentryClient({
      dsn,
      app: "shop",
      environment: "production",
      integrations: [marker],
    });
    expect(got).toMatchObject({
      dsn,
      environment: "production",
      sendDefaultPii: false,
      enableLogs: false,
      tracesSampleRate: 0.1,
      initialScope: { tags: { app: "shop" } },
      integrations: [marker],
    });
    expect(got.beforeSend).toBe(scrubEvent);
    expect(got.beforeSendTransaction).toBe(scrubEvent);
    expect("release" in got).toBe(false);
  });

  it("leave a server's own integrations alone", () => {
    expect("integrations" in sentryServer({ dsn, app: "shop" })).toBe(false);
  });

  it.each([
    "",
    "errors.example.com/42",
    "http://publickey@errors.example.com/42",
    "https://errors.example.com/42",
    "https://publickey@errors.example.com/",
  ])("stop at the DSN %j", (wrong) => {
    expect(() => sentryServer({ dsn: wrong, app: "shop" })).toThrow(TypeError);
  });

  it("stop at a DSN with a secret, and never repeat it", () => {
    const secret = "https://publickey:verysecret@errors.example.com/42";
    expect(() => sentryClient({ dsn: secret, app: "shop" })).toThrow(
      /no secret/,
    );
    expect(() => sentryClient({ dsn: secret, app: "shop" })).not.toThrow(
      /verysecret/,
    );
  });

  it.each([-0.1, 1.5, Number.NaN])("stop at a share of %s", (rate) => {
    expect(() =>
      sentryServer({ dsn, app: "shop", tracesSampleRate: rate }),
    ).toThrow(RangeError);
  });
});

describe("scrubEvent", () => {
  const event = {
    event_id: "1",
    message: "Couldn't save",
    user: { id: "7", email: "tariro@example.org" },
    server_name: "laptop-of-tariro",
    transaction: "GET /search?q=tariro",
    request: {
      url: "https://shop.example.com/find?q=tariro#tariro",
      data: "name=tariro",
      cookies: "session=tariro",
      headers: { authorization: "tariro" },
      query_string: "q=tariro",
    },
    breadcrumbs: [
      {
        category: "console",
        message: "tariro",
        data: { arguments: ["tariro"] },
      },
      {
        category: "fetch",
        data: {
          method: "POST",
          status_code: 500,
          url: "/api/save?for=tariro",
          body: "tariro",
        },
      },
      { category: "navigation", data: { from: "/a?x=tariro", to: "/b" } },
    ],
    exception: {
      values: [
        {
          type: "Error",
          stacktrace: { frames: [{ lineno: 3, vars: { name: "tariro" } }] },
        },
        { type: "Error" },
      ],
    },
    contexts: {
      trace: { trace_id: "t", data: { "http.query": "q=tariro" } },
      os: { name: "Linux" },
    },
    spans: [
      { description: "GET /api?q=tariro", data: { url: "?q=tariro" } },
      { op: "db" },
    ],
  };

  it("takes the person out and leaves what helps to mend it", () => {
    const before = structuredClone(event);
    const got = scrubEvent(event);
    expect(JSON.stringify(got)).not.toContain("tariro");
    expect(got).toMatchObject({
      event_id: "1",
      message: "Couldn't save",
      transaction: "GET /search",
      request: { url: "https://shop.example.com/find" },
      exception: { values: [{ stacktrace: { frames: [{ lineno: 3 }] } }, {}] },
      contexts: { trace: { trace_id: "t" }, os: { name: "Linux" } },
      spans: [{ description: "GET /api" }, { op: "db" }],
    });
    expect(got.breadcrumbs[1]!.data).toEqual({
      method: "POST",
      status_code: 500,
      url: "/api/save",
    });
    expect(event).toEqual(before);
  });

  it("leaves an event with nothing in it as it is", () => {
    expect(scrubEvent({ event_id: "2" })).toEqual({ event_id: "2" });
  });
});
