// The calls of setup's first step, against a faked server: the probe app (app/testing/ClientProbe.tsx)
// sends each call, and the network routes below answer as the server's routes do.

import { describe, expect, open, test } from "nsh/test";
import { CLAIM_URL, STATUS_URL } from "../testing/origin";
import { CLAIM_PATH, codeReading, LONGEST_TYPED, prepareCode, readClaimAnswer, readStatus, STATUS_PATH } from "./claim";
import reading from "./setup-code-reading.json";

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

describe("preparing a typed code", () => {
  // The server's reading is not copied here. The shared file setup-code-reading.json holds its
  // cases and the characters it drops, and the server's tests hold `SetupCode::read` to the same
  // file (crates/observatory-server/src/setup/code.rs).
  type Ranges = readonly (readonly [number, number])[];
  const ranges = (lists: readonly (readonly string[])[][]): Ranges =>
    lists.flat().map(([first, last]) => [Number.parseInt(first!, 16), Number.parseInt(last!, 16)] as const);
  const holds = (list: Ranges, point: number) => list.some(([first, last]) => first <= point && point <= last);
  /** White space and the characters that show no letter: the server drops them and does not count them. */
  const UNSEEN = ranges([reading.white_space, reading.format_and_ignorable]);
  /** Every character that the server drops wherever it stands: those, and the dashes. */
  const DROPPED = ranges([reading.white_space, reading.format_and_ignorable, reading.dashes]);
  const WIDE_OFFSET = 0xfee0;

  /** What the server reads from what the app sends for `typed`: its 8 symbols, or null when it is no code. */
  function readAfterPreparing(typed: string): string | null {
    const prepared = prepareCode(typed);
    if (prepared.kind !== "ready") return null;
    const read = codeReading(prepared.code);
    const symbols = [...read];
    return symbols.length === 8 && symbols.every((symbol) => reading.alphabet.includes(symbol)) ? read : null;
  }

  /** A small random source with a fixed seed, so a failure can be run again. */
  function random(seed: number): () => number {
    let state = seed;
    return () => {
      state = (state * 1103515245 + 12345) % 2 ** 31;
      return state / 2 ** 31;
    };
  }

  test("every case of the shared file: the server reads what the app sends as the case says", () => {
    expect(reading.cases.length).toBeGreaterThan(40);
    for (const entry of reading.cases) {
      // Where the app's NFKC folds more than the server, the case says what the app's text reads as.
      const expected = "app" in entry ? entry.app : entry.code;
      expect([entry.why, readAfterPreparing(entry.typed)]).toEqual([entry.why, expected]);
    }
  });

  test("for every code point: what the app drops, the server drops too, and a text with what the server drops reads as the code", async () => {
    const ENGINE_UNSEEN = /^[\s\p{Cf}\p{Default_Ignorable_Code_Point}]$/u;
    let dropped = 0;
    for (let point = 0; point <= 0x10ffff; point += 1) {
      // A long run that never gives way is stopped: it gives way once in every 65,536 code points.
      if (point % 0x10000 === 0) await new Promise((resolve) => setTimeout(resolve, 0));
      if (point >= 0xd800 && point <= 0xdfff) continue;
      const letter = String.fromCodePoint(point);
      const typed = `K7QM${letter}4XPA`;
      // What JavaScript takes for white space, a format character or a default-ignorable code point
      // is in the shared file, so the server drops it too: a newer Unicode in the engine fails here.
      if (ENGINE_UNSEEN.test(letter)) expect([point, holds(UNSEEN, point)]).toEqual([point, true]);
      // What `prepareCode` drops, also after NFKC, the server drops too.
      const prepared = prepareCode(typed);
      if (prepared.kind === "ready" && prepared.code === "K7QM4XPA") expect([point, holds(UNSEEN, point)]).toEqual([point, true]);
      if (holds(DROPPED, point)) {
        dropped += 1;
        expect([point, readAfterPreparing(typed)]).toEqual([point, "K7QM4XPA"]);
      }
    }
    expect(dropped).toBeGreaterThan(4000);
  }, 60_000);

  test("the app's NFKC takes the wide forms of ASCII as ASCII, as the server does", () => {
    const [first, last] = reading.wide.map((hex) => Number.parseInt(hex, 16));
    expect([first, last]).toEqual([0xff01, 0xff5e]);
    for (let point = first!; point <= last!; point += 1) {
      expect([point, String.fromCodePoint(point).normalize("NFKC")]).toEqual([point, String.fromCodePoint(point - WIDE_OFFSET)]);
    }
  });

  test("a random text of symbols, in small or wide letters, between characters the server drops, reads as its symbols", () => {
    const next = random(20261130);
    const pick = <T,>(from: readonly T[]): T => from[Math.floor(next() * from.length)]!;
    const symbols = [...reading.alphabet];
    const wide = (letter: string) => String.fromCodePoint(letter.codePointAt(0)! + WIDE_OFFSET);
    const forms = (symbol: string) => [symbol, symbol.toLowerCase(), wide(symbol), wide(symbol.toLowerCase())];
    const droppedLetter = () => {
      const [first, last] = pick(DROPPED);
      return String.fromCodePoint(first + Math.floor(next() * (last - first + 1)));
    };
    for (let round = 0; round < 2000; round += 1) {
      let typed = "";
      let code = "";
      for (let place = 0; place < 8; place += 1) {
        while (next() < 0.25) typed += droppedLetter();
        const symbol = pick(symbols);
        typed += pick(forms(symbol));
        code += symbol;
      }
      while (next() < 0.25) typed += droppedLetter();
      expect([typed, readAfterPreparing(typed)]).toEqual([typed, code]);
    }
  });

  test("two texts that the server reads as one code have one reading; another code has another", () => {
    const same = ["ABCD-1234", "abcd 1234", "ABCD1234", "abcd–1234", "ABCD−1234"];
    for (const text of same) expect([text, codeReading(text)]).toEqual([text, "ABCD1234"]);
    expect(codeReading("ABCO-ILL0")).toBe(codeReading("abc0 1110"));
    expect(codeReading("ABCD-1235")).not.toBe(codeReading("ABCD-1234"));
  });

  test("letters, digits and dashes are sent as they were typed", () => {
    for (const typed of ["K7QM-4XPA", "k7qm4xpa", "KOQM-ILPA", "K7QM–4XPA", "K7QM−4XPA"]) {
      expect([typed, prepareCode(typed)]).toEqual([typed, { kind: "ready", code: typed }]);
    }
  });

  test("a text the app cannot judge is sent for the server to judge", () => {
    for (const typed of ["K7QM-4XP", "K7QM-4XPAB", "K7QU-4XPA", "setup code", "-", "😀"]) {
      expect([typed, prepareCode(typed).kind]).toEqual([typed, "ready"]);
    }
  });

  test("nothing but white space is empty, and is not sent", () => {
    for (const typed of ["", " ", "\t\n", " 　", "​﻿", "\u0085"]) {
      expect([typed, prepareCode(typed)]).toEqual([typed, { kind: "empty" }]);
    }
  });

  test("more characters than the server takes is too long, and is not sent; up to that many is sent", () => {
    expect(LONGEST_TYPED).toBe(64);
    expect(prepareCode("A".repeat(LONGEST_TYPED)).kind).toBe("ready");
    expect(prepareCode("A".repeat(LONGEST_TYPED + 1))).toEqual({ kind: "too-long" });
    // Counted as the server counts, in characters: an emoji is one.
    expect(prepareCode("😀".repeat(LONGEST_TYPED)).kind).toBe("ready");
    // The white space that goes is not counted, by the server either.
    expect(prepareCode(`${" ".repeat(200)}K7QM-4XPA${" ".repeat(200)}`)).toEqual({ kind: "ready", code: "K7QM-4XPA" });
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
