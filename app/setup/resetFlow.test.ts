// The logic of the reset without a screen (resetFlow.ts): the check of the code, the press that
// makes the new passkey in the same turn, the options it holds and for how long, and each answer,
// with requests and a page host the test answers by hand, and clocks it moves itself.
// SignInScreen.test.tsx proves the same through the screen.

import { describe, expect, test } from "nsh/test";
import type { Outcome } from "../api/client";
import type { PasskeyOutcome } from "../api/passkeys";
import type { ResetOptions } from "../api/signIn";
import { errorSentences, words } from "../wording";
import { namesRetry } from "./holding";
import { createResetFlow, type ResetPhase } from "./resetFlow";

const ID = "0b9f6c1e-5d0a-4f43-9d0c-2f3f6f0d7c11";
const CODE = "K7QM-4XPA";

/** Lets the promises that are due run. */
const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

/** Waits on the real clock, for a timer of the flow. */
const realWait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

function options(challenge: string, seconds = 600): Outcome<ResetOptions> {
  return { kind: "ok", value: { options: { challenge }, expires_in_seconds: seconds }, status: 200, requestId: ID };
}

function refusal(code: string, status = 403): Outcome<never> {
  return { kind: "error", code, status, requestId: ID };
}

const DONE: Outcome<true> = { kind: "ok", value: true, status: 200, requestId: ID };

/** A flow whose requests, page host and clocks the test drives. */
function harness(given: { supported?: boolean; promptLimitMs?: number } = {}) {
  const checked: { code: string; answer: (outcome: Outcome<ResetOptions>) => void; signal: AbortSignal }[] = [];
  const sent: { code: string; credential: Record<string, unknown>; answer: (outcome: Outcome<true>) => void; signal: AbortSignal }[] = [];
  const made: { options: Record<string, unknown>; answer: (outcome: PasskeyOutcome) => void }[] = [];
  const told: ["code" | "button" | "leave", string][] = [];
  const phases: ResetPhase[] = [];
  let done = 0;
  let cancels = 0;
  const clock = { wall: 1_000_000, mono: 0 };
  const flow = createResetFlow({
    requestOptions: (code, signal) => new Promise((answer) => checked.push({ code, answer, signal })),
    reset: (code, credential, signal) => new Promise((answer) => sent.push({ code, credential, answer, signal })),
    passkeys: {
      supported: () => Promise.resolve(given.supported ?? true),
      create: (held) => new Promise((answer) => made.push({ options: held, answer })),
      // A reset asks no passkey for its answer.
      get: () => Promise.resolve({ kind: "failed" }),
      cancel: () => void (cancels += 1),
    },
    tell: (target, sentence) => void told.push([target, sentence]),
    done: () => void (done += 1),
    clock: { wall: () => clock.wall, mono: () => clock.mono },
    promptLimitMs: given.promptLimitMs,
    onPhase: (phase) => void phases.push(phase),
  });
  return { flow, checked, sent, made, told, phases, clock, done: () => done, cancels: () => cancels };
}

/** A flow whose code the server took: it holds the options "c1". */
async function accepted(given: { promptLimitMs?: number; seconds?: number } = {}) {
  const built = harness(given);
  built.flow.change(CODE);
  built.flow.press();
  built.checked[0]!.answer(options("c1", given.seconds));
  await tick();
  return built;
}

