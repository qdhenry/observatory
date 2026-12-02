// The logic of step 2 without a screen (accountFlow.ts): the order of the press, and the rules of
// the options the app holds, with requests and a page host the test answers by hand, and clocks it
// moves itself. AccountScreen.test.tsx proves the same through the screen; these prove what a
// screen test cannot see, chiefly that the press calls the page in the same turn.

import { describe, expect, test } from "nsh/test";
import { EMPTY_DRAFT, type Draft, type FieldName } from "../api/account";
import type { Outcome } from "../api/client";
import type { AccountAnswer } from "../api/generated/AccountAnswer";
import type { AccountOptions } from "../api/generated/AccountOptions";
import type { PasskeyOutcome } from "../api/passkeys";
import { errorSentences, words } from "../wording";
import { createAccountFlow, namesRetry, PROMPT_LIMIT_MS, type Leaving, type Phase } from "./accountFlow";

const ID = "0b9f6c1e-5d0a-4f43-9d0c-2f3f6f0d7c11";
const FILLED: Draft = { name: "Ada Byron", email: "ada@northwind.example", organisation: "Northwind Freight" };

/** Lets the promises that are due run. */
const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

function options(challenge: string, seconds = 600): Outcome<AccountOptions> {
  return { kind: "ok", value: { options: { challenge }, expires_in_seconds: seconds }, status: 200, requestId: ID };
}

function refusal(code: string): Outcome<never> {
  return { kind: "error", code, status: 403, requestId: ID };
}

/** Waits on the real clock, for a timer of the flow. */
const realWait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

/** A flow whose requests, page host and clocks the test drives. `promptLimitMs` shortens the wait for the browser's prompt. */
function harness(initial: Draft | null = null, promptLimitMs?: number) {
  const asked: { draft: Draft; answer: (outcome: Outcome<AccountOptions>) => void; signal: AbortSignal }[] = [];
  const claims: { credential: Record<string, unknown>; answer: (outcome: Outcome<AccountAnswer>) => void }[] = [];
  const made: { options: Record<string, unknown>; answer: (outcome: PasskeyOutcome) => void }[] = [];
  const told: [FieldName | "button", string][] = [];
  const left: Leaving[] = [];
  const phases: Phase[] = [];
  let cancels = 0;
  const clock = { wall: 1_000_000, mono: 0 };
  const flow = createAccountFlow({
    requestOptions: (draft, signal) => new Promise((answer) => asked.push({ draft, answer, signal })),
    createAccount: (credential) => new Promise((answer) => claims.push({ credential, answer })),
    passkeys: {
      supported: () => Promise.resolve(true),
      create: (given) => new Promise((answer) => made.push({ options: given, answer })),
      // Step 2 makes a passkey, and never asks one for its answer.
      get: () => Promise.resolve({ kind: "failed" }),
      cancel: () => void (cancels += 1),
    },
    initial,
    tell: (target, sentence) => void told.push([target, sentence]),
    leave: (leaving) => void left.push(leaving),
    clock: { wall: () => clock.wall, mono: () => clock.mono },
    settleMs: 5,
    promptLimitMs,
    onPhase: (phase) => void phases.push(phase),
  });
  /** Types `draft` into the fields and leaves the last one, as the person does. */
  const type = (draft: Draft) => {
    for (const field of ["name", "email", "organisation"] as const) flow.change(field, draft[field]);
    flow.settle();
  };
  return { flow, asked, claims, made, told, left, phases, clock, type, cancels: () => cancels };
}

/** A flow holding options "c1" for the filled fields. */
async function holding(promptLimitMs?: number) {
  const given = harness(null, promptLimitMs);
  given.type(FILLED);
  given.asked[0]!.answer(options("c1"));
  await tick();
  return given;
}

