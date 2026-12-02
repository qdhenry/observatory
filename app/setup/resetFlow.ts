// What the reset does, apart from how it looks: the reset code, its check, the press that makes
// the new passkey, and the answers (step F4 of wiki/plans/install-and-claim.md). ResetScreen.tsx
// draws it, and moves the focus where it says; resetFlow.test.ts drives it without a screen.
//
// A person whose passkey is lost runs `observatory reset-admin` on the server, which prints a
// one-time code. With it the first org admin registers a new passkey; the old passkeys and
// sessions are removed (the plan, "Sign-in and the emergency rule"). It takes two presses:
//
// 1. "Check the code" sends the code (`POST /api/v1/reset/options`). The server answers the
//    options of the new passkey, which the flow holds, with the code they were given for.
// 2. "Create a passkey" calls the page host script in the same turn, with nothing awaited before
//    it, as step 2 of setup does (accountFlow.ts): the browser makes a passkey only in answer to
//    the person's own press. The flow then sends the code again with the new passkey
//    (`POST /api/v1/reset`). On 200 nobody is signed in: the screen goes back to the sign-in.
//
// The form has one button, whose words say which of the two the press does: it reads "Create a
// passkey" exactly while the flow holds options, checked less than 5 minutes ago, for the code as
// the field holds it. So the button's words always agree with the line under it.
//
// The code. It is typed like a setup code, and read like one: `prepareCode` of api/claim.ts
// changes only what a person cannot see, and `codeReading` says whether two texts are one code
// to the server (app/api/setup-code-reading.json). The flow refuses only an empty field and a text
// longer than the server reads. The server's three answers about the code (`reset_code_malformed`,
// `reset_code_wrong`, `reset_code_expired`) are the field's error. A code that the server refused
// is not sent again while it reads the same: typed back, the field shows the error again at the
// press. The code is kept in the page's memory only, never in its storage or address, and let go
// once the reset is done or the screen goes.
//
// The options the flow holds:
//
// - They are for one reading of the code: a change of the field to another reading drops them.
// - They are used only while more than 300 of their seconds are left (holding.ts). When that time
//   comes, the flow drops them, the button reads "Check the code" again, and the line says why.
//   The flow does not check the code again by itself there: a person may leave the page open.
// - Options that come with 300 seconds or fewer cannot be used: the code ends too soon, and the
//   field says to make a new one.
// - A prompt that the person closed sent nothing: the options held are used again.
// - The server's answer to the reset used the options up. After a problem that is not about the
//   code, the flow checks the code again at once, without a word, so that the next press can make
//   the passkey: the sentence of `passkey_expired` says so. A press that comes before that answer
//   says that the passkey is being got ready.
// - The page is shown again (shownAgain.ts): the options held are dropped, and the flow checks the
//   code again by itself before the button may make a passkey. The button reads "Check the code"
//   until that check passes, and a press meanwhile waits for it. A code that the check finds used
//   is the field's error. A prompt that is open then is left open; closed without a passkey, it
//   leads to the same check.
//
// Why the page shown again checks first. A new passkey for the same account takes the place of the
// old one on the person's device. Two tabs can each hold options for the same code: the server
// refuses options once a reset has begun, but cannot take back options that a browser holds
// (crates/observatory-server/src/reset.rs). One tab resets; a press in the other would then make a
// second passkey, which replaces the saved one on the device, and which the server refuses, as the
// code is used: the device would hold a passkey that the server does not know. The check finds
// the code used before that press can make anything. It cannot cover two devices, or two tabs,
// that make their passkeys at the same moment: neither page is shown again in between. The person
// then runs `observatory reset-admin` again.
//
// A reset whose answer was lost. The server may have saved the new passkey although the page got
// no answer that it could read: the request did not come back, ran out of time, or came back
// changed. The flow remembers that for the code. When the next check of the code, the flow's own
// or a press's, then says that the code no longer works, the reset most likely used it. The
// screen says that the new passkey may be saved, to sign in with it first, and only if that fails
// to run `observatory reset-admin` again. It is a problem whose sentence names the way back to the
// sign-in, so the flow tells it there (`tell("leave", …)`), and not as the field's error, which
// would send a person who holds a working passkey to the server for a new code.
//
// The browser's prompt has an end of its own (`PROMPT_LIMIT_MS` in holding.ts), a problem clears
// the line under the button, and the flow tells only in answer to the person's own act, as the
// sign-in does (signInFlow.ts).