describe("the check of the code", () => {
  test("the press sends the code, read as a setup code is: what cannot be seen is dropped, the rest goes as typed", async () => {
    const { flow, checked, made, phases } = harness();
    flow.change(" k7qm​ 4xpa\n");
    flow.press();
    expect(checked.map((request) => request.code)).toEqual(["k7qm4xpa"]);
    expect(made).toEqual([]);
    expect([flow.phase(), flow.status(), flow.ready()]).toEqual(["checking", words.reset.checkingCode, false]);
    checked[0]!.answer(options("c1"));
    await tick();
    expect([flow.phase(), flow.status(), flow.ready()]).toEqual(["idle", words.reset.accepted, true]);
    expect(phases).toEqual(["checking", "idle"]);
  });

  test("an empty field, or a text longer than the server reads: the field says so, and nothing is sent", () => {
    const { flow, checked, told } = harness();
    flow.press();
    expect(flow.codeError()).toBe(words.reset.empty);
    flow.change(" ​ ");
    flow.press();
    expect(flow.codeError()).toBe(words.reset.empty);
    flow.change("K".repeat(65));
    flow.press();
    expect(flow.codeError()).toBe(errorSentences.reset_code_malformed);
    expect(told).toEqual([
      ["code", words.reset.empty],
      ["code", words.reset.empty],
      ["code", errorSentences.reset_code_malformed],
    ]);
    expect(checked).toEqual([]);
  });

  test("malformed, wrong, expired: each is the field's error, told at the field, and the button reads Check the code", async () => {
    for (const code of ["reset_code_malformed", "reset_code_wrong", "reset_code_expired"] as const) {
      const { flow, checked, told } = harness();
      flow.change(CODE);
      flow.press();
      checked[0]!.answer(refusal(code));
      await tick();
      expect([code, flow.codeError(), flow.problem(), flow.ready()]).toEqual([code, errorSentences[code], null, false]);
      expect([code, told]).toEqual([code, [["code", errorSentences[code]]]]);
      expect([code, flow.phase(), flow.status()]).toEqual([code, "idle", ""]);
      expect(namesRetry(errorSentences[code])).toBe(false);
    }
  });

  test("a refused code typed back to a text that reads the same: the press shows the error again, and nothing is sent", async () => {
    const { flow, checked, told } = harness();
    flow.change(CODE);
    flow.press();
    checked[0]!.answer(refusal("reset_code_wrong"));
    await tick();
    flow.change("K7QM-4XP");
    expect(flow.codeError()).toBe(null);
    // Small letters and no hyphen: the same code to the server.
    flow.change("k7qm4xpa");
    expect(flow.codeError()).toBe(null);
    flow.press();
    expect(flow.codeError()).toBe(errorSentences.reset_code_wrong);
    expect(told.at(-1)).toEqual(["code", errorSentences.reset_code_wrong]);
    expect(checked).toHaveLength(1);
    // Another code is sent.
    flow.change("K7QM-4XPB");
    flow.press();
    expect(checked.map((request) => request.code)).toEqual([CODE, "K7QM-4XPB"]);
  });

  test("any other answer is a problem, told at the button, which reads Try again exactly when the sentence says so; the press checks again", async () => {
    const CASES: [Outcome<never>, string][] = [
      [refusal("busy", 503), errorSentences.busy],
      [refusal("not_ready", 503), errorSentences.not_ready],
      [refusal("wrong_origin"), errorSentences.wrong_origin],
      [{ kind: "unreachable" }, words.problems.unreachable],
      [{ kind: "timeout" }, words.problems.timeout],
    ];
    for (const [outcome, sentence] of CASES) {
      const { flow, checked, told } = harness();
      flow.change(CODE);
      flow.press();
      checked[0]!.answer(outcome);
      await tick();
      expect([sentence, flow.problem()?.sentence, flow.problem()?.retry]).toEqual([sentence, sentence, namesRetry(sentence)]);
      expect([sentence, told, flow.status(), flow.codeError()]).toEqual([sentence, [["button", sentence]], "", null]);
      flow.press();
      expect(checked).toHaveLength(2);
      expect(flow.problem()).toBe(null);
    }
  });

  test("options that come with 300 seconds or fewer cannot be used: the field says the code ends too soon, and names the command", async () => {
    const { flow, told, made } = await accepted({ seconds: 300 });
    expect(flow.codeError()).toBe(words.reset.ending);
    expect(told).toEqual([["code", words.reset.ending]]);
    expect([flow.ready(), flow.status()]).toEqual([false, ""]);
    expect(made).toEqual([]);
  });

  test("a second press while the server checks does nothing", () => {
    const { flow, checked } = harness();
    flow.change(CODE);
    flow.press();
    flow.press();
    expect(checked).toHaveLength(1);
    // The field is read-only meanwhile: a change is not taken.
    flow.change("other");
    expect(flow.typed()).toBe(CODE);
  });
});