describe("the press", () => {
  test("with options in hand it calls the page in the same turn: nothing is awaited before the call", async () => {
    const { flow, made } = await holding();
    flow.press();
    // No `await` between the press and this line: were one in the press before the call, the call
    // would come in a later turn, and this would see none.
    expect(made).toHaveLength(1);
    expect(made[0]!.options).toEqual({ challenge: "c1" });
    expect(flow.phase()).toBe("prompt");
  });

  test("a second press while the page makes the passkey, or while the account is created, calls nothing", async () => {
    const { flow, made, claims } = await holding();
    flow.press();
    flow.press();
    expect(made).toHaveLength(1);
    made[0]!.answer({ kind: "created", credential: { id: "k" } });
    await tick();
    expect(flow.phase()).toBe("creating");
    flow.press();
    expect(made).toHaveLength(1);
    expect(claims).toHaveLength(1);
  });

  test("without options it calls nothing: it asks for them, says so, and the next press makes the passkey", async () => {
    const { flow, asked, made, type } = harness();
    type(FILLED);
    flow.press();
    expect(made).toEqual([]);
    expect(flow.waiting()).toBe(true);
    expect(flow.status()).toBe(words.account.preparing);
    asked[0]!.answer(options("c1"));
    await tick();
    expect(flow.waiting()).toBe(false);
    expect(flow.status()).toBe(words.account.ready);
    flow.press();
    expect(made).toHaveLength(1);
  });

  test("with fields missing it tells each, the first first, and asks nothing", () => {
    const { flow, asked, told } = harness();
    flow.change("email", "ada@");
    flow.press();
    expect(asked).toEqual([]);
    expect(told).toEqual([["name", words.account.nameMissing]]);
    expect(flow.errors()).toEqual({ name: words.account.nameMissing, email: words.account.emailMissing, organisation: words.account.organisationMissing });
  });
});

describe("the options the app holds", () => {
  test("one request at a time: a change while one runs waits for its answer, which is dropped, as it is for fields that changed", async () => {
    const { flow, asked, made, type } = harness();
    type(FILLED);
    expect(asked).toHaveLength(1);
    flow.change("name", "Ada King");
    flow.settle();
    expect(asked).toHaveLength(1);
    asked[0]!.answer(options("c1"));
    await tick();
    expect(asked.map((request) => request.draft.name)).toEqual(["Ada Byron", "Ada King"]);
    // The answer for "Ada Byron" was not kept: a press now calls nothing.
    flow.press();
    expect(made).toEqual([]);
    asked[1]!.answer(options("c2"));
    await tick();
    flow.press();
    expect(made.map((call) => call.options)).toEqual([{ challenge: "c2" }]);
  });

  test("once a request goes out, the options held before are not used: the server may hold the new ones", async () => {
    const { flow, asked, made } = await holding();
    flow.change("name", "Ada King");
    flow.settle();
    flow.change("name", "Ada Byron");
    // The fields are as they were, but a request for others went out.
    flow.press();
    expect(made).toEqual([]);
    asked[1]!.answer(options("c2"));
    await tick();
    expect(asked.map((request) => request.draft.name)).toEqual(["Ada Byron", "Ada King", "Ada Byron"]);
    asked[2]!.answer(options("c3"));
    await tick();
    flow.press();
    expect(made.map((call) => call.options)).toEqual([{ challenge: "c3" }]);
  });

  test("options held with 300 seconds or fewer left, by either clock, are not used", async () => {
    for (const clockName of ["wall", "mono"] as const) {
      const sooner = await holding();
      sooner.clock[clockName] += 299_000;
      sooner.flow.press();
      expect([clockName, sooner.made.length]).toEqual([clockName, 1]);
      const later = await holding();
      later.clock[clockName] += 300_000;
      later.flow.press();
      expect([clockName, later.made.length, later.asked.length]).toEqual([clockName, 0, 2]);
    }
  });

  test("options that come with 300 seconds or fewer send the person back to step 1, with the fields, which the flow lets go of", async () => {
    const { flow, asked, left, type } = harness();
    type(FILLED);
    asked[0]!.answer(options("c1", 300));
    await tick();
    expect(left).toEqual([{ to: "setup-code", reason: "ending", draft: FILLED }]);
    expect(flow.fields()).toEqual(EMPTY_DRAFT);
  });

  test("a field the server refuses is not asked about again until it changes; the press tells it", async () => {
    const { flow, asked, told, type } = harness();
    type(FILLED);
    asked[0]!.answer(refusal("email_malformed"));
    await tick();
    expect(flow.errors().email).toBe(errorSentences.email_malformed);
    expect(told).toEqual([]);
    flow.press();
    expect(asked).toHaveLength(1);
    expect(told).toEqual([["email", errorSentences.email_malformed]]);
    flow.change("email", "ada@northwind.example.org");
    flow.settle();
    expect(asked).toHaveLength(2);
    expect(flow.errors().email).toBe(null);
  });

  test("fields filled in again after step 1 are asked about at once", () => {
    const { asked } = harness(FILLED);
    expect(asked.map((request) => request.draft)).toEqual([FILLED]);
  });

  test("a refused field typed back to the refused text shows its sentence again, and the press tells that sentence once and sends nothing", async () => {
    const { flow, asked, told, type } = harness();
    type(FILLED);
    asked[0]!.answer(refusal("email_malformed"));
    await tick();
    flow.change("email", `${FILLED.email}x`);
    expect(flow.errors().email).toBe(null);
    flow.change("email", FILLED.email);
    // The press comes before the typing has settled: the press itself puts the error back.
    flow.press();
    expect(flow.errors().email).toBe(errorSentences.email_malformed);
    expect(told).toEqual([["email", errorSentences.email_malformed]]);
    expect(asked).toHaveLength(1);
    expect(flow.waiting()).toBe(false);
    expect(flow.status()).toBe("");
    // And once the typing has settled, the error stands again without a press.
    flow.change("email", `${FILLED.email}x`);
    flow.change("email", FILLED.email);
    flow.settle();
    expect(flow.errors().email).toBe(errorSentences.email_malformed);
    expect(asked).toHaveLength(1);
  });

  test("a press that waited for options, answered already_claimed: the button is busy no longer, also when the screen stays", async () => {
    const { flow, asked, left, type } = harness();
    type(FILLED);
    flow.press();
    expect(flow.waiting()).toBe(true);
    asked[0]!.answer(refusal("already_claimed"));
    await tick();
    expect(left).toEqual([{ to: "sign-in", reason: "already_claimed" }]);
    expect(flow.waiting()).toBe(false);
    // The server still names step 2: the form says what the server said, and no line stands beside it.
    flow.stuck("already_claimed");
    expect(flow.waiting()).toBe(false);
    expect(flow.status()).toBe("");
    expect(flow.problem()).toMatchObject({ sentence: errorSentences.already_claimed, retry: false });
  });
});

