// The logic of the sign-in without a screen (signInFlow.ts): the options it holds from the start,
// the press, which calls the page in the same turn, the recovery code, and each answer, with
// requests and a page host the test answers by hand, and clocks it moves itself.
// SignInScreen.test.tsx proves the same through the screen.

import { describe, expect, test } from "nsh/test";
import type { Outcome } from "../api/client";
import type { SignInAnswer } from "../api/generated/SignInAnswer";
import type { SignInOptions } from "../api/generated/SignInOptions";
import type { AssertionOutcome } from "../api/passkeys";
import { errorSentences, words } from "../wording";
import { namesRetry, PROMPT_LIMIT_MS } from "./holding";
import { createSignInFlow, type SignInPhase } from "./signInFlow";

const ID = "0b9f6c1e-5d0a-4f43-9d0c-2f3f6f0d7c11";

/** Lets the promises that are due run. */
const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

/** Waits on the real clock, for a timer of the flow. */
const realWait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

function options(challenge: string, seconds = 600): Outcome<SignInOptions> {
  return { kind: "ok", value: { options: { challenge }, expires_in_seconds: seconds }, status: 200, requestId: ID };
}

function refusal(code: string, status = 403): Outcome<never> {
  return { kind: "error", code, status, requestId: ID };
}

const SIGNED_IN: Outcome<SignInAnswer> = { kind: "ok", value: { session_expires_in_seconds: 604800 }, status: 200, requestId: ID };

/** A flow whose requests, page host and clocks the test drives. */
function harness(given: { supported?: boolean; promptLimitMs?: number } = {}) {
  const asked: { answer: (outcome: Outcome<SignInOptions>) => void; signal: AbortSignal }[] = [];
  const sent: { credential: Record<string, unknown>; code: string | null; answer: (outcome: Outcome<SignInAnswer>) => void; signal: AbortSignal }[] = [];
  const got: { options: Record<string, unknown>; answer: (outcome: AssertionOutcome) => void }[] = [];
  const told: ["code" | "button", string][] = [];
  const phases: SignInPhase[] = [];
  let signedIn = 0;
  let cancels = 0;
  let created = 0;
  const clock = { wall: 1_000_000, mono: 0 };
  const flow = createSignInFlow({
    requestOptions: (signal) => new Promise((answer) => asked.push({ answer, signal })),
    signIn: (credential, code, signal) => new Promise((answer) => sent.push({ credential, code, answer, signal })),
    passkeys: {
      supported: () => Promise.resolve(given.supported ?? true),
      // A sign-in makes no passkey.
      create: () => (created += 1, Promise.resolve({ kind: "failed" })),
      get: (held) => new Promise((answer) => got.push({ options: held, answer })),
      cancel: () => void (cancels += 1),
    },
    tell: (target, sentence) => void told.push([target, sentence]),
    signedIn: () => void (signedIn += 1),
    clock: { wall: () => clock.wall, mono: () => clock.mono },
    promptLimitMs: given.promptLimitMs,
    onPhase: (phase) => void phases.push(phase),
  });
  return { flow, asked, sent, got, told, phases, clock, signedIn: () => signedIn, cancels: () => cancels, created: () => created };
}

/** A flow that the page has told whether this browser can use passkeys: it has asked for its options, if it can. */
async function started(given: { supported?: boolean; promptLimitMs?: number } = {}) {
  const made = harness(given);
  await tick();
  return made;
}

/** A flow holding the options "c1". */
async function holding(given: { promptLimitMs?: number } = {}) {
  const made = await started(given);
  made.asked[0]!.answer(options("c1"));
  await tick();
  return made;
}

/** A flow whose passkey passed, and which the server then asked for a recovery code: it holds the options "c2". */
async function askedForACode() {
  const made = await holding();
  made.flow.press();
  made.got[0]!.answer({ kind: "signed", credential: { id: "k1" } });
  await tick();
  made.sent[0]!.answer(refusal("recovery_code_required", 401));
  await tick();
  made.asked[1]!.answer(options("c2"));
  await tick();
  return made;
}