describe("the new passkey", () => {
  test("with a checked code the press calls the page in the same turn: nothing is awaited before the call", async () => {
    const { flow, checked, made } = await accepted();
    flow.press();
    // No `await` between the press and this line.
    expect(made.map((request) => request.options)).toEqual([{ challenge: "c1" }]);
    expect([flow.phase(), flow.status()]).toEqual(["prompt", words.reset.makingPasskey]);
    expect(checked).toHaveLength(1);
  });

  test("right: the code goes again with the new passkey; on 200 the flow hands over, and the page lets go of the code", async () => {
    const { flow, made, sent, done, phases } = await accepted();
    flow.press();
    made[0]!.answer({ kind: "created", credential: { id: "new" } });
    await tick();
    expect([flow.phase(), flow.status()]).toEqual(["saving", words.reset.savingPasskey]);
    expect(sent.map((request) => [request.code, request.credential])).toEqual([[CODE, { id: "new" }]]);
    sent[0]!.answer(DONE);
    await tick();
    expect(done()).toBe(1);
    expect(flow.typed()).toBe("");
    expect(phases).toEqual(["checking", "idle", "prompt", "saving", "done"]);
  });

  test("a second press while the browser makes the passkey, or while the server saves it, calls nothing", async () => {
    const { flow, checked, made, sent } = await accepted();
    flow.press();
    flow.press();
    made[0]!.answer({ kind: "created", credential: { id: "new" } });
    await tick();
    flow.press();
    expect([checked.length, made.length, sent.length]).toEqual([1, 1, 1]);
  });

  test("a change of the field to another code drops the options: the button checks again; a text that reads the same keeps them", async () => {
    const { flow, checked, made } = await accepted();
    flow.change("k7qm 4xpa");
    expect(flow.ready()).toBe(true);
    flow.change("K7QM-4XPB");
    expect([flow.ready(), flow.status()]).toEqual([false, ""]);
    flow.press();
    expect(made).toEqual([]);
    expect(checked.map((request) => request.code)).toEqual([CODE, "K7QM-4XPB"]);
  });

  test("a check more than 5 minutes old is not used: the button reads Check the code again, the line says why, and the press checks", async () => {
    // One millisecond more than the 300 seconds: the options are stale at once.
    const { flow, checked, made } = await accepted({ seconds: 301 });
    expect(flow.ready()).toBe(true);
    await realWait(1100);
    expect([flow.ready(), flow.status()]).toEqual([false, words.reset.stale]);
    flow.press();
    expect(made).toEqual([]);
    expect(checked).toHaveLength(2);
  });

  test("after the computer slept, by either clock, the held options are not used: the press checks the code again", async () => {
    for (const which of ["wall", "mono"] as const) {
      const { flow, checked, made, clock } = await accepted();
      clock[which] += 301_000;
      flow.press();
      expect([which, made.length, checked.length, flow.phase()]).toEqual([which, 0, 2, "checking"]);
    }
  });

  test("the server refuses the code at the second request: the field's error, and the button checks again", async () => {
    for (const code of ["reset_code_expired", "reset_code_wrong"] as const) {
      const { flow, checked, made, sent, told } = await accepted();
      flow.press();
      made[0]!.answer({ kind: "created", credential: { id: "new" } });
      await tick();
      sent[0]!.answer(refusal(code, 410));
      await tick();
      expect([code, flow.codeError(), flow.ready(), flow.problem()]).toEqual([code, errorSentences[code], false, null]);
      expect(told.at(-1)).toEqual(["code", errorSentences[code]]);
      // No check runs by itself for a code that the server refused, and the same code is not sent again.
      flow.press();
      expect(checked).toHaveLength(1);
    }
  });

  test("a code of the passkey: a problem whose button reads Try again; the flow checks the code again by itself, and the next press makes the passkey", async () => {
    for (const code of ["passkey_expired", "passkey_refused", "passkey_not_discoverable", "passkey_busy"] as const) {
      const { flow, checked, made, sent, told } = await accepted();
      flow.press();
      made[0]!.answer({ kind: "created", credential: { id: "new" } });
      await tick();
      sent[0]!.answer(refusal(code));
      await tick();
      expect([code, flow.problem()?.sentence, flow.problem()?.retry]).toEqual([code, errorSentences[code], true]);
      expect(told.at(-1)).toEqual(["button", errorSentences[code]]);
      expect([code, flow.phase(), flow.status()]).toEqual([code, "idle", ""]);
      // The options are used up: new ones are asked for at once, with the same code, without a word.
      expect(checked.map((request) => request.code)).toEqual([CODE, CODE]);
      checked[1]!.answer(options("c2"));
      await tick();
      expect([code, flow.ready(), flow.problem()?.retry, flow.status()]).toEqual([code, true, true, ""]);
      flow.press();
      expect(made.map((request) => request.options)).toEqual([{ challenge: "c1" }, { challenge: "c2" }]);
    }
  });

  test("a press before the flow's own check has answered waits for it: the line says the passkey is being got ready, then that it can be made", async () => {
    const { flow, checked, made, sent } = await accepted();
    flow.press();
    made[0]!.answer({ kind: "created", credential: { id: "new" } });
    await tick();
    sent[0]!.answer(refusal("passkey_refused"));
    await tick();
    flow.press();
    expect([flow.waiting(), flow.status(), flow.problem()]).toEqual([true, words.reset.preparing, null]);
    expect(checked).toHaveLength(2);
    expect(made).toHaveLength(1);
    checked[1]!.answer(options("c2"));
    await tick();
    expect([flow.waiting(), flow.status(), flow.ready()]).toEqual([false, words.reset.ready, true]);
    flow.press();
    expect(made).toHaveLength(2);
  });

  test("the flow's own check fails after the server refused the passkey: a code that no longer works is the field's error, shown and not told; the button is not left busy", async () => {
    const { flow, checked, made, sent, told } = await accepted();
    flow.press();
    made[0]!.answer({ kind: "created", credential: { id: "new" } });
    await tick();
    // The server answered, and saved nothing: the code went for another reason.
    sent[0]!.answer(refusal("passkey_refused"));
    await tick();
    const before = told.length;
    checked[1]!.answer(refusal("reset_code_expired", 410));
    await tick();
    expect([flow.codeError(), flow.problem(), flow.ready(), flow.waiting()]).toEqual([errorSentences.reset_code_expired, null, false, false]);
    expect(told).toHaveLength(before);
  });

  test("a change of the field ends the flow's own check", async () => {
    const { flow, checked, made, sent } = await accepted();
    flow.press();
    made[0]!.answer({ kind: "created", credential: { id: "new" } });
    await tick();
    sent[0]!.answer(refusal("passkey_busy", 503));
    await tick();
    flow.change("K7QM-4XPB");
    expect(checked[1]!.signal.aborted).toBe(true);
    checked[1]!.answer(options("c2"));
    await tick();
    expect(flow.ready()).toBe(false);
  });
});