import { signal, untracked } from "nsh";
import { codeReading, prepareCode } from "../api/claim";
import type { Outcome, Problem } from "../api/client";
import type { PasskeyFailure, PasskeyOutcome, Passkeys } from "../api/passkeys";
import type { ResetOptions } from "../api/signIn";
import { sentenceForError, words } from "../wording";
import { freshForMs, isFresh, namesRetry, pageClock, PROMPT_LIMIT_MS, promptLimit, type Clock, type Timed } from "./holding";
import { describeProblem } from "./problems";

/** A problem that is not about the code: its sentence, its answer if one came, and whether trying again can help. */
export interface ResetProblem {
  readonly sentence: string;
  readonly answer?: { readonly requestId: string | null };
  /** Whether the sentence says to press Try again: the button then reads so. */
  readonly retry: boolean;
  /**
   * What it came from. A problem of a check goes once a check succeeds. `saved`: the new passkey
   * may be saved, and the sentence names the way back to the sign-in, not the form's button.
   */
  readonly source: "check" | "reset" | "browser" | "saved";
}

/** Where the flow is: the person types or may press, the server checks the code, the browser makes the passkey, the server saves it, or it is done. */
export type ResetPhase = "idle" | "checking" | "prompt" | "saving" | "done";

export interface ResetDeps {
  /** Checks the code, as made ready to send, and asks for the options of the new passkey. */
  readonly requestOptions: (code: string, signal: AbortSignal) => Promise<Outcome<ResetOptions>>;
  /** Sends the code with the new passkey. */
  readonly reset: (code: string, credential: Record<string, unknown>, signal: AbortSignal) => Promise<Outcome<true>>;
  readonly passkeys: Passkeys;
  /**
   * Tells a sentence: the screen moves the focus to the field, the form's button or, for `leave`,
   * the way back to the sign-in, or announces it there.
   */
  readonly tell: (target: "code" | "button" | "leave", sentence: string) => void;
  /** The new passkey is the account's only one: the screen hands over to the sign-in. */
  readonly done: () => void;
  readonly clock?: Clock;
  /** How long the browser's prompt may take; `PROMPT_LIMIT_MS` unless a test gives another. */
  readonly promptLimitMs?: number;
  /** Told each phase as the flow enters it, in the same turn: the app must not take the screen away mid-reset. */
  readonly onPhase?: (phase: ResetPhase) => void;
}

/** Options for the code `code`, which the server reads as `reading`. */
interface Held extends Timed {
  readonly code: string;
  readonly reading: string;
  readonly options: Record<string, unknown>;
}

/** The server's answers that are about the code: each is the field's error. */
const CODE_ANSWERS: ReadonlySet<string> = new Set(["reset_code_malformed", "reset_code_wrong", "reset_code_expired"]);

/**
 * Whether the page learned nothing from the server's answer to a reset: none came, none came in
 * time (by the page's count or the server's own), or it could not be read. The server runs a reset
 * to its end whatever becomes of the request, so the new passkey may be saved all the same.
 */
function gotNoAnswer(outcome: Problem): boolean {
  return outcome.kind === "error" ? outcome.code === "timeout" : true;
}

/** The new passkey may be saved: the sentence names the way back to the sign-in. */
const MAYBE_SAVED: ResetProblem = { sentence: words.reset.maybeSaved, retry: false, source: "saved" };

function requestProblem(outcome: Problem, source: "check" | "reset"): ResetProblem {
  const described = describeProblem(outcome);
  return { ...described, retry: namesRetry(described.sentence), source };
}

/** The sentence for what the browser said instead of a passkey: step 2's, which fit a new passkey of any kind. */
function browserProblem(kind: Exclude<PasskeyFailure, "cancelled" | "aborted">): ResetProblem {
  const sentence = words.account.passkey[kind];
  return { sentence, retry: namesRetry(sentence), source: "browser" };
}

export type ResetFlow = ReturnType<typeof createResetFlow>;