describe("the options the sign-in holds", () => {
  test("it asks for them as the screen shows, before any press, once the page says this browser can use passkeys", async () => {
    const { asked, got } = harness();
    expect(asked).toEqual([]);
    await tick();
    expect(asked).toHaveLength(1);
    expect(got).toEqual([]);
  });

  test("a press that comes before the page has said so asks for the options itself, once", async () => {
    const { flow, asked } = harness();
    flow.press();
    expect(asked).toHaveLength(1);
    expect(flow.status()).toBe(words.signIn.preparing);
    await tick();
    expect(asked).toHaveLength(1);
  });

  test("with options in hand the press calls the page in the same turn: nothing is awaited before the call", async () => {
    const { flow, got, created } = await holding();
    flow.press();
    // No `await` between the press and this line: were one in the press before the call, the call
    // would come in a later turn, and this would see none.
    expect(got).toHaveLength(1);
    expect(got[0]!.options).toEqual({ challenge: "c1" });
    expect(flow.phase()).toBe("prompt");
    expect(flow.status()).toBe(words.signIn.askingPasskey);
    expect(created()).toBe(0);
  });

  test("a press before the options came asks no passkey: it says they are being got ready, then that the sign-in is ready, and the next press uses them", async () => {
    const { flow, asked, got } = await started();
    flow.press();
    expect(got).toEqual([]);
    expect(asked).toHaveLength(1);
    expect(flow.waiting()).toBe(true);
    expect(flow.status()).toBe(words.signIn.preparing);
    asked[0]!.answer(options("c1"));
    await tick();
    expect(flow.waiting()).toBe(false);
    expect(flow.status()).toBe(words.signIn.ready);
    flow.press();
    expect(got.map((request) => request.options)).toEqual([{ challenge: "c1" }]);
  });

  test("new ones are asked for when fewer than 300 seconds are left, and the press uses the new ones", async () => {
    const { flow, asked, got } = await started();
    // One millisecond more than the 300 seconds: the refresh comes at once.
    asked[0]!.answer(options("c1", 301));
    await tick();
    await realWait(1100);
    expect(asked).toHaveLength(2);
    asked[1]!.answer(options("c2"));
    await tick();
    flow.press();
    expect(got.map((request) => request.options)).toEqual([{ challenge: "c2" }]);
  });

  test("after the computer slept, by either clock, the held options are not used: the press asks for new ones", async () => {
    for (const which of ["wall", "mono"] as const) {
      const { flow, asked, got, clock } = await holding();
      clock[which] += 301_000;
      flow.press();
      expect([which, got.length, asked.length, flow.status()]).toEqual([which, 0, 2, words.signIn.preparing]);
    }
  });

  test("options with 300 seconds or fewer cannot be used: the answer counts as one that cannot be read, and nothing asks again by itself", async () => {
    const { flow, asked, got, told } = await started();
    asked[0]!.answer(options("c1", 300));
    await tick();
    await realWait(30);
    expect(asked).toHaveLength(1);
    expect(flow.problem()?.sentence).toBe(words.problems.unreadable);
    expect(flow.problem()?.answer).toEqual({ requestId: ID });
    // The flow fetched them by itself: the problem is shown, and told only at a press.
    expect(told).toEqual([]);
    flow.press();
    expect(got).toEqual([]);
    expect(asked).toHaveLength(2);
  });

  test("a server that cannot be reached as the screen shows: the problem is shown, not told, and its button reads Try again; the press asks again", async () => {
    const { flow, asked, told } = await started();
    asked[0]!.answer({ kind: "unreachable" });
    await tick();
    expect(flow.problem()).toMatchObject({ sentence: words.problems.unreachable, retry: true, source: "options" });
    expect(told).toEqual([]);
    flow.press();
    expect(flow.problem()).toBe(null);
    expect(flow.status()).toBe(words.signIn.preparing);
    asked[1]!.answer({ kind: "unreachable" });
    await tick();
    // This time the person asked: the problem is told, and the button is busy no longer.
    expect(told).toEqual([["button", words.problems.unreachable]]);
    expect(flow.waiting()).toBe(false);
    expect(flow.status()).toBe("");
    flow.press();
    asked[2]!.answer(options("c3"));
    await tick();
    expect(flow.problem()).toBe(null);
    expect(flow.status()).toBe(words.signIn.ready);
  });
});

