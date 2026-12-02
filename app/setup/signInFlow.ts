// What the sign-in does, apart from how it looks: the options it holds, the press, the recovery
// code, and the answers (step F4 of wiki/plans/install-and-claim.md). SignInScreen.tsx draws it,
// and moves the focus where it says; signInFlow.test.ts drives it without a screen.
//
// The order that keeps the person's press alive, as at step 2 (accountFlow.ts). A browser uses a
// passkey only in answer to the person's own press, and work that waits after the press uses that
// up. So the sign-in's options are fetched before the press: from the moment the screen shows,
// once the page has said that this browser can use passkeys (a browser that cannot asks the
// server for nothing).
// The press then calls the page host script first, with nothing awaited before it, and only if
// the flow holds options with more than 300 of their seconds left. A press without such options
// asks no passkey: it asks for options now and says so.
//
// The options the flow holds:
//
// - One request runs at a time. New options replace the browser's cookie of the sign-in's state
//   (crates/observatory-server/src/sign_in.rs), so from the moment a request goes out, nothing is
//   held until its answer comes.
// - Options are held while more than `NEW_OPTIONS_BEFORE_SECONDS` of `expires_in_seconds` are
//   left, on two clocks (holding.ts). New ones are fetched before that.
// - Options that come with 300 seconds or fewer cannot be used, and the server never gives such:
//   the answer counts as one that cannot be read, and nothing asks again by itself.
// - While the browser asks for the passkey and the server signs the person in, nothing is fetched.
// - A prompt that the person closed sent nothing: the options held are used again.
// - After every answer of the server to a sign-in, new options are fetched at once: a passkey that
//   passed used them up (also when the server then asks for a recovery code, or refuses it), and
//   `sign_in_expired` says the server no longer takes them. Another tab that asked for options
//   replaced this page's cookie: its sign-in then answers `sign_in_expired`, and this page asks again.
//
// The recovery code. While single sign-on works, the first org admin's account needs a code of
// its recovery kit as well as the passkey, and the server answers the passkey alone with
// `recovery_code_required`. The flow then shows one field, with that sentence as its error, and
// the next press sends the passkey's answer together with the code, as typed: the server cleans
// it. The flow checks only what it can be sure of: a field that is empty, and a text longer than
// the server takes, both as the server counts them (`prepareCode` of api/claim.ts: a recovery code
// is read by the rules of a setup code, crates/observatory-server/src/recovery.rs).
// `recovery_code_wrong` is the field's error. The flow remembers every code that the server
// refused, by its reading (`codeReading`: what the server reads from it, whatever its case, spaces
// and hyphens), for as long as the screen stands. Typed back to a text that reads as one of them,
// the field shows the error again at the press, and neither the passkey nor the server is asked:
// each try of a code is another prompt of the browser and a flagged event of the audit log, of
// which the server records ten a day. The code and the refused readings are kept in the page's
// memory only, and let go once the person is signed in or the screen goes.
//
// The browser's prompt has an end of its own (`PROMPT_LIMIT_MS` in holding.ts): after it the flow
// closes the prompt and takes the form back, whether or not the page answers that.
//
// The button's words agree with the sentence shown. It reads "Try again" only under a problem
// whose sentence says to press Try again (`namesRetry`). A field's error names the form's button,
// Sign in, so it takes the place of a problem shown before it. A problem clears the line under the
// button, which says what to do next and no longer holds. The newest thing shown decides, as at
// step 2 (accountFlow.ts), so two sentences never name two buttons:
//
// - A problem of options that the flow fetched by itself, while an error of the field stands,
//   waits: it is not shown, and the button goes on reading Sign in, as the error says. The press
//   that follows the person's change of the field asks for options again, and shows and tells
//   what is wrong then.
// - A problem that answers the person's own press is the newest: an error of the field that
//   still stood goes.
//
// What the person is told. The flow tells (moves the focus, or announces where the focus already
// is: `tell`) only in answer to the person's own act. A problem of the options that it fetched by
// itself is shown, unless an error of the field stands, and told at the next press.

import { signal, untracked } from "nsh";
import type { Outcome, Problem } from "../api/client";
import type { SignInAnswer } from "../api/generated/SignInAnswer";
import type { SignInOptions } from "../api/generated/SignInOptions";
import { codeReading, prepareCode } from "../api/claim";
import type { AssertionOutcome, PasskeyFailure, Passkeys } from "../api/passkeys";
import { sentenceForError, words } from "../wording";
import { freshForMs, isFresh, namesRetry, pageClock, PROMPT_LIMIT_MS, promptLimit, type Clock, type Timed } from "./holding";
import { describeProblem } from "./problems";

