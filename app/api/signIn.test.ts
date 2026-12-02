// The calls of the sign-in, the sign-out and the reset (signIn.ts): what each sends, and what each
// reader takes. The screens' tests prove the calls against a faked server; these prove the shapes.

import { describe, expect, test } from "nsh/test";
import { LONGEST_TYPED } from "./claim";
import type { Client, Outcome, Path, Reader } from "./client";
import {
  getMe,
  LONGEST_RECOVERY_CODE,
  ME_PATH,
  readMe,
  readResetAnswer,
  readResetOptions,
  readSignInAnswer,
  readSignInOptions,
  requestResetOptions,
  requestSignInOptions,
  RESET_OPTIONS_PATH,
  RESET_PATH,
  resetPasskey,
  SIGN_IN_OPTIONS_PATH,
  SIGN_IN_PATH,
  SIGN_OUT_PATH,
  signIn,
  signOut,
} from "./signIn";

/** A client that records what it is asked to send, and reads the JSON the test gives. */
function recording(json: unknown) {
  const sent: { method: string; path: Path; body?: unknown }[] = [];
  const answer = <T>(read: Reader<T>): Promise<Outcome<T>> => {
    const value = read(json);
    return Promise.resolve(value === null ? { kind: "unreadable", status: 200, requestId: null } : { kind: "ok", value, status: 200, requestId: null });
  };
  const client: Client = {
    get: (path, read) => (sent.push({ method: "GET", path }), answer(read)),
    post: (path, body, read) => (sent.push({ method: "POST", path, body }), answer(read)),
  };
  return { client, sent };
}

describe("what each call sends", () => {
  test("the options of a sign-in, and the sign-out: the body {}", async () => {
    const options = recording({ options: { challenge: "c" }, expires_in_seconds: 600 });
    expect(await requestSignInOptions(options.client)).toMatchObject({ kind: "ok", value: { options: { challenge: "c" }, expires_in_seconds: 600 } });
    expect(options.sent).toEqual([{ method: "POST", path: SIGN_IN_OPTIONS_PATH, body: {} }]);
    const out = recording(undefined);
    expect(await signOut(out.client)).toMatchObject({ kind: "ok", value: true });
    expect(out.sent).toEqual([{ method: "POST", path: SIGN_OUT_PATH, body: {} }]);
    expect([SIGN_IN_OPTIONS_PATH, SIGN_OUT_PATH]).toEqual(["/api/v1/sign-in/options", "/api/v1/sign-out"]);
  });

  test("the sign-in: the passkey's answer alone, or with the recovery code as typed", async () => {
    const { client, sent } = recording({ session_expires_in_seconds: 604800 });
    expect(await signIn(client, { id: "k" }, null)).toMatchObject({ kind: "ok", value: { session_expires_in_seconds: 604800 } });
    await signIn(client, { id: "k" }, " Tulip anchor-7 ");
    expect(sent).toEqual([
      { method: "POST", path: SIGN_IN_PATH, body: { credential: { id: "k" } } },
      { method: "POST", path: SIGN_IN_PATH, body: { credential: { id: "k" }, recovery_code: " Tulip anchor-7 " } },
    ]);
    // No key for a code that is not there: the server refuses a key it does not know.
    expect(Object.keys(sent[0]!.body as object)).toEqual(["credential"]);
    expect(SIGN_IN_PATH).toBe("/api/v1/sign-in");
    expect(LONGEST_RECOVERY_CODE).toBe(64);
    // The server reads both codes with one limit (`LONGEST_TYPED` in its setup/code.rs).
    expect(LONGEST_RECOVERY_CODE).toBe(LONGEST_TYPED);
  });

  test("who is signed in: a GET", async () => {
    const me = { name: "Ada Byron", email: "ada@northwind.example", organisation_name: "Northwind Freight", roles: ["org_admin"] };
    const { client, sent } = recording(me);
    expect(await getMe(client)).toMatchObject({ kind: "ok", value: me });
    expect(sent).toEqual([{ method: "GET", path: ME_PATH }]);
    expect(ME_PATH).toBe("/api/v1/me");
  });

  test("the reset: the code for its options, then the code with the new passkey", async () => {
    const check = recording({ options: { challenge: "c" }, expires_in_seconds: 540 });
    expect(await requestResetOptions(check.client, "K7QM-4XPA")).toMatchObject({ kind: "ok", value: { expires_in_seconds: 540 } });
    expect(check.sent).toEqual([{ method: "POST", path: RESET_OPTIONS_PATH, body: { code: "K7QM-4XPA" } }]);
    const done = recording({});
    expect(await resetPasskey(done.client, "K7QM-4XPA", { id: "new" })).toMatchObject({ kind: "ok", value: true });
    expect(done.sent).toEqual([{ method: "POST", path: RESET_PATH, body: { code: "K7QM-4XPA", credential: { id: "new" } } }]);
    expect([RESET_OPTIONS_PATH, RESET_PATH]).toEqual(["/api/v1/reset/options", "/api/v1/reset"]);
  });
});

describe("what each reader takes", () => {
  test("options: an object, and whole seconds above 0; anything else is refused", () => {
    for (const read of [readSignInOptions, readResetOptions]) {
      expect(read({ options: { challenge: "c" }, expires_in_seconds: 600, more: 1 })).toEqual({ options: { challenge: "c" }, expires_in_seconds: 600 });
      for (const junk of [
        null,
        [],
        "x",
        {},
        { options: [], expires_in_seconds: 600 },
        { options: null, expires_in_seconds: 600 },
        { options: {}, expires_in_seconds: 0 },
        { options: {}, expires_in_seconds: 1.5 },
        { options: {}, expires_in_seconds: "600" },
        { options: {}, expires_in_seconds: 2 ** 32 },
      ]) {
        expect([JSON.stringify(junk), read(junk)]).toEqual([JSON.stringify(junk), null]);
      }
    }
  });

  test("the sign-in's answer: whole seconds above 0", () => {
    expect(readSignInAnswer({ session_expires_in_seconds: 604800 })).toEqual({ session_expires_in_seconds: 604800 });
    for (const junk of [null, {}, { session_expires_in_seconds: 0 }, { session_expires_in_seconds: "1" }]) expect(readSignInAnswer(junk)).toBe(null);
  });

  test("who is signed in: three texts and the roles' names", () => {
    const me = { name: "Ada Byron", email: "ada@northwind.example", organisation_name: "Northwind Freight", roles: ["org_admin"] };
    expect(readMe({ ...me, later: true })).toEqual(me);
    expect(readMe({ ...me, roles: [] })).toEqual({ ...me, roles: [] });
    for (const junk of [null, {}, { ...me, name: 1 }, { ...me, email: null }, { ...me, organisation_name: undefined }, { ...me, roles: "org_admin" }, { ...me, roles: [1] }]) {
      expect(readMe(junk)).toBe(null);
    }
  });

  test("the reset's answer: an object, also one that a newer server adds fields to; no body is refused", () => {
    expect(readResetAnswer({})).toBe(true);
    expect(readResetAnswer({ later: 1 })).toBe(true);
    for (const junk of [undefined, null, [], "ok"]) expect(readResetAnswer(junk)).toBe(null);
  });
});