describe("the passkey alone", () => {
  test("the answer of the passkey goes to the server without a code; on 200 the flow hands over, once", async () => {
    const { flow, got, sent, signedIn, phases } = await holding();
    flow.press();
    got[0]!.answer({ kind: "signed", credential: { id: "k1" } });
    await tick();
    expect(flow.phase()).toBe("sending");
    expect(flow.status()).toBe(words.signIn.signingIn);
    expect(sent.map((request) => [request.credential, request.code])).toEqual([[{ id: "k1" }, null]]);
    sent[0]!.answer(SIGNED_IN);
    await tick();
    expect(signedIn()).toBe(1);
    expect(phases).toEqual(["prompt", "sending", "done"]);
    expect(flow.status()).toBe("");
  });

  test("a second press while the browser asks for the passkey, or while the server signs in, calls nothing", async () => {
    const { flow, got, sent } = await holding();
    flow.press();
    flow.press();
    expect(got).toHaveLength(1);
    got[0]!.answer({ kind: "signed", credential: { id: "k1" } });
    await tick();
    flow.press();
    expect(got).toHaveLength(1);
    expect(sent).toHaveLength(1);
    sent[0]!.answer(SIGNED_IN);
    await tick();
    flow.press();
    expect(got).toHaveLength(1);
  });

  test("each answer of the server that is a problem: its sentence, told at the button, which reads Try again exactly when the sentence says so; new options at once", async () => {
    const CASES: [string, string][] = [
      ["sign_in_expired", errorSentences.sign_in_expired],
      ["sign_in_refused", errorSentences.sign_in_refused],
      ["sign_in_busy", errorSentences.sign_in_busy],
      ["busy", errorSentences.busy],
      ["wrong_host", errorSentences.wrong_host],
      ["not_ready", errorSentences.not_ready],
    ];
    for (const [code, sentence] of CASES) {
      const { flow, asked, got, sent, told } = await holding();
      flow.press();
      got[0]!.answer({ kind: "signed", credential: { id: "k1" } });
      await tick();
      sent[0]!.answer(refusal(code));
      await tick();
      expect([code, flow.problem()?.sentence, flow.problem()?.retry]).toEqual([code, sentence, namesRetry(sentence)]);
      expect([code, told]).toEqual([code, [["button", sentence]]]);
      expect([code, flow.phase(), flow.status(), flow.codeNeeded()]).toEqual([code, "idle", "", false]);
      // New options for the next press, which then calls the page with them.
      expect([code, asked.length]).toEqual([code, 2]);
      asked[1]!.answer(options("c2"));
      await tick();
      flow.press();
      expect([code, got.map((request) => request.options)]).toEqual([code, [{ challenge: "c1" }, { challenge: "c2" }]]);
    }
    // The three codes of the sign-in say to press Try again.
    for (const code of ["sign_in_expired", "sign_in_refused", "sign_in_busy"] as const) expect(namesRetry(errorSentences[code])).toBe(true);
  });

  test("no answer of the server: the problem says so, and Try again signs in with new options", async () => {
    const { flow, asked, got, sent, signedIn } = await holding();
    flow.press();
    got[0]!.answer({ kind: "signed", credential: { id: "k1" } });
    await tick();
    sent[0]!.answer({ kind: "timeout" });
    await tick();
    expect(flow.problem()).toMatchObject({ sentence: words.problems.timeout, retry: true });
    asked[1]!.answer(options("c2"));
    await tick();
    flow.press();
    got[1]!.answer({ kind: "signed", credential: { id: "k2" } });
    await tick();
    sent[1]!.answer(SIGNED_IN);
    await tick();
    expect(signedIn()).toBe(1);
  });

  test("the server signed the person in, but the browser kept no session: the form says to allow cookies, and is not left busy", async () => {
    const { flow, asked, got, sent, told } = await holding();
    flow.press();
    got[0]!.answer({ kind: "signed", credential: { id: "k1" } });
    await tick();
    sent[0]!.answer(SIGNED_IN);
    await tick();
    expect(flow.phase()).toBe("done");
    flow.stuck();
    expect(flow.phase()).toBe("idle");
    expect(flow.problem()).toMatchObject({ sentence: words.signIn.notKept, retry: false });
    expect(told.at(-1)).toEqual(["button", words.signIn.notKept]);
    expect(asked).toHaveLength(2);
  });
});