describe("the browser's prompt", () => {
  test("a closed prompt is no problem: the line says so, nothing goes to the server, and the next press uses the same options", async () => {
    const { flow, checked, made, sent, told } = await accepted();
    flow.press();
    made[0]!.answer({ kind: "cancelled" });
    await tick();
    expect([flow.phase(), flow.status(), flow.problem(), flow.ready()]).toEqual(["idle", words.reset.cancelled, null, true]);
    expect([sent.length, checked.length, told.length]).toEqual([0, 1, 0]);
    flow.press();
    expect(made.map((request) => request.options)).toEqual([{ challenge: "c1" }, { challenge: "c1" }]);
  });

  test("a prompt closed after the check grew too old: the line names the button as it reads now, Check the code", async () => {
    const { flow, made, clock } = await accepted();
    flow.press();
    clock.wall += 301_000;
    made[0]!.answer({ kind: "cancelled" });
    await tick();
    expect([flow.ready(), flow.status()]).toEqual([false, words.reset.stale]);
  });

  test("a browser without passkeys: said as the screen shows, and at the press; no code is sent", async () => {
    const early = harness({ supported: false });
    await tick();
    expect(early.flow.problem()?.sentence).toBe(words.account.passkey.unsupported);
    early.flow.change(CODE);
    early.flow.press();
    expect(early.checked).toEqual([]);
    expect(early.told).toEqual([["button", words.account.passkey.unsupported]]);

    const late = await accepted();
    late.flow.press();
    late.made[0]!.answer({ kind: "unsupported" });
    await tick();
    expect(late.flow.problem()).toMatchObject({ sentence: words.account.passkey.unsupported, retry: false });
    expect(late.sent).toEqual([]);
    late.flow.press();
    expect(late.made).toHaveLength(1);
  });

  test("what else the browser says: each has its sentence, and Try again where it can help", async () => {
    for (const kind of ["exists", "security", "unsuitable", "failed"] as const) {
      const { flow, made, sent, told } = await accepted();
      flow.press();
      made[0]!.answer({ kind });
      await tick();
      const sentence = words.account.passkey[kind];
      expect([kind, flow.problem()?.sentence, flow.problem()?.retry]).toEqual([kind, sentence, namesRetry(sentence)]);
      expect(told.at(-1)).toEqual(["button", sentence]);
      expect(sent).toEqual([]);
    }
  });

  test("a prompt that never answers: the flow closes it, takes the form back, and says so; a passkey that comes later is not sent", async () => {
    const { flow, made, sent, cancels } = await accepted({ promptLimitMs: 20 });
    flow.press();
    await realWait(60);
    expect(cancels()).toBe(1);
    expect([flow.phase(), flow.status(), flow.problem()]).toEqual(["idle", words.reset.noAnswer, null]);
    made[0]!.answer({ kind: "created", credential: { id: "late" } });
    await tick();
    expect(sent).toEqual([]);
  });

  test("the screen goes: the prompt is closed, the requests are given up, and the page lets go of the code", async () => {
    const mid = await accepted({ promptLimitMs: 20 });
    mid.flow.press();
    mid.flow.dispose();
    await realWait(60);
    expect(mid.cancels()).toBe(1);
    expect(mid.flow.typed()).toBe("");
    mid.made[0]!.answer({ kind: "created", credential: { id: "late" } });
    await tick();
    expect(mid.sent).toEqual([]);

    const checking = harness();
    checking.flow.change(CODE);
    checking.flow.press();
    checking.flow.dispose();
    expect(checking.checked[0]!.signal.aborted).toBe(true);
    expect(checking.flow.typed()).toBe("");
  });
});

