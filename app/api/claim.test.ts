// The calls of setup's first step, against a faked server: the probe app (app/testing/ClientProbe.tsx)
// sends each call, and the network routes below answer as the server's routes do.

import { describe, expect, open, test } from "nsh/test";
import { CLAIM_URL, STATUS_URL } from "../testing/origin";
import { CLAIM_PATH, readClaimAnswer, readStatus, STATUS_PATH } from "./claim";

const ID = "0b9f6c1e-5d0a-4f43-9d0c-2f3f6f0d7c11";

/** The cookie of the claim ticket as the server sets it on http (crates/observatory-server/src/setup/ticket.rs). */
const TICKET_COOKIE = "observatory-claim=c2VjcmV0; Max-Age=1800; Path=/; HttpOnly; SameSite=Strict";

type Call = "Ask status" | "Send code";

async function call(button: Call, route: unknown) {
  const key = button === "Ask status" ? `GET ${STATUS_URL}` : `POST ${CLAIM_URL}`;
  const app = await open("../testing/ClientProbe.tsx", { network: { [key]: route } as never });
  await app.press(`text:${button}`);
  await app.waitUntil(() => app.texts().some((text) => text.startsWith("{")));
  const outcome: unknown = JSON.parse(app.texts().find((text) => text.startsWith("{"))!);
  return { app, outcome };
}

/** An error answer of the server, with its one body. */
const refusal = (status: number, code: string) => ({
  status,
  body: { error: { code, request_id: ID } },
  headers: { "x-request-id": ID },
});

test("the paths are the server's routes", () => {
  expect(STATUS_PATH).toBe("/api/v1/status");
  expect(CLAIM_PATH).toBe("/api/v1/setup/claim");
});

describe("whether the install is claimed", () => {
  test("asks GET /api/v1/status for JSON, and reads the answer", async () => {
    const { app, outcome } = await call("Ask status", { body: { claimed: false }, headers: { "x-request-id": ID } });
    expect(outcome).toEqual({ kind: "ok", value: { claimed: false }, status: 200, requestId: ID });
    const [request] = app.requests();
    expect(request).toMatchObject({ method: "GET", url: STATUS_URL });
    expect(request.headers.accept).toBe("application/json");
  });

  test("a field that a newer server adds is left out, and the answer is still read", async () => {
    const { outcome } = await call("Ask status", { body: { claimed: true, since: "2026-11-29" } });
    expect(outcome).toMatchObject({ kind: "ok", value: { claimed: true } });
    expect((outcome as { value: object }).value).toEqual({ claimed: true });
  });

  test("a server without its database is an error with the code not_ready", async () => {
    const { outcome } = await call("Ask status", refusal(503, "not_ready"));
    expect(outcome).toEqual({ kind: "error", code: "not_ready", status: 503, requestId: ID });
  });

  test("an answer of another shape is unreadable", async () => {
    const { outcome } = await call("Ask status", { body: { claimed: "no" }, headers: { "x-request-id": ID } });
    expect(outcome).toEqual({ kind: "unreadable", status: 200, requestId: ID });
  });
});

describe("the try of a setup code", () => {
  test("posts the code as it was typed, as JSON, and reads how long the ticket lasts", async () => {
    let sent: { body?: string; headers: Record<string, string> } | undefined;
    const { app, outcome } = await call("Send code", (request: { body?: string; headers: Record<string, string> }) => {
      sent = request;
      return { body: { ticket_expires_in_seconds: 1800 }, headers: { "x-request-id": ID, "set-cookie": TICKET_COOKIE } };
    });
    expect(outcome).toEqual({ kind: "ok", value: { ticket_expires_in_seconds: 1800 }, status: 200, requestId: ID });
    // The server reads small letters and a space as the code: the app does not change what was typed.
    expect(sent?.body).toBe('{"code":"k7qm 4xpa"}');
    expect(sent?.headers["content-type"]).toBe("application/json");
    expect(app.requests()).toHaveLength(1);
    expect(app.requests()[0]).toMatchObject({ method: "POST", url: CLAIM_URL });
    // The ticket is a cookie that the page never reads: nothing of it is in the outcome.
    expect(JSON.stringify(outcome)).not.toContain("c2VjcmV0");
  });

  const refusals: [number, string][] = [
    [422, "setup_code_malformed"],
    [403, "setup_code_wrong"],
    [410, "setup_code_expired"],
    [409, "already_claimed"],
    [503, "busy"],
    [421, "wrong_host"],
    [403, "wrong_origin"],
    [400, "bad_request"],
  ];
  for (const [status, code] of refusals) {
    test(`a refusal with the code ${code} is an error with that code`, async () => {
      const { outcome } = await call("Send code", refusal(status, code));
      expect(outcome).toEqual({ kind: "error", code, status, requestId: ID });
    });
  }

  test("a success of another shape is unreadable, and is no ticket", async () => {
    const { outcome } = await call("Send code", { body: { ticket_expires_in_seconds: "1800" }, headers: { "x-request-id": ID } });
    expect(outcome).toEqual({ kind: "unreadable", status: 200, requestId: ID });
  });
});

describe("readers", () => {
  test("the status reader takes a true or false claimed and nothing else", () => {
    expect(readStatus({ claimed: false })).toEqual({ claimed: false });
    expect(readStatus({ claimed: true, code: "x" })).toEqual({ claimed: true });
    for (const json of [undefined, null, [], {}, { claimed: "true" }, { claimed: 1 }, { claimed: null }, { Claimed: true }]) {
      expect([json, readStatus(json)]).toEqual([json, null]);
    }
  });

  test("the answer reader takes whole seconds from 1 to the server's largest", () => {
    for (const seconds of [1, 1800, 0xffff_ffff]) {
      expect(readClaimAnswer({ ticket_expires_in_seconds: seconds })).toEqual({ ticket_expires_in_seconds: seconds });
    }
    const wrong: unknown[] = [
      undefined,
      null,
      [],
      {},
      { ticket_expires_in_seconds: 0 },
      { ticket_expires_in_seconds: -1800 },
      { ticket_expires_in_seconds: 1.5 },
      { ticket_expires_in_seconds: 2 ** 32 },
      { ticket_expires_in_seconds: "1800" },
      { ticket_expires_in_seconds: null },
      { ticketExpiresInSeconds: 1800 },
    ];
    for (const json of wrong) expect([json, readClaimAnswer(json)]).toEqual([json, null]);
  });
});