describe("the browser's prompt", () => {
  test("a closed prompt is no problem: the line says so, nothing goes to the server, and the next press uses the same options", async () => {
    for (const kind of ["cancelled", "aborted"] as const) {
      const { flow, asked, got, sent, told } = await holding();
      flow.press();
      got[0]!.answer({ kind });
      await tick();
      expect([kind, flow.phase(), flow.status(), flow.problem()]).toEqual([kind, "idle", words.signIn.cancelled, null]);
      expect([kind, sent.length, asked.length, told]).toEqual([kind, 0, 1, []]);
      flow.press();
      expect(got.map((request) => request.options)).toEqual([{ challenge: "c1" }, { challenge: "c1" }]);
    }
  });

  test("a browser without passkeys, at the press: the problem says to open the address elsewhere, and no more options are asked for", async () => {
    const { flow, asked, got, sent, told } = await holding();
    flow.press();
    got[0]!.answer({ kind: "unsupported" });
    await tick();
    expect(flow.problem()).toMatchObject({ sentence: words.signIn.passkey.unsupported, retry: false, source: "browser" });
    expect(told).toEqual([["button", words.signIn.passkey.unsupported]]);
    expect(flow.status()).toBe("");
    flow.press();
    expect(got).toHaveLength(1);
    expect(sent).toEqual([]);
    expect(asked).toHaveLength(1);
    expect(told).toHaveLength(2);
  });

  test("a browser without passkeys, said as the screen shows: the problem stands before any press, and the server is asked for nothing", async () => {
    const { flow, asked, got, told } = await started({ supported: false });
    expect(flow.problem()?.sentence).toBe(words.signIn.passkey.unsupported);
    expect(told).toEqual([]);
    flow.press();
    expect(got).toEqual([]);
    expect(asked).toEqual([]);
    expect(told).toEqual([["button", words.signIn.passkey.unsupported]]);
  });

  test("a press came before the page said that this browser has no passkeys: its request is given up, and the button is busy no longer", async () => {
    const { flow, asked } = harness({ supported: false });
    flow.press();
    expect(flow.waiting()).toBe(true);
    await tick();
    expect(asked[0]!.signal.aborted).toBe(true);
    expect([flow.waiting(), flow.status(), flow.problem()?.sentence]).toEqual([false, "", words.signIn.passkey.unsupported]);
  });

  test("what else the browser says: an address that does not fit says where to sign in; the rest say Try again", async () => {
    const CASES = [
      ["security", words.signIn.passkey.security, false],
      ["failed", words.signIn.passkey.failed, true],
      ["exists", words.signIn.passkey.failed, true],
      ["unsuitable", words.signIn.passkey.failed, true],
    ] as const;
    for (const [kind, sentence, retry] of CASES) {
      const { flow, got, sent } = await holding();
      flow.press();
      got[0]!.answer({ kind });
      await tick();
      expect([kind, flow.problem()?.sentence, flow.problem()?.retry]).toEqual([kind, sentence, retry]);
      expect(sent).toEqual([]);
    }
  });

  test("the wait for it ends a little past the 300 seconds the options give it", () => {
    expect(PROMPT_LIMIT_MS).toBe(330_000);
  });

  test("a prompt that never answers: the flow closes it, takes the form back, and says so; an answer that comes later is not sent", async () => {
    const { flow, got, sent, cancels } = await holding({ promptLimitMs: 20 });
    flow.press();
    await realWait(60);
    expect(cancels()).toBe(1);
    expect([flow.phase(), flow.status(), flow.problem()]).toEqual(["idle", words.signIn.noAnswer, null]);
    got[0]!.answer({ kind: "signed", credential: { id: "late" } });
    await tick();
    expect(sent).toEqual([]);
    // The form is the person's again: a press asks the browser anew.
    flow.press();
    expect(got).toHaveLength(2);
  });

  test("a prompt that answers in time stops the wait: nothing is closed later", async () => {
    const { flow, got, cancels } = await holding({ promptLimitMs: 20 });
    flow.press();
    got[0]!.answer({ kind: "cancelled" });
    await tick();
    await realWait(60);
    expect(cancels()).toBe(0);
    expect(flow.status()).toBe(words.signIn.cancelled);
  });

  test("the screen goes mid-prompt: the prompt is closed once, and an answer that comes anyway is not sent", async () => {
    const { flow, got, sent, cancels } = await holding({ promptLimitMs: 20 });
    flow.press();
    flow.dispose();
    await realWait(60);
    expect(cancels()).toBe(1);
    got[0]!.answer({ kind: "signed", credential: { id: "late" } });
    await tick();
    expect(sent).toEqual([]);
  });

  test("the screen goes while options are asked for, or while the server signs in: each request is given up", async () => {
    const first = await started();
    first.flow.dispose();
    expect(first.asked[0]!.signal.aborted).toBe(true);
    const second = await holding();
    second.flow.press();
    second.got[0]!.answer({ kind: "signed", credential: { id: "k1" } });
    await tick();
    second.flow.dispose();
    expect(second.sent[0]!.signal.aborted).toBe(true);
    expect(second.cancels()).toBe(0);
  });
});