/** A flow whose reset went out with the passkey "new": the test answers `sent[0]`. */
async function resetSent() {
  const built = await accepted();
  built.flow.press();
  built.made[0]!.answer({ kind: "created", credential: { id: "new" } });
  await tick();
  return built;
}

describe("the page shown again", () => {
  test("another tab used the code meanwhile: the options are dropped, the code is checked again, no press makes a passkey, and the field says the code no longer works", async () => {
    const { flow, checked, made, sent, told } = await accepted();
    expect(flow.ready()).toBe(true);
    flow.shownAgain();
    // The button reads Check the code at once, and the line that named Create a passkey goes.
    expect([flow.ready(), flow.status(), flow.phase()]).toEqual([false, "", "idle"]);
    expect(checked.map((request) => request.code)).toEqual([CODE, CODE]);
    // A press before the check has answered waits for it: nothing is made.
    flow.press();
    expect(made).toEqual([]);
    expect([flow.waiting(), flow.status()]).toEqual([true, words.reset.preparing]);
    checked[1]!.answer(refusal("reset_code_expired", 410));
    await tick();
    expect([flow.codeError(), flow.ready(), flow.waiting(), flow.problem()]).toEqual([errorSentences.reset_code_expired, false, false, null]);
    expect(told).toEqual([["code", errorSentences.reset_code_expired]]);
    flow.press();
    expect([made.length, sent.length, checked.length]).toEqual([0, 0, 2]);
  });

  test("the code works still: the button makes the passkey again, with the options of the new check, and the line says so without a press", async () => {
    const { flow, checked, made, told } = await accepted();
    flow.shownAgain();
    checked[1]!.answer(options("c2"));
    await tick();
    expect([flow.ready(), flow.status(), flow.problem()]).toEqual([true, words.reset.ready, null]);
    // The flow checked by itself: nothing is told.
    expect(told).toEqual([]);
    flow.press();
    expect(made.map((request) => request.options)).toEqual([{ challenge: "c2" }]);
  });

  test("the check cannot be made: the problem is shown, not told, and no passkey is made until a check passes", async () => {
    const { flow, checked, made, told } = await accepted();
    flow.shownAgain();
    checked[1]!.answer({ kind: "unreachable" });
    await tick();
    expect(flow.problem()).toMatchObject({ sentence: words.problems.unreachable, retry: true, source: "check" });
    expect([flow.ready(), told.length]).toEqual([false, 0]);
    flow.press();
    expect(made).toEqual([]);
    expect(checked).toHaveLength(3);
    checked[2]!.answer(options("c3"));
    await tick();
    flow.press();
    expect(made.map((request) => request.options)).toEqual([{ challenge: "c3" }]);
  });

  test("nothing is held: nothing is asked, before a check, while one runs, and after a refusal", async () => {
    const { flow, checked } = harness();
    flow.shownAgain();
    flow.change(CODE);
    flow.shownAgain();
    flow.press();
    flow.shownAgain();
    expect(checked).toHaveLength(1);
    checked[0]!.answer(refusal("reset_code_wrong"));
    await tick();
    flow.shownAgain();
    expect(checked).toHaveLength(1);
    expect(flow.codeError()).toBe(errorSentences.reset_code_wrong);
  });

  test("while the prompt is open it stays open; closed without a passkey, the options are not used again before the code is checked", async () => {
    const { flow, checked, made, cancels } = await accepted();
    flow.press();
    flow.shownAgain();
    expect([flow.phase(), cancels(), checked.length]).toEqual(["prompt", 0, 1]);
    made[0]!.answer({ kind: "cancelled" });
    await tick();
    expect([flow.ready(), flow.status(), checked.length]).toEqual([false, "", 2]);
    flow.press();
    expect(made).toHaveLength(1);
    checked[1]!.answer(options("c2"));
    await tick();
    expect([flow.ready(), flow.status()]).toEqual([true, words.reset.ready]);
    flow.press();
    expect(made.map((request) => request.options)).toEqual([{ challenge: "c1" }, { challenge: "c2" }]);
    // The next prompt starts anew: closed, it keeps its options.
    made[1]!.answer({ kind: "cancelled" });
    await tick();
    expect([flow.ready(), flow.status(), checked.length]).toEqual([true, words.reset.cancelled, 2]);
  });

  test("a check of the flow's own that was under way is made anew, and a press that waited for it waits on", async () => {
    const { flow, checked, sent } = await resetSent();
    sent[0]!.answer(refusal("passkey_busy", 503));
    await tick();
    flow.press();
    expect(flow.waiting()).toBe(true);
    flow.shownAgain();
    expect(checked[1]!.signal.aborted).toBe(true);
    expect(checked).toHaveLength(3);
    expect([flow.waiting(), flow.status()]).toEqual([true, words.reset.preparing]);
    // The answer of the check that was given up changes nothing.
    checked[1]!.answer(options("old"));
    await tick();
    expect(flow.ready()).toBe(false);
    checked[2]!.answer(options("c3"));
    await tick();
    expect([flow.waiting(), flow.ready(), flow.status()]).toEqual([false, true, words.reset.ready]);
  });

  test("the screen is gone, or the browser has no passkeys: nothing is asked", async () => {
    const gone = await accepted();
    gone.flow.dispose();
    gone.flow.shownAgain();
    expect(gone.checked).toHaveLength(1);
    const without = harness({ supported: false });
    await tick();
    without.flow.change(CODE);
    without.flow.shownAgain();
    expect(without.checked).toEqual([]);
  });
});