describe("the button's words and the sentence shown", () => {
  test("a problem takes the line beside the button away: a refresh that fails does not leave \"Press Create a passkey\" beside it", async () => {
    const { flow, made, asked, clock } = await holding();
    flow.press();
    // The options ran short while the prompt was open: new ones are asked for once it is closed.
    clock.mono += 301_000;
    made[0]!.answer({ kind: "cancelled" });
    await tick();
    expect(flow.status()).toBe(words.account.cancelled);
    expect(asked).toHaveLength(2);
    asked[1]!.answer({ kind: "unreachable" });
    await tick();
    expect(flow.problem()).toMatchObject({ sentence: words.problems.unreachable, retry: true });
    expect(flow.status()).toBe("");
  });

  test("busy says to press Try again, so the button reads Try again; every problem's button agrees with its sentence", async () => {
    const { flow, made, claims } = await holding();
    flow.press();
    made[0]!.answer({ kind: "created", credential: { id: "k" } });
    await tick();
    claims[0]!.answer(refusal("busy"));
    await tick();
    expect(flow.problem()).toMatchObject({ sentence: errorSentences.busy, retry: true });
    expect(namesRetry(errorSentences.busy)).toBe(true);
    expect(namesRetry(errorSentences.wrong_host)).toBe(false);
    expect(namesRetry(words.account.passkey.failed)).toBe(true);
    expect(namesRetry(words.account.passkey.security)).toBe(false);
  });

  test("a field's error, which names Create a passkey, takes the place of an earlier problem whose button read Try again", async () => {
    const { flow, made, claims, asked, told } = await holding();
    flow.press();
    made[0]!.answer({ kind: "created", credential: { id: "k" } });
    await tick();
    claims[0]!.answer(refusal("passkey_refused"));
    await tick();
    expect(flow.problem()?.retry).toBe(true);
    asked[1]!.answer(options("c2"));
    await tick();
    flow.change("email", "ada@northwind.example.org");
    flow.settle();
    asked[2]!.answer(refusal("email_malformed"));
    await tick();
    expect(flow.errors().email).toBe(errorSentences.email_malformed);
    expect(flow.problem()).toBe(null);
    // Shown while the person types, not told: only the claim's problem was.
    expect(told).toEqual([["button", errorSentences.passkey_refused]]);
  });
});