describe("the recovery code", () => {
  test("asked for: the field appears with the server's sentence as its error, told at the field, and new options are fetched", async () => {
    const { flow, asked, told } = await askedForACode();
    expect(flow.codeNeeded()).toBe(true);
    expect(flow.codeError()).toBe(errorSentences.recovery_code_required);
    expect(told).toEqual([["code", errorSentences.recovery_code_required]]);
    expect(flow.problem()).toBe(null);
    expect([flow.phase(), flow.status()]).toEqual(["idle", ""]);
    // The passkey that passed used the first options up.
    expect(asked).toHaveLength(2);
  });

  test("a press with the field empty, or with more than 64 characters: the field says so, and neither the browser nor the server is asked", async () => {
    const { flow, got, sent, told } = await askedForACode();
    flow.press();
    expect(flow.codeError()).toBe(words.signIn.codeMissing);
    flow.change("   ");
    expect(flow.codeError()).toBe(null);
    flow.press();
    expect(flow.codeError()).toBe(words.signIn.codeMissing);
    flow.change("x".repeat(65));
    flow.press();
    expect(flow.codeError()).toBe(words.signIn.codeTooLong);
    expect(told.slice(1)).toEqual([
      ["code", words.signIn.codeMissing],
      ["code", words.signIn.codeMissing],
      ["code", words.signIn.codeTooLong],
    ]);
    expect(got).toHaveLength(1);
    expect(sent).toHaveLength(1);
    // 64 characters, the most the server takes, go.
    flow.change("x".repeat(64));
    flow.press();
    expect(got).toHaveLength(2);
  });

  test("right: the press calls the page at once, and sends the passkey's answer together with the code, as typed", async () => {
    const { flow, got, sent, signedIn } = await askedForACode();
    flow.change(" abcd-efgh ");
    flow.press();
    // No `await` between the press and this line.
    expect(got.map((request) => request.options)).toEqual([{ challenge: "c1" }, { challenge: "c2" }]);
    got[1]!.answer({ kind: "signed", credential: { id: "k2" } });
    await tick();
    expect([sent[1]!.credential, sent[1]!.code]).toEqual([{ id: "k2" }, " abcd-efgh "]);
    sent[1]!.answer(SIGNED_IN);
    await tick();
    expect(signedIn()).toBe(1);
    // The code is used: the page lets go of it.
    expect(flow.code()).toBe("");
  });

  test("wrong: the field's error, told at the field; typed back to the same text, the press shows the error again and asks nobody", async () => {
    const { flow, asked, got, sent, told } = await askedForACode();
    flow.change("abcd-efgh");
    flow.press();
    got[1]!.answer({ kind: "signed", credential: { id: "k2" } });
    await tick();
    sent[1]!.answer(refusal("recovery_code_wrong"));
    await tick();
    expect(flow.codeError()).toBe(errorSentences.recovery_code_wrong);
    expect(told.at(-1)).toEqual(["code", errorSentences.recovery_code_wrong]);
    expect(flow.problem()).toBe(null);
    expect(flow.code()).toBe("abcd-efgh");
    expect(asked).toHaveLength(3);
    asked[2]!.answer(options("c3"));
    await tick();
    // A change takes the error away; the same text again brings it back at the press.
    flow.change("abcd-efg");
    expect(flow.codeError()).toBe(null);
    flow.change("abcd-efgh");
    expect(flow.codeError()).toBe(null);
    flow.press();
    expect(flow.codeError()).toBe(errorSentences.recovery_code_wrong);
    expect(told.at(-1)).toEqual(["code", errorSentences.recovery_code_wrong]);
    expect(got).toHaveLength(2);
    expect(sent).toHaveLength(2);
    // Another code goes.
    flow.change("wxyz-1234");
    flow.press();
    expect(got).toHaveLength(3);
    got[2]!.answer({ kind: "signed", credential: { id: "k3" } });
    await tick();
    expect(sent[2]!.code).toBe("wxyz-1234");
  });

  test("a field's error takes the place of a problem shown before, and the button reads Sign in again", async () => {
    const { flow, asked, got, sent } = await askedForACode();
    flow.change("abcd-efgh");
    flow.press();
    got[1]!.answer({ kind: "signed", credential: { id: "k2" } });
    await tick();
    sent[1]!.answer(refusal("sign_in_busy", 503));
    await tick();
    expect(flow.problem()?.retry).toBe(true);
    asked[2]!.answer(options("c3"));
    await tick();
    flow.change("");
    flow.press();
    expect(flow.codeError()).toBe(words.signIn.codeMissing);
    expect(flow.problem()).toBe(null);
  });

  test("a refused code is not sent again however it is typed: the case, spaces and hyphens do not make it another code, and O, I and L read as 0, 1 and 1", async () => {
    const { flow, asked, got, sent, told } = await askedForACode();
    flow.change("ABCD-1234-EFGH-5678");
    flow.press();
    got[1]!.answer({ kind: "signed", credential: { id: "k2" } });
    await tick();
    sent[1]!.answer(refusal("recovery_code_wrong"));
    await tick();
    asked[2]!.answer(options("c3"));
    await tick();
    for (const typed of ["abcd-1234-efgh-5678", " ABCD 1234 EFGH 5678 ", "abcd1234efgh5678", "ABCD–1234–EFGH–5678", "ABCD-I234-EFGH-5678", "ABCD-l234-EFGH-5678"]) {
      flow.change(typed);
      expect([typed, flow.codeError()]).toEqual([typed, null]);
      flow.press();
      expect([typed, flow.codeError(), told.at(-1)]).toEqual([typed, errorSentences.recovery_code_wrong, ["code", errorSentences.recovery_code_wrong]]);
      // Neither the browser nor the server is asked.
      expect([typed, got.length, sent.length]).toEqual([typed, 2, 2]);
    }
  });

  test("every refused code is remembered for as long as the screen stands: X refused, Y refused, X typed back is not sent", async () => {
    const { flow, asked, got, sent } = await askedForACode();
    const X = "ABCD-1234-EFGH-5678";
    const Y = "WXYZ-9876-PQRS-5432";
    for (const [typed, turn] of [[X, 1], [Y, 2]] as const) {
      flow.change(typed);
      flow.press();
      got[turn]!.answer({ kind: "signed", credential: { id: `k${turn}` } });
      await tick();
      sent[turn]!.answer(refusal("recovery_code_wrong"));
      await tick();
      asked[turn + 1]!.answer(options(`c${turn + 2}`));
      await tick();
    }
    expect(sent.map((request) => request.code)).toEqual([null, X, Y]);
    for (const typed of [X, X.toLowerCase(), Y, "wxyz 9876 pqrs 5432"]) {
      flow.change(typed);
      flow.press();
      expect([typed, flow.codeError(), got.length, sent.length]).toEqual([typed, errorSentences.recovery_code_wrong, 3, 3]);
    }
    // A third code goes.
    flow.change("WXYZ-9876-PQRS-5433");
    flow.press();
    expect(got).toHaveLength(4);
  });

  test("spaces around a code do not count towards its length, and a text of characters that show nothing is an empty field", async () => {
    const { flow, got } = await askedForACode();
    // 64 characters that count, and spaces between them: the server takes it, so it goes.
    flow.change("x".repeat(32) + " ".repeat(10) + "x".repeat(32));
    flow.press();
    expect([flow.codeError(), got.length]).toEqual([null, 2]);
    const other = await askedForACode();
    other.flow.change("\u200B\u00AD ");
    other.flow.press();
    expect([other.flow.codeError(), other.got.length]).toEqual([words.signIn.codeMissing, 1]);
  });

  test("the screen goes: the page lets go of the code", async () => {
    const { flow } = await askedForACode();
    flow.change("abcd-efgh");
    flow.dispose();
    expect(flow.code()).toBe("");
  });
});