/** A problem that is not about the field: its sentence, its answer if one came, and whether trying again can help. */
export interface SignInProblem {
  readonly sentence: string;
  readonly answer?: { readonly requestId: string | null };
  /** Whether the sentence says to press Try again: the button then reads so. */
  readonly retry: boolean;
  /** What it came from. A problem of the options' request goes once options come. */
  readonly source: "options" | "sign-in" | "browser";
}

/** Where the flow is: the person may press, the browser asks for the passkey, the server signs in, or it is done. */
export type SignInPhase = "idle" | "prompt" | "sending" | "done";

export interface SignInDeps {
  readonly requestOptions: (signal: AbortSignal) => Promise<Outcome<SignInOptions>>;
  /** Sends the passkey's answer, with the recovery code when the server asked for one. */
  readonly signIn: (credential: Record<string, unknown>, recoveryCode: string | null, signal: AbortSignal) => Promise<Outcome<SignInAnswer>>;
  readonly passkeys: Passkeys;
  /** Tells a sentence: the screen moves the focus to the field or the button, or announces it there. */
  readonly tell: (target: "code" | "button", sentence: string) => void;
  /** The server signed the person in: the screen hands over to the app. */
  readonly signedIn: () => void;
  readonly clock?: Clock;
  /** How long the browser's prompt may take; `PROMPT_LIMIT_MS` unless a test gives another. */
  readonly promptLimitMs?: number;
  /** Told each phase as the flow enters it, in the same turn: the app must not take the screen away mid-sign-in. */
  readonly onPhase?: (phase: SignInPhase) => void;
}

interface Held extends Timed {
  readonly kind: "held";
  readonly options: Record<string, unknown>;
}

/** What the flow knows of the options. */
type Slot = { readonly kind: "none" } | { readonly kind: "asking" } | Held | { readonly kind: "failed" };

/** The sentence for what the browser said instead of the passkey's answer. A sign-in has no sentence of its own for a device that cannot keep a passkey. */
function browserSentence(kind: Exclude<PasskeyFailure, "cancelled" | "aborted">): string {
  return kind === "unsupported" || kind === "security" ? words.signIn.passkey[kind] : words.signIn.passkey.failed;
}

function browserProblem(kind: Exclude<PasskeyFailure, "cancelled" | "aborted">): SignInProblem {
  const sentence = browserSentence(kind);
  return { sentence, retry: namesRetry(sentence), source: "browser" };
}

function requestProblem(outcome: Problem, source: "options" | "sign-in"): SignInProblem {
  const described = describeProblem(outcome);
  return { ...described, retry: namesRetry(described.sentence), source };
}

/** The two answers that are about the recovery code: they show the field, and are its error. */
const CODE_ANSWERS: ReadonlySet<string> = new Set(["recovery_code_required", "recovery_code_wrong"]);

export type SignInFlow = ReturnType<typeof createSignInFlow>;

