import { beforeEach, describe, expect, it, vi } from "vitest";
import {
  accountHandover,
  codePurpose,
  MAX_CODE,
  type SignedIn,
} from "@/components/registry/n4-safety/server-account-handover";
import {
  createSealer,
  pkceChallenge,
  randomToken,
} from "@/components/registry/n4-safety/server-seal";

const SECRET = "k".repeat(40);
const TOKEN = "header.payload.signature";
const STATE = "a-state-of-this-browser";
const SITE = "https://account.example.org";
const APP = "https://app.example.org";
const WHERE = `${APP}/auth/account`;
const verifier = randomToken(48);
let challenge: string;
const tariro: SignedIn = {
  accessToken: TOKEN,
  user: {
    id: "user_1",
    email: "tariro@example.org",
    firstName: "Tariro",
    lastName: null,
  },
};

const whoIsSignedIn = vi.fn<() => Promise<SignedIn | null>>();
const onError = vi.fn();
let secret: string | undefined;
let now: number;
const { GET, POST } = accountHandover({
  app: APP,
  sites: [SITE],
  secret: () => secret,
  whoIsSignedIn,
  onError,
  now: () => now,
});

const ask = (over: Record<string, string> = {}) =>
  GET(
    new Request(
      `${WHERE}?${new URLSearchParams({
        site: SITE,
        state: STATE,
        code_challenge: challenge,
        ...over,
      })}`,
    ),
  );
const redeem = (body: unknown) =>
  POST(
    new Request(WHERE, {
      method: "POST",
      body: typeof body === "string" ? body : JSON.stringify(body),
    }),
  );
const codeOf = (res: Response) =>
  new URL(res.headers.get("location")!).searchParams.get("code");

beforeEach(async () => {
  challenge = await pkceChallenge(verifier);
  secret = SECRET;
  now = 1_800_000_000_000;
  whoIsSignedIn.mockReset().mockResolvedValue(tariro);
  onError.mockReset();
});