describe("the button's words and the sentence shown", () => {
  test("a problem takes the line under the button away: options that cannot be fetched do not leave \"Press Sign in\" beside Try again", async () => {
    const { flow, asked, got, clock } = await holding();
    flow.press();
    got[0]!.answer({ kind: "cancelled" });
    await tick();
    expect(flow.status()).toBe(words.signIn.cancelled);
    clock.wall += 301_000;
    flow.press();
    asked[1]!.answer({ kind: "unreachable" });
    await tick();
    expect(flow.problem()?.retry).toBe(true);
    expect(flow.status()).toBe("");
  });

  /** Whether what is shown agrees with the one button: no sentence that names Sign in stands beside a button that reads Try again. */
  const agrees = (flow: ReturnType<typeof harness>["flow"]) => !(flow.codeError() !== null && flow.problem()?.retry === true);

  test("new options cannot be fetched after the server asked for a recovery code: the field's error stands alone, and the button reads Sign in", async () => {
    for (const code of ["recovery_code_required", "recovery_code_wrong"] as const) {
      const { flow, asked, got, sent, told } = await holding();
      flow.press();
      got[0]!.answer({ kind: "signed", credential: { id: "k1" } });
      await tick();
      sent[0]!.answer(refusal(code, 401));
      await tick();
      expect(flow.codeError()).toBe(errorSentences[code]);
      const before = told.length;
      // The flow's own request for new options fails.
      asked[1]!.answer({ kind: "unreachable" });
      await tick();
      expect([code, flow.codeError(), flow.problem(), agrees(flow)]).toEqual([code, errorSentences[code], null, true]);
      expect(told).toHaveLength(before);
      // The person types a code and presses Sign in: that press asks again, and its problem is shown and told alone.
      flow.change("ABCD-1234-EFGH-5678");
      flow.press();
      expect([code, asked.length, flow.status(), got.length]).toEqual([code, 3, words.signIn.preparing, 1]);
      asked[2]!.answer({ kind: "unreachable" });
      await tick();
      expect([code, flow.problem()?.sentence, flow.problem()?.retry, flow.codeError(), agrees(flow)]).toEqual([code, words.problems.unreachable, true, null, true]);
      expect(told.at(-1)).toEqual(["button", words.problems.unreachable]);
      // Try again: the options come, and the next press signs in with the code.
      flow.press();
      asked[3]!.answer(options("c4"));
      await tick();
      flow.press();
      expect(got).toHaveLength(2);
    }
  });

  test("the refresh of the options fails under a standing error of the field: nothing is added to it", async () => {
    const { flow, asked, got, sent } = await holding();
    flow.press();
    got[0]!.answer({ kind: "signed", credential: { id: "k1" } });
    await tick();
    sent[0]!.answer(refusal("recovery_code_required", 401));
    await tick();
    // One millisecond more than the 300 seconds: the refresh comes at once.
    asked[1]!.answer(options("c2", 301));
    await tick();
    await realWait(1100);
    expect(asked).toHaveLength(3);
    asked[2]!.answer({ kind: "timeout" });
    await tick();
    expect([flow.codeError(), flow.problem(), agrees(flow)]).toEqual([errorSentences.recovery_code_required, null, true]);
  });

  test("a press that waits for options, then a press with the field emptied, then no options: the problem of the first press takes the error's place", async () => {
    const { flow, asked, clock } = await askedForACode();
    flow.change("ABCD-1234-EFGH-5678");
    clock.wall += 301_000;
    flow.press();
    expect(flow.waiting()).toBe(true);
    flow.change("");
    flow.press();
    expect(flow.codeError()).toBe(words.signIn.codeMissing);
    asked[2]!.answer({ kind: "unreachable" });
    await tick();
    expect([flow.problem()?.retry, flow.codeError(), agrees(flow)]).toEqual([true, null, true]);
  });

  test("the flow says each phase as it enters it, in the same turn as the press", async () => {
    const { flow, phases } = await holding();
    flow.press();
    expect(phases).toEqual(["prompt"]);
  });
});