export function createResetFlow(deps: ResetDeps) {
  const clock = deps.clock ?? pageClock;
  const typed = signal("");
  const codeError = signal<string | null>(null);
  const problem = signal<ResetProblem | null>(null);
  const status = signal("");
  const phase = signal<ResetPhase>("idle");
  /** The flow holds options for the code as the field holds it: the button makes the passkey. */
  const ready = signal(false);
  /** A press came while the flow checked the code again by itself: the button is busy until the answer comes. */
  const waiting = signal(false);
  /** This browser cannot make passkeys: no code is sent. */
  const unsupported = signal(false);

  let held: Held | null = null;
  let staleTimer: ReturnType<typeof setTimeout> | null = null;
  /** The check that the flow makes by itself, after the server used the options up or the page was shown again, and the code it is for. */
  let again: { readonly controller: AbortController; readonly code: string; readonly reading: string } | null = null;
  /** The reading that the server refused, and what it said: typed back, it is not sent again. */
  let refused: { readonly reading: string; readonly sentence: string } | null = null;
  /** The reading of the code whose reset got no answer that the page could read: the server may have saved it. */
  let unanswered: string | null = null;
  /** The reading of the code that no longer worked after such a reset: the new passkey may be saved. */
  let maybeSaved: string | null = null;
  /** The page was shown again while the browser's prompt was open: options are not held again without a check. */
  let shownInPrompt = false;
  let gone = false;
  const prompt = promptLimit(deps.promptLimitMs ?? PROMPT_LIMIT_MS);
  /** Ends the requests that the person's presses started when the screen goes. */
  const work = new AbortController();

  const setPhase = (next: ResetPhase) => {
    phase.set(next);
    deps.onPhase?.(next);
  };

  /** Shows a problem. The line under the button says what to do next, and no longer holds: it goes. */
  const showProblem = (shown: ResetProblem) => {
    problem.set(shown);
    status.set("");
  };

  /** Shows what is wrong with the code. Its sentence names the form's button, so a problem shown before gives way. */
  const showRefusal = (sentence: string) => {
    codeError.set(sentence);
    if (!untracked(unsupported)) problem.set(null);
    status.set("");
  };

  const stopStale = () => {
    if (staleTimer !== null) clearTimeout(staleTimer);
    staleTimer = null;
  };

  const drop = () => {
    stopStale();
    held = null;
    ready.set(false);
  };

  /** Holds options, until they come within 300 seconds of their end: then the code must be checked again. */
  const hold = (next: Held) => {
    stopStale();
    held = next;
    ready.set(true);
    staleTimer = setTimeout(() => {
      staleTimer = null;
      if (held !== next || untracked(phase) !== "idle") return;
      drop();
      // The line says why the button changed, unless a problem or an error says more already.
      if (untracked(problem) === null && untracked(codeError) === null) status.set(words.reset.stale);
    }, freshForMs(next, clock));
  };

  const stopAgain = () => {
    again?.controller.abort();
    again = null;
    waiting.set(false);
  };

  /**
   * Shows that the new passkey may be saved, and tells it at the way back to the sign-in: the
   * person tries the new passkey there first. It takes the place of the field's error.
   */
  const showMaybeSaved = () => {
    codeError.set(null);
    showProblem(MAYBE_SAVED);
    deps.tell("leave", MAYBE_SAVED.sentence);
  };

  /** What the answer to a check gives: options held, an error of the field, or a problem. `told` when a press waits for it. */
  const takeChecked = (outcome: Exclude<Outcome<ResetOptions>, { kind: "cancelled" }>, code: string, reading: string, told: boolean) => {
    if (outcome.kind === "ok") {
      // The code works still: no reset used it, so none was saved.
      if (unanswered === reading) unanswered = null;
      const timed = { seconds: outcome.value.expires_in_seconds, wall: clock.wall(), mono: clock.mono() };
      if (!isFresh(timed, clock)) {
        showRefusal(words.reset.ending);
        if (told) deps.tell("code", words.reset.ending);
        return;
      }
      hold({ ...timed, code, reading, options: outcome.value.options });
      if (untracked(problem)?.source === "check") problem.set(null);
      return;
    }
    if (outcome.kind === "error" && CODE_ANSWERS.has(outcome.code)) {
      const sentence = sentenceForError(outcome.code);
      refused = { reading, sentence };
      const lost = unanswered === reading;
      if (lost) unanswered = null;
      // The code worked until a reset with it went out and its answer was lost: that reset most
      // likely used it. This is the person's own reset coming back, so it is told also when the
      // flow checked by itself.
      if (lost && outcome.code === "reset_code_expired") {
        maybeSaved = reading;
        return showMaybeSaved();
      }
      showRefusal(sentence);
      if (told) deps.tell("code", sentence);
      return;
    }
    const shown = requestProblem(outcome, "check");
    showProblem(shown);
    if (told) deps.tell("button", shown.sentence);
  };

  /** The press of "Check the code": the server checks it, and the field is read-only meanwhile. */
  const check = async (code: string, reading: string) => {
    stopAgain();
    drop();
    setPhase("checking");
    codeError.set(null);
    problem.set(null);
    status.set(words.reset.checkingCode);
    const outcome = await deps.requestOptions(code, work.signal);
    if (gone || outcome.kind === "cancelled") return;
    setPhase("idle");
    status.set("");
    takeChecked(outcome, code, reading, true);
    if (held !== null) status.set(words.reset.accepted);
  };

  /**
   * Checks the code again without a word, so that the next press can make the passkey: after the
   * server used the options up (`used`), or after the page was shown again (`shown`). A press that
   * waits for an earlier such check waits for this one.
   */
  const checkAgain = async (code: string, reading: string, why: "used" | "shown") => {
    again?.controller.abort();
    const mine = { controller: new AbortController(), code, reading };
    again = mine;
    const outcome = await deps.requestOptions(code, mine.controller.signal);
    if (again !== mine) return;
    again = null;
    if (gone || outcome.kind === "cancelled") return;
    const told = untracked(waiting);
    waiting.set(false);
    takeChecked(outcome, code, reading, told);
    if (held === null) return;
    // The line names the button as it reads again. After the page was shown again it says so by
    // itself, unless a problem stands, whose sentence names the button already.
    if (told || (why === "shown" && untracked(problem) === null)) status.set(words.reset.ready);
  };

  /**
   * The page is shown again. What the flow holds may no longer be the server's: another tab may
   * have reset the account with this code meanwhile. The options are dropped, and the code is
   * checked again before the button may make a passkey.
   */
  const shownAgain = () => {
    if (gone || untracked(unsupported)) return;
    if (untracked(phase) === "prompt") {
      // The prompt stays open: closing it would take the person's passkey away mid-way. If it ends
      // without a passkey, the code is checked before the options are used again.
      shownInPrompt = true;
      return;
    }
    if (untracked(phase) !== "idle") return;
    // Without options, and with no check of the flow's own under way, the button checks the code already.
    const checked = held ?? again;
    if (checked === null) return;
    drop();
    // The line named Create a passkey; a press that waits for the check keeps its own line.
    if (!untracked(waiting)) status.set("");
    void checkAgain(checked.code, checked.reading, "shown");
  };

  /** The field changed. Options for another code are dropped, and a check that runs for one is ended. */
  const change = (value: string) => {
    if (gone || untracked(phase) !== "idle") return;
    if (untracked(typed) === value) return;
    typed.set(value);
    if (untracked(codeError) !== null) codeError.set(null);
    const prepared = prepareCode(value);
    const reading = prepared.kind === "ready" ? codeReading(prepared.code) : null;
    if (held !== null && held.reading !== reading) {
      drop();
      status.set("");
    }
    // That a passkey may be saved is about the code it was made with: it goes with that code.
    if (untracked(problem)?.source === "saved" && reading !== maybeSaved) problem.set(null);
    if (again !== null) {
      stopAgain();
      status.set("");
    }
  };

  /**
   * The press of the form's button. With options in hand for the code as it is typed, it calls
   * the page host script in this turn, with nothing awaited before the call. Without them it
   * checks the code. A second press while either is under way does nothing.
   */
  const press = () => {
    if (gone || untracked(phase) !== "idle") return;
    if (untracked(unsupported)) {
      const shown = untracked(problem) ?? browserProblem("unsupported");
      showProblem(shown);
      return deps.tell("button", shown.sentence);
    }
    const prepared = prepareCode(untracked(typed));
    const fault =
      prepared.kind === "empty" ? words.reset.empty : prepared.kind === "too-long" ? sentenceForError("reset_code_malformed") : null;
    if (fault !== null || prepared.kind !== "ready") {
      showRefusal(fault ?? words.reset.empty);
      return deps.tell("code", fault ?? words.reset.empty);
    }
    const reading = codeReading(prepared.code);
    // The reset with this very code may be saved: the press says so again, and sends nothing.
    if (maybeSaved === reading) return showMaybeSaved();
    // The server refused this very code: it is not sent a second time.
    if (refused !== null && refused.reading === reading) {
      showRefusal(refused.sentence);
      return deps.tell("code", refused.sentence);
    }
    if (held !== null && held.reading === reading && isFresh(held, clock)) {
      // Nothing is awaited before this call: the browser must still count the press.
      const making = deps.passkeys.create(held.options);
      void afterPrompt(making, held);
      return;
    }
    if (again !== null) {
      // The flow checks this code again already: the press waits for that answer.
      problem.set(null);
      waiting.set(true);
      status.set(words.reset.preparing);
      return;
    }
    void check(prepared.code, reading);
  };

  const afterPrompt = async (making: Promise<PasskeyOutcome>, used: Held) => {
    stopStale();
    shownInPrompt = false;
    setPhase("prompt");
    waiting.set(false);
    problem.set(null);
    status.set(words.reset.makingPasskey);
    const made = await Promise.race([making, prompt.silence()]);
    prompt.stop();
    if (gone) return;
    if (made.kind !== "created") {
      // The prompt may still be open. The flow does not wait for the page's answer to this: a
      // passkey that comes later is not sent.
      if (made.kind === "silent") deps.passkeys.cancel();
      setPhase("idle");
      // The page was shown again while the prompt was open: the code is checked before the options are used again.
      const recheck = shownInPrompt && made.kind !== "unsupported";
      // No request was sent: the server still holds these options, unless their time is short.
      const fresh = isFresh(used, clock);
      if (fresh && !recheck) hold(used);
      else drop();
      if (made.kind === "silent" || made.kind === "cancelled" || made.kind === "aborted") {
        // The line names the button as it reads now; while the code is checked again it waits for the answer.
        status.set(recheck ? "" : !fresh ? words.reset.stale : made.kind === "silent" ? words.reset.noAnswer : words.reset.cancelled);
      } else {
        if (made.kind === "unsupported") unsupported.set(true);
        const shown = browserProblem(made.kind);
        showProblem(shown);
        deps.tell("button", shown.sentence);
      }
      if (recheck) void checkAgain(used.code, used.reading, "shown");
      return;
    }
    setPhase("saving");
    status.set(words.reset.savingPasskey);
    // The server takes the options out when it gets the passkey: they are used up, whatever it says.
    drop();
    const answer = await deps.reset(used.code, made.credential, work.signal);
    if (gone || answer.kind === "cancelled") return;
    if (answer.kind === "ok") {
      setPhase("done");
      status.set("");
      // The code is used: the page lets go of it before the screen goes.
      typed.set("");
      refused = null;
      unanswered = null;
      maybeSaved = null;
      deps.done();
      return;
    }
    setPhase("idle");
    status.set("");
    if (answer.kind === "error" && CODE_ANSWERS.has(answer.code)) {
      const sentence = sentenceForError(answer.code);
      refused = { reading: used.reading, sentence };
      showRefusal(sentence);
      deps.tell("code", sentence);
      return;
    }
    const shown = requestProblem(answer, "reset");
    // The server may have saved the passkey all the same: the next check of this code tells.
    if (gotNoAnswer(answer)) unanswered = used.reading;
    showProblem(shown);
    deps.tell("button", shown.sentence);
    // New options at once, for the next press.
    void checkAgain(used.code, used.reading, "used");
  };

  /** Shows that this browser cannot make passkeys, before anything is typed. */
  void deps.passkeys.supported().then((yes) => {
    if (gone || yes) return;
    unsupported.set(true);
    if (untracked(problem) === null) showProblem(browserProblem("unsupported"));
  });

  /** The screen goes. Stops what runs, closes the browser's prompt if it is open, and lets go of the code. */
  const dispose = () => {
    const open = untracked(phase) === "prompt";
    gone = true;
    stopStale();
    prompt.stop();
    again?.controller.abort();
    again = null;
    work.abort();
    if (open) deps.passkeys.cancel();
    held = null;
    refused = null;
    unanswered = null;
    maybeSaved = null;
    typed.set("");
  };

  return {
    typed: () => typed(),
    codeError: () => codeError(),
    problem: () => problem(),
    status: () => status(),
    phase: () => phase(),
    ready: () => ready(),
    waiting: () => waiting(),
    change,
    press,
    shownAgain,
    dispose,
  };
}