export function createSignInFlow(deps: SignInDeps) {
  const clock = deps.clock ?? pageClock;
  const problem = signal<SignInProblem | null>(null);
  const status = signal("");
  const phase = signal<SignInPhase>("idle");
  /** A press came while no options were held: the button is busy until they come. */
  const waiting = signal(false);
  /** This browser cannot use passkeys: nothing is fetched. */
  const unsupported = signal(false);
  /** The server asked for a recovery code: the field is shown from then on. */
  const codeNeeded = signal(false);
  const code = signal("");
  const codeError = signal<string | null>(null);

  let slot: Slot = { kind: "none" };
  let asking: AbortController | null = null;
  let refreshTimer: ReturnType<typeof setTimeout> | null = null;
  /** The readings of the codes that the server refused: a text that reads as one of them is not sent again. */
  const refused = new Set<string>();
  let gone = false;
  const prompt = promptLimit(deps.promptLimitMs ?? PROMPT_LIMIT_MS);
  /** Ends the sign-in's request when the screen goes. */
  const work = new AbortController();

  const setPhase = (next: SignInPhase) => {
    phase.set(next);
    deps.onPhase?.(next);
  };

  /** Shows a problem. The line under the button says what to do next, and no longer holds: it goes. */
  const showProblem = (shown: SignInProblem) => {
    problem.set(shown);
    status.set("");
  };

  /** Shows what is wrong with the code, and tells it. Its sentence names the form's button, so a problem shown before gives way. */
  const refuseCode = (sentence: string) => {
    codeNeeded.set(true);
    codeError.set(sentence);
    if (!untracked(unsupported)) problem.set(null);
    status.set("");
    deps.tell("code", sentence);
  };

  const stopRefresh = () => {
    if (refreshTimer !== null) clearTimeout(refreshTimer);
    refreshTimer = null;
  };

  /** Fetches new options before the held ones come within 300 seconds of their end. */
  const scheduleRefresh = (held: Held) => {
    stopRefresh();
    refreshTimer = setTimeout(() => {
      refreshTimer = null;
      if (slot === held) slot = { kind: "none" };
      pump();
    }, freshForMs(held, clock));
  };

  /** Asks for options when none are held and nothing stands in the way. */
  const pump = () => {
    if (gone || untracked(phase) !== "idle" || untracked(unsupported)) return;
    if (asking !== null) return;
    if (slot.kind === "held" && isFresh(slot, clock)) return;
    // The server could not be asked: a press asks again.
    if (slot.kind === "failed") return;
    void ask();
  };

  const ask = async () => {
    const controller = new AbortController();
    asking = controller;
    // From here on the browser's cookie may be for these options in place of any the flow held.
    slot = { kind: "asking" };
    stopRefresh();
    const answer = await deps.requestOptions(controller.signal);
    if (asking !== controller) return;
    asking = null;
    if (answer.kind === "cancelled" || gone) return;
    const told = untracked(waiting);
    waiting.set(false);
    // Options that cannot outlast the browser's prompt are an answer the server never gives.
    const outcome: Outcome<SignInOptions> =
      answer.kind === "ok" && !isFresh({ seconds: answer.value.expires_in_seconds, wall: clock.wall(), mono: clock.mono() }, clock)
        ? { kind: "unreadable", status: answer.status, requestId: answer.requestId }
        : answer;
    if (outcome.kind === "ok") {
      const held: Held = {
        kind: "held",
        options: outcome.value.options,
        seconds: outcome.value.expires_in_seconds,
        wall: clock.wall(),
        mono: clock.mono(),
      };
      slot = held;
      scheduleRefresh(held);
      if (untracked(problem)?.source === "options") problem.set(null);
      if (told) status.set(words.signIn.ready);
      return;
    }
    slot = { kind: "failed" };
    if (untracked(codeError) !== null) {
      // The flow asked by itself, and the field's error names Sign in: the problem, whose button
      // would read Try again, waits. The next press that sends asks again, and says what is wrong.
      if (!told) return;
      // The person's own press asked: its problem is the newest thing shown, and the error goes.
      codeError.set(null);
    }
    const shown = requestProblem(outcome, "options");
    showProblem(shown);
    if (told) deps.tell("button", shown.sentence);
  };

  /** The code changed. Its error goes; the options do not depend on it. */
  const change = (value: string) => {
    if (gone || untracked(phase) !== "idle") return;
    if (untracked(code) === value) return;
    code.set(value);
    if (untracked(codeError) !== null) codeError.set(null);
  };

  /** What the server reads from the code as typed, or why it reads none: nothing is left of it, or too much. */
  const readingOf = (typed: string): { readonly reading: string } | { readonly fault: string } => {
    const prepared = prepareCode(typed);
    if (prepared.kind === "empty") return { fault: words.signIn.codeMissing };
    if (prepared.kind === "too-long") return { fault: words.signIn.codeTooLong };
    return { reading: codeReading(prepared.code) };
  };

  /** What stands against sending the code as it is typed, if the flow can tell; `null` when it may be sent. */
  const codeFault = (typed: string): string | null => {
    const read = readingOf(typed);
    if ("fault" in read) return read.fault;
    // The server refused this very code, however it was typed then: it is not sent a second time.
    if (refused.has(read.reading)) return sentenceForError("recovery_code_wrong");
    return null;
  };

  /**
   * The press of "Sign in". With options in hand it calls the page host script in this turn, with
   * nothing awaited before the call. A second press while a sign-in is under way does nothing.
   */
  const press = () => {
    if (gone || untracked(phase) !== "idle") return;
    if (untracked(unsupported)) {
      const shown = untracked(problem) ?? browserProblem("unsupported");
      showProblem(shown);
      return deps.tell("button", shown.sentence);
    }
    const typed = untracked(codeNeeded) ? untracked(code) : null;
    if (typed !== null) {
      const fault = codeFault(typed);
      if (fault !== null) return refuseCode(fault);
    }
    const held = slot.kind === "held" && asking === null && isFresh(slot, clock) ? slot : null;
    if (held !== null) {
      // Nothing is awaited before this call: the browser must still count the press.
      const asked = deps.passkeys.get(held.options);
      void afterPrompt(asked, held, typed);
      return;
    }
    // No options yet, or not fresh: ask now. This press cannot use the passkey once they come, as a
    // press that waits is no longer the person's in the browser's eyes.
    if (slot.kind === "failed" || slot.kind === "held") slot = { kind: "none" };
    problem.set(null);
    waiting.set(true);
    status.set(words.signIn.preparing);
    pump();
  };

  const afterPrompt = async (asked: Promise<AssertionOutcome>, held: Held, typed: string | null) => {
    stopRefresh();
    setPhase("prompt");
    waiting.set(false);
    problem.set(null);
    status.set(words.signIn.askingPasskey);
    const got = await Promise.race([asked, prompt.silence()]);
    prompt.stop();
    if (gone) return;
    if (got.kind !== "signed") {
      // The prompt may still be open. The flow does not wait for the page's answer to this: an
      // answer of the passkey that comes later is not sent.
      if (got.kind === "silent") deps.passkeys.cancel();
      setPhase("idle");
      // No request was sent: the options still work, unless their time is short.
      if (isFresh(held, clock)) {
        slot = held;
        scheduleRefresh(held);
      } else {
        slot = { kind: "none" };
      }
      if (got.kind === "silent") {
        status.set(words.signIn.noAnswer);
      } else if (got.kind === "cancelled" || got.kind === "aborted") {
        status.set(words.signIn.cancelled);
      } else {
        if (got.kind === "unsupported") unsupported.set(true);
        const shown = browserProblem(got.kind);
        showProblem(shown);
        deps.tell("button", shown.sentence);
      }
      return pump();
    }
    setPhase("sending");
    status.set(words.signIn.signingIn);
    slot = { kind: "none" };
    const answer = await deps.signIn(got.credential, typed, work.signal);
    if (gone || answer.kind === "cancelled") return;
    if (answer.kind === "ok") {
      setPhase("done");
      status.set("");
      // The code is used: the page lets go of it before the screen goes.
      code.set("");
      refused.clear();
      deps.signedIn();
      return;
    }
    setPhase("idle");
    status.set("");
    if (answer.kind === "error" && CODE_ANSWERS.has(answer.code)) {
      const sentence = sentenceForError(answer.code);
      // Only a code that was sent and refused is remembered; an empty field was never judged.
      const read = answer.code === "recovery_code_wrong" && typed !== null ? readingOf(typed) : null;
      if (read !== null && "reading" in read) refused.add(read.reading);
      refuseCode(sentence);
    } else {
      const shown = requestProblem(answer, "sign-in");
      showProblem(shown);
      deps.tell("button", shown.sentence);
    }
    // New options at once, for the next press.
    pump();
  };

  /**
   * The server signed the person in, yet asked where setup stands it says this browser is not
   * signed in: the browser did not keep the session. The form says so, rather than wait on a
   * button that stays busy.
   */
  const stuck = () => {
    if (gone) return;
    setPhase("idle");
    const sentence = words.signIn.notKept;
    showProblem({ sentence, retry: namesRetry(sentence), source: "sign-in" });
    deps.tell("button", sentence);
    pump();
  };

  // The options are held from the moment the screen shows, in a browser that can use passkeys.
  // One that cannot says so at once, before any press, and asks the server for nothing. A press
  // that comes before the page has answered asks for the options itself.
  void deps.passkeys.supported().then((yes) => {
    if (gone) return;
    if (yes) return pump();
    unsupported.set(true);
    asking?.abort();
    asking = null;
    waiting.set(false);
    showProblem(browserProblem("unsupported"));
  });

  /** The screen goes. Stops what runs, closes the browser's prompt if it is open, and lets go of the code. */
  const dispose = () => {
    const open = untracked(phase) === "prompt";
    gone = true;
    stopRefresh();
    prompt.stop();
    asking?.abort();
    asking = null;
    work.abort();
    if (open) deps.passkeys.cancel();
    code.set("");
    refused.clear();
  };

  return {
    problem: () => problem(),
    status: () => status(),
    phase: () => phase(),
    waiting: () => waiting(),
    codeNeeded: () => codeNeeded(),
    code: () => code(),
    codeError: () => codeError(),
    change,
    press,
    stuck,
    dispose,
  };
}