describe("/auth/account", () => {
  it("hands the sign-in over to whoever holds the verifier, and shows no token", async () => {
    const res = await ask();
    const to = new URL(res.headers.get("location")!);
    expect(res.status).toBe(302);
    expect(to.origin + to.pathname).toBe(`${SITE}/auth/callback/app`);
    expect(to.searchParams.get("state")).toBe(STATE);
    // So the account site can tell that this is the app it asked.
    expect(to.searchParams.get("iss")).toBe(APP);
    for (const secretText of [TOKEN, "tariro", btoa(TOKEN).slice(0, 12)]) {
      expect(to.href).not.toContain(secretText);
    }
    expect(res.headers.get("cache-control")).toBe("no-store");
    expect(res.headers.get("referrer-policy")).toBe("no-referrer");

    const got = await redeem({ code: codeOf(res), code_verifier: verifier });
    expect(got.status).toBe(200);
    expect(got.headers.get("cache-control")).toBe("no-store");
    expect(await got.json()).toEqual({
      access_token: TOKEN,
      user: {
        id: "user_1",
        email: "tariro@example.org",
        first_name: "Tariro",
        last_name: null,
      },
    });
  });

  it("goes back without a code when nobody is signed in, or when it cannot tell", async () => {
    whoIsSignedIn.mockResolvedValueOnce(null);
    expect(codeOf(await ask())).toBeNull();
    expect(onError).not.toHaveBeenCalled();

    whoIsSignedIn.mockRejectedValueOnce(new Error("no session"));
    expect(codeOf(await ask())).toBeNull();
    expect(onError).toHaveBeenLastCalledWith(new Error("no session"));

    for (const none of [undefined, "", "short"]) {
      secret = none;
      expect(codeOf(await ask())).toBeNull();
    }
    secret = SECRET;
    whoIsSignedIn.mockResolvedValueOnce({
      ...tariro,
      accessToken: "t".repeat(MAX_CODE),
    });
    expect(codeOf(await ask())).toBeNull();
    expect(onError).toHaveBeenLastCalledWith(new Error("the code is too long"));
  });

  it("sends nobody to a site that is not on the list, and does not ask who they are", async () => {
    for (const [name, value] of [
      ["site", `${SITE}.evil.example`],
      ["site", "http://account.example.org"],
      ["site", ""],
      ["state", "short"],
      ["code_challenge", "plain"],
    ]) {
      const res = await ask({ [name]: value });
      expect(res.status).toBe(400);
      expect(res.headers.get("location")).toBeNull();
    }
    expect(whoIsSignedIn).not.toHaveBeenCalled();
  });

  it("refuses a code without its verifier, an altered one, and anything else", async () => {
    const code = codeOf(await ask())!;
    const altered = (code[0] === "A" ? "B" : "A") + code.slice(1);
    for (const body of [
      { code, code_verifier: randomToken(48) },
      { code, code_verifier: challenge },
      { code, code_verifier: [verifier] },
      { code },
      { code: altered, code_verifier: verifier },
      { code: "", code_verifier: verifier },
      { code: [code], code_verifier: verifier },
      { code: code.padEnd(MAX_CODE + 1, "A"), code_verifier: verifier },
      { code, code_verifier: verifier, more: "x".repeat(9000) },
      null,
      5,
      "not json",
      "",
    ]) {
      const res = await redeem(body);
      expect(res.status).toBe(400);
      expect(await res.json()).toEqual({ error: "invalid_grant" });
    }
  });

  it("lets a code last one minute, under this app's secret only", async () => {
    const body = { code: codeOf(await ask()), code_verifier: verifier };
    now += 59_999;
    expect((await redeem(body)).status).toBe(200);
    now += 1;
    expect((await redeem(body)).status).toBe(400);
    now -= 1000;
    secret = "x".repeat(40);
    expect((await redeem(body)).status).toBe(400);
    secret = undefined;
    expect((await redeem(body)).status).toBe(503);
  });

  it("opens nothing that was sealed as something else, such as a session cookie", async () => {
    const sealer = createSealer(SECRET);
    const grant = {
      challenge,
      exp: now / 1000 + 60,
      answer: { access_token: TOKEN },
    };
    const open = async (purpose: string) =>
      (
        await redeem({
          code: await sealer.seal(purpose, grant),
          code_verifier: verifier,
        })
      ).status;
    expect(await open(codePurpose(APP))).toBe(200);
    expect(await open("my-app/session/v1")).toBe(400);
    const code = codeOf(await ask())!;
    expect(await sealer.unseal("my-app/session/v1", code)).toBeNull();
  });

  it("opens no code of another app, even where the two share a secret", async () => {
    const other = accountHandover({
      app: "https://other.example.org",
      sites: [SITE],
      secret: () => SECRET,
      whoIsSignedIn,
      now: () => now,
    });
    const body = JSON.stringify({
      code: codeOf(await ask()),
      code_verifier: verifier,
    });
    const post = (to: typeof POST) =>
      to(new Request(WHERE, { method: "POST", body }));
    expect((await post(other.POST)).status).toBe(400);
    expect((await post(POST)).status).toBe(200);
  });

  it("keeps a session that was renewed to answer", async () => {
    const setCookie = ["session=new; HttpOnly", "seen=1"];
    whoIsSignedIn.mockResolvedValueOnce({ ...tariro, setCookie });
    const res = await ask();
    expect(res.headers.getSetCookie()).toEqual(setCookie);
    expect(codeOf(res)).not.toBeNull();
  });

  it("stops reading a body that is too long, and answers one that is cut off", async () => {
    let sent = 0;
    const send = (pull: (c: ReadableStreamDefaultController) => void) =>
      POST(
        new Request(WHERE, {
          method: "POST",
          body: new ReadableStream({ pull }),
          duplex: "half",
        } as RequestInit),
      );
    const long = await send((c) => {
      sent += 1024;
      c.enqueue(new Uint8Array(1024));
    });
    expect(long.status).toBe(400);
    expect(sent).toBeLessThan(20_000);
    expect((await send((c) => c.error(new Error("cut off")))).status).toBe(400);
  });

  it("does not start with an app or a site that is not an https origin", () => {
    for (const site of [
      "http://account.example.org",
      "https://account.example.org/",
      "account.example.org",
      "*",
    ]) {
      for (const wrong of [
        { app: APP, sites: [site] },
        { app: site, sites: [SITE] },
      ]) {
        expect(() =>
          accountHandover({ ...wrong, secret: () => SECRET, whoIsSignedIn }),
        ).toThrow("not an https origin");
      }
    }
  });
});