describe("the browser's prompt", () => {
  test("the wait for it ends a little past the 300 seconds the options give it", () => {
    expect(PROMPT_LIMIT_MS).toBe(330_000);
  });

  test("a prompt that never answers: the flow closes it, takes the fields back, and says that no passkey was made; a passkey that comes later is not sent", async () => {
    // The stand-in's `cancel` gets no answer either: the flow leaves the phase all the same.
    const { flow, made, claims, phases, cancels } = await holding(20);
    flow.press();
    expect(flow.phase()).toBe("prompt");
    await realWait(60);
    expect(cancels()).toBe(1);
    expect(flow.phase()).toBe("editing");
    expect(flow.status()).toBe(words.account.noAnswer);
    expect(flow.problem()).toBe(null);
    expect(phases).toEqual(["prompt", "editing"]);
    made[0]!.answer({ kind: "created", credential: { id: "late" } });
    await tick();
    expect(claims).toEqual([]);
    expect(flow.phase()).toBe("editing");
    // The button works again: the next press asks the browser anew.
    flow.press();
    expect(made).toHaveLength(2);
    expect(flow.phase()).toBe("prompt");
  });

  test("a prompt that answers in time stops the wait: nothing is closed later, and the line stays", async () => {
    const { flow, made, cancels } = await holding(20);
    flow.press();
    made[0]!.answer({ kind: "cancelled" });
    await tick();
    await realWait(60);
    expect(cancels()).toBe(0);
    expect(flow.status()).toBe(words.account.cancelled);
  });

  test("the screen goes mid-prompt: the wait stops with it, and the prompt is closed once", async () => {
    const { flow, cancels } = await holding(20);
    flow.press();
    flow.dispose();
    await realWait(60);
    expect(cancels()).toBe(1);
  });

  test("the flow says each phase as it enters it, in the same turn as the press", async () => {
    const { flow, made, claims, phases } = await holding();
    flow.press();
    expect(phases).toEqual(["prompt"]);
    made[0]!.answer({ kind: "created", credential: { id: "k" } });
    await tick();
    expect(phases).toEqual(["prompt", "creating"]);
    claims[0]!.answer(refusal("passkey_refused"));
    await tick();
    expect(phases).toEqual(["prompt", "creating", "editing"]);
  });
});

describe("after the press", () => {
  test("a closed prompt keeps the options, which the server still holds: the next press uses them", async () => {
    const { flow, made, asked } = await holding();
    flow.press();
    made[0]!.answer({ kind: "cancelled" });
    await tick();
    expect(flow.status()).toBe(words.account.cancelled);
    flow.press();
    expect(made.map((call) => call.options)).toEqual([{ challenge: "c1" }, { challenge: "c1" }]);
    expect(asked).toHaveLength(1);
  });

  test("after the claim's answer the options are used up: a code of the passkey asks for new ones at once", async () => {
    const { flow, made, claims, asked } = await holding();
    flow.press();
    made[0]!.answer({ kind: "created", credential: { id: "k" } });
    await tick();
    claims[0]!.answer(refusal("passkey_refused"));
    await tick();
    expect(flow.problem()).toMatchObject({ sentence: errorSentences.passkey_refused, retry: true });
    expect(asked).toHaveLength(2);
  });

  test("the account made: the fields are let go of, and the flow leaves", async () => {
    const { flow, made, claims, left } = await holding();
    flow.press();
    made[0]!.answer({ kind: "created", credential: { id: "k" } });
    await tick();
    expect(claims[0]!.credential).toEqual({ id: "k" });
    claims[0]!.answer({ kind: "ok", value: { session_expires_in_seconds: 604800 }, status: 200, requestId: ID });
    await tick();
    expect(left).toEqual([{ to: "created" }]);
    expect(flow.fields()).toEqual(EMPTY_DRAFT);
    expect(flow.dispose()).toEqual(EMPTY_DRAFT);
  });

  test("the screen goes mid-prompt: the prompt is closed, and a passkey that comes anyway is not sent", async () => {
    const { flow, made, claims, cancels } = await holding();
    flow.press();
    expect(flow.dispose()).toEqual(FILLED);
    expect(cancels()).toBe(1);
    made[0]!.answer({ kind: "created", credential: { id: "k" } });
    await tick();
    expect(claims).toEqual([]);
  });

  test("the screen goes while options are asked for: the request is cancelled", () => {
    const { flow, asked, type } = harness();
    type(FILLED);
    flow.dispose();
    expect(asked[0]!.signal.aborted).toBe(true);
  });
});