describe("a reset whose answer was lost", () => {
  const LOST: [string, Outcome<never>][] = [
    ["unreachable", { kind: "unreachable" }],
    ["timeout", { kind: "timeout" }],
    ["unreadable", { kind: "unreadable", status: 200, requestId: ID }],
    ["the server's own timeout", refusal("timeout", 504)],
  ];

  test("the server saved it, so the code no longer works: the screen says the new passkey may be saved, and tells it at the way back to the sign-in, not as the field's error", async () => {
    for (const [name, lost] of LOST) {
      const { flow, checked, sent, told } = await resetSent();
      sent[0]!.answer(lost);
      await tick();
      // First the problem of the request, at the button, which reads Try again.
      expect([name, flow.problem()?.retry, told.at(-1)?.[0]]).toEqual([name, true, "button"]);
      const before = told.length;
      // The flow's own check: the code is used.
      checked[1]!.answer(refusal("reset_code_expired", 410));
      await tick();
      expect([name, flow.problem()]).toEqual([name, { sentence: words.reset.maybeSaved, retry: false, source: "saved" }]);
      expect([name, flow.codeError(), flow.ready(), flow.waiting(), flow.status()]).toEqual([name, null, false, false, ""]);
      // Told once, at the way back.
      expect([name, told.slice(before)]).toEqual([name, [["leave", words.reset.maybeSaved]]]);
    }
    expect(namesRetry(words.reset.maybeSaved)).toBe(false);
  });

  test("a press with that code sends nothing and says it again; another code takes the sentence away, and is checked", async () => {
    const { flow, checked, made, sent, told } = await resetSent();
    sent[0]!.answer({ kind: "unreachable" });
    await tick();
    checked[1]!.answer(refusal("reset_code_expired", 410));
    await tick();
    flow.press();
    expect(told.slice(-2)).toEqual([["leave", words.reset.maybeSaved], ["leave", words.reset.maybeSaved]]);
    expect([checked.length, made.length, sent.length, flow.codeError()]).toEqual([2, 1, 1, null]);
    // A text that reads the same keeps it; another code does not.
    flow.change("k7qm4xpa");
    expect(flow.problem()?.source).toBe("saved");
    flow.change("K7QM-4XPB");
    expect(flow.problem()).toBe(null);
    flow.press();
    expect(checked.map((request) => request.code)).toEqual([CODE, CODE, "K7QM-4XPB"]);
    // Typed back, the first code says it again.
    checked[2]!.answer(refusal("reset_code_wrong"));
    await tick();
    flow.change(CODE);
    flow.press();
    expect(flow.problem()?.source).toBe("saved");
    expect(checked).toHaveLength(3);
  });

  test("the flow's own check fails too, and the person's press checks: the same sentence, at the way back", async () => {
    const { flow, checked, sent, told } = await resetSent();
    sent[0]!.answer({ kind: "timeout" });
    await tick();
    checked[1]!.answer({ kind: "unreachable" });
    await tick();
    expect(flow.problem()).toMatchObject({ sentence: words.problems.unreachable, source: "check" });
    flow.press();
    expect(checked).toHaveLength(3);
    checked[2]!.answer(refusal("reset_code_expired", 410));
    await tick();
    expect([flow.problem()?.sentence, flow.codeError(), flow.phase()]).toEqual([words.reset.maybeSaved, null, "idle"]);
    expect(told.at(-1)).toEqual(["leave", words.reset.maybeSaved]);
  });

  test("the code works still, so nothing was saved: the button makes the passkey again, and a code that ends later is the field's error", async () => {
    const { flow, checked, made, sent } = await resetSent();
    sent[0]!.answer({ kind: "unreachable" });
    await tick();
    checked[1]!.answer(options("c2"));
    await tick();
    expect([flow.ready(), flow.problem()?.source]).toEqual([true, "reset"]);
    flow.press();
    made[1]!.answer({ kind: "created", credential: { id: "newer" } });
    await tick();
    // This time the server answers: the code is used, by another reset.
    sent[1]!.answer(refusal("reset_code_expired", 410));
    await tick();
    expect([flow.codeError(), flow.problem()]).toEqual([errorSentences.reset_code_expired, null]);
  });
});
