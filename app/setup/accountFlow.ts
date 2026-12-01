// What step 2 of setup does, apart from how it looks: the fields, the passkey's options, the press,
// and the answers (step F3 of wiki/plans/install-and-claim.md). AccountScreen.tsx draws it, and
// moves the focus where it says; accountFlow.test.ts drives it without a screen.
//
// The order that keeps the person's press alive. A browser makes a passkey only in answer to the
// person's own press, and work that waits after the press uses that up
// (wiki/questions/nsh-passkey-user-activation.md). So the options of the passkey, which the server
// makes from the three fields, are fetched before the press: once the fields pass the app's light
// checks, and again after each change, once the typing has settled for `SETTLE_MS`, or at once when
// the person leaves the field. The press then calls the page host script first, with nothing
// awaited before it, and only if the app holds options for exactly the fields as they are, with
// more than 300 of their seconds left. A press without such options makes no passkey: it asks for
// them now and says so, or says what a field needs.
//
// The options the app holds:
//
// - One request runs at a time. The server keeps one set of options per claim ticket, and new
//   options replace the earlier ones there, so the app must never hold options that a later request
//   replaced: from the moment a request goes out, nothing is held until its answer comes. A change
//   meanwhile waits for that answer, and then its own request goes out.
// - An answer for fields that have changed since is dropped: a later answer never stands for a
//   newer change.
// - Options are held while more than `NEW_OPTIONS_BEFORE_SECONDS` of `expires_in_seconds` are left,
//   counted on both the wall clock and the page's monotonic clock, whichever has run further (one
//   stops while a computer sleeps, the other can jump). New ones are fetched before that.
// - Options that come with 300 seconds or fewer cannot be used at all: the claim ticket or its code
//   ends too soon. The person goes back to step 1.
// - While the browser makes the passkey and the server creates the account, nothing is fetched,
//   and the fields are read-only: the options in use stay the server's.
// - The server takes the options out before it checks a passkey, so after its answer they are
//   used up, whatever it said: new ones are fetched at once.
// - A field the server refused keeps its sentence with the refused text. Typed back to that text,
//   the field shows the sentence again, and a press tells it: the text is not sent a second time.
//
// The browser's prompt has an end of its own. The page waits for it without a time limit
// (app/api/passkeys.ts), so a browser that never answers would leave the button at "Waiting…" for
// good. The flow waits `PROMPT_LIMIT_MS`, a little past the 300 seconds the options give the
// prompt, then closes the prompt and takes the fields back, whether or not the page answers that.
//
// The button's words agree with the sentence shown. It reads "Try again" only under a problem
// whose sentence says to press Try again (`namesRetry`), so wording.ts decides both. A field's
// error names the form's button, so it takes the place of a problem shown before it.
//
// What the person is told. The app tells (moves the focus, or announces where the focus already
// is: `tell`) only in answer to the person's own act: a press, the browser's prompt, the server's
// answer to the claim. What the app learns by itself while the person types (an error of a field,
// a server that cannot be reached) is shown where it belongs, and told at the next press.

import { signal, untracked } from "nsh";
import type { Outcome, Problem } from "../api/client";
import {
  EMPTY_DRAFT,
  lightCheck,
  NEW_OPTIONS_BEFORE_SECONDS,
  sameDraft,
  type Draft,
  type FieldName,
} from "../api/account";
import type { AccountAnswer } from "../api/generated/AccountAnswer";
import type { AccountOptions } from "../api/generated/AccountOptions";
import type { PasskeyFailure, PasskeyOutcome, Passkeys } from "../api/passkeys";
import { errorSentences, words } from "../wording";
import { describeProblem } from "./problems";

/** How long the typing must rest before the app asks for options for what is typed. */
export const SETTLE_MS = 400;

/**
 * How long the flow waits for the browser's answer to a passkey: 30 seconds past the 300 that the
 * options give the browser's prompt (`NEW_OPTIONS_BEFORE_SECONDS`). A browser that keeps its own
 * limit has answered by then.
 */
export const PROMPT_LIMIT_MS = 330_000;

/** Where step 2 can no longer help, and where the app goes instead. */
export type Leaving =
  | { readonly to: "created" }
  /** Back to step 1, with what was typed: the claim ticket or its code is gone, or ends too soon. */
  | { readonly to: "setup-code"; readonly reason: "claim_ticket_expired" | "setup_code_expired" | "ending"; readonly draft: Draft }
  /** To the sign-in: the install is claimed, by another page or by this one whose answer was lost. */
  | { readonly to: "sign-in"; readonly reason: "already_claimed" | "claimed_by_you" };

/** A problem that is not about a field: its sentence, its answer if one came, and whether trying again can help. */
export interface FormProblem {
  readonly sentence: string;
  readonly answer?: { readonly requestId: string | null };
  /** Whether the sentence says to press Try again: the button then reads so. */
  readonly retry: boolean;
  /** What it came from. A problem of the options' request goes once options come. */
  readonly source: "options" | "passkey" | "account" | "browser";
}

/** Where the flow is: the person types, the browser makes the passkey, the server creates the account, or it is made. */
export type Phase = "editing" | "prompt" | "creating" | "done";

export interface FlowDeps {
  readonly requestOptions: (draft: Draft, signal: AbortSignal) => Promise<Outcome<AccountOptions>>;
  readonly createAccount: (credential: Record<string, unknown>, signal: AbortSignal) => Promise<Outcome<AccountAnswer>>;
  readonly passkeys: Passkeys;
  /** What step 2 holds when it opens: what the person typed before being sent back to step 1. */
  readonly initial?: Draft | null;
  /** Tells a sentence: the screen moves the focus to the field or the button, or announces it there. */
  readonly tell: (target: FieldName | "button", sentence: string) => void;
  /** Step 2 can no longer help: the screen hands over to the app. */
  readonly leave: (leaving: Leaving) => void;
  /** The clocks, in milliseconds; tests give their own. */
  readonly clock?: { readonly wall: () => number; readonly mono: () => number };
  /** How long the typing must rest; `SETTLE_MS` unless a test gives another. */
  readonly settleMs?: number;
  /** How long the browser's prompt may take; `PROMPT_LIMIT_MS` unless a test gives another. */
  readonly promptLimitMs?: number;
  /** Told each phase as the flow enters it, in the same turn: the app must not ask where setup stands mid-passkey. */
  readonly onPhase?: (phase: Phase) => void;
}

/** Options for the fields `draft`, as they came. */
interface Held {
  readonly kind: "held";
  readonly draft: Draft;
  readonly options: Record<string, unknown>;
  readonly seconds: number;
  readonly wall: number;
  readonly mono: number;
}

/** What the app knows of the options. `draft` is what they were asked for. */
type Slot =
  | { readonly kind: "none" }
  | { readonly kind: "asking"; readonly draft: Draft }
  | Held
  | { readonly kind: "refused"; readonly draft: Draft; readonly field: FieldName; readonly sentence: string }
  | { readonly kind: "failed"; readonly draft: Draft }
  | { readonly kind: "spent" };

/** The field each field code of the server is about. */
const FIELD_OF_CODE: Readonly<Record<string, FieldName>> = {
  name_malformed: "name",
  email_malformed: "email",
  organisation_name_malformed: "organisation",
};

/** The field an answer is about, and its sentence, when it is one of the three field codes. */
function fieldErrorOf(outcome: Problem): { readonly field: FieldName; readonly sentence: string } | null {
  if (outcome.kind !== "error" || !Object.hasOwn(FIELD_OF_CODE, outcome.code)) return null;
  return { field: FIELD_OF_CODE[outcome.code]!, sentence: errorSentences[outcome.code as keyof typeof errorSentences] };
}

const MISSING: Readonly<Record<FieldName, string>> = {
  name: words.account.nameMissing,
  email: words.account.emailMissing,
  organisation: words.account.organisationMissing,
};

const PRESS_RETRY = new RegExp(`\\b[Pp]ress ${words.problems.retry}\\b`);

/**
 * Whether a sentence says to press Try again. The button reads "Try again" under such a sentence
 * and under no other, so the two cannot disagree; wording.test.ts holds which sentences say so.
 */
export function namesRetry(sentence: string): boolean {
  return PRESS_RETRY.test(sentence);
}

/** The problem for an answer of the server, or for none, that is not about a field. */
function requestProblem(outcome: Problem, source: "options" | "account"): FormProblem {
  const described = describeProblem(outcome);
  return { ...described, retry: namesRetry(described.sentence), source };
}

/** The sentence for what the browser said instead of a passkey, and whether trying again can help. */
function browserProblem(kind: Exclude<PasskeyFailure, "cancelled" | "aborted">): FormProblem {
  const sentence = words.account.passkey[kind];
  return { sentence, retry: namesRetry(sentence), source: "browser" };
}

/** What the flow gets when the browser's prompt gave no answer within `PROMPT_LIMIT_MS`. */
const SILENT = { kind: "silent" } as const;

const NO_ERRORS: Readonly<Record<FieldName, string | null>> = { name: null, email: null, organisation: null };

export type AccountFlow = ReturnType<typeof createAccountFlow>;

export function createAccountFlow(deps: FlowDeps) {
  const clock = deps.clock ?? { wall: () => Date.now(), mono: () => performance.now() };
  const fields = signal<Draft>(deps.initial ?? EMPTY_DRAFT);
  const errors = signal<Readonly<Record<FieldName, string | null>>>(NO_ERRORS);
  const problem = signal<FormProblem | null>(null);
  const status = signal("");
  const phase = signal<Phase>("editing");
  /** A press came while no options were held: the button is busy until they come. */
  const waiting = signal(false);
  /** This browser cannot make passkeys: nothing is fetched. */
  const unsupported = signal(false);

  let slot: Slot = { kind: "none" };
  let asking: AbortController | null = null;
  let settleTimer: ReturnType<typeof setTimeout> | null = null;
  let refreshTimer: ReturnType<typeof setTimeout> | null = null;
  let promptTimer: ReturnType<typeof setTimeout> | null = null;
  let gone = false;
  /** Ends the claim's request when the screen goes. */
  const work = new AbortController();

  const setError = (field: FieldName, sentence: string | null) => errors.set({ ...untracked(errors), [field]: sentence });

  const setPhase = (next: Phase) => {
    phase.set(next);
    deps.onPhase?.(next);
  };

  /** Shows a problem. The line beside the button says what to do next, and no longer holds: it goes. */
  const showProblem = (shown: FormProblem) => {
    problem.set(shown);
    status.set("");
  };

  /**
   * Shows what the server said of a field. Its sentence names the form's button, so a problem
   * shown before, whose button may read Try again, gives way: the field comes first now.
   */
  const showRefusal = (field: FieldName, sentence: string) => {
    setError(field, sentence);
    if (!untracked(unsupported)) problem.set(null);
    status.set("");
  };

  const remainingMs = (held: Held) =>
    held.seconds * 1000 - Math.max(clock.wall() - held.wall, clock.mono() - held.mono);

  const fresh = (held: Held) => remainingMs(held) > NEW_OPTIONS_BEFORE_SECONDS * 1000;

  const stopSettling = () => {
    if (settleTimer !== null) clearTimeout(settleTimer);
    settleTimer = null;
  };

  const stopRefresh = () => {
    if (refreshTimer !== null) clearTimeout(refreshTimer);
    refreshTimer = null;
  };

  const stopPromptTimer = () => {
    if (promptTimer !== null) clearTimeout(promptTimer);
    promptTimer = null;
  };

  /** Resolves once the browser's prompt has taken `PROMPT_LIMIT_MS`, unless the timer is stopped first. */
  const silence = () =>
    new Promise<typeof SILENT>((resolve) => {
      stopPromptTimer();
      promptTimer = setTimeout(() => {
        promptTimer = null;
        resolve(SILENT);
      }, deps.promptLimitMs ?? PROMPT_LIMIT_MS);
    });

  /** Fetches new options before the held ones come within 300 seconds of their end. */
  const scheduleRefresh = (held: Held) => {
    stopRefresh();
    refreshTimer = setTimeout(
      () => {
        refreshTimer = null;
        if (slot === held) slot = { kind: "none" };
        pump();
      },
      Math.max(0, remainingMs(held) - NEW_OPTIONS_BEFORE_SECONDS * 1000) + 1,
    );
  };

  /** Asks for options when the fields want them and nothing stands in the way. */
  const pump = () => {
    if (gone || untracked(phase) !== "editing" || untracked(unsupported)) return;
    if (asking !== null || settleTimer !== null) return;
    const draft = untracked(fields);
    if (lightCheck(draft).length > 0) return;
    if (slot.kind !== "none" && slot.kind !== "spent" && sameDraft(slot.draft, draft)) {
      if (slot.kind === "held" && fresh(slot)) return;
      // The server judged these fields: typed back to the refused text, the field says so again.
      if (slot.kind === "refused") {
        if (untracked(errors)[slot.field] === null) showRefusal(slot.field, slot.sentence);
        return;
      }
      // The server could not be asked: a change or a press asks again.
      if (slot.kind === "failed") return;
    }
    void ask(draft);
  };

  const ask = async (draft: Draft) => {
    const controller = new AbortController();
    asking = controller;
    // From here on the server may hold these options in place of any the app held.
    slot = { kind: "asking", draft };
    stopRefresh();
    const outcome = await deps.requestOptions(draft, controller.signal);
    if (asking !== controller) return;
    asking = null;
    if (outcome.kind === "cancelled" || gone) return;
    const told = untracked(waiting);
    const stale = !sameDraft(draft, untracked(fields));

    if (outcome.kind === "ok") {
      if (stale) {
        slot = { kind: "none" };
      } else if (outcome.value.expires_in_seconds <= NEW_OPTIONS_BEFORE_SECONDS) {
        slot = { kind: "none" };
        return sendBack("ending");
      } else {
        const held: Held = {
          kind: "held",
          draft,
          options: outcome.value.options,
          seconds: outcome.value.expires_in_seconds,
          wall: clock.wall(),
          mono: clock.mono(),
        };
        slot = held;
        scheduleRefresh(held);
        if (untracked(problem)?.source === "options") problem.set(null);
        if (told) {
          waiting.set(false);
          status.set(words.account.ready);
        }
      }
      return pump();
    }

    // Whatever the fields, these say that step 2 can no longer help.
    if (leaveFor(outcome)) return;
    if (stale) {
      slot = { kind: "none" };
      return pump();
    }
    waiting.set(false);
    const refusal = fieldErrorOf(outcome);
    if (refusal !== null) {
      slot = { kind: "refused", draft, field: refusal.field, sentence: refusal.sentence };
      showRefusal(refusal.field, refusal.sentence);
      if (told) deps.tell(refusal.field, refusal.sentence);
      return;
    }
    slot = { kind: "failed", draft };
    const shown = requestProblem(outcome, "options");
    showProblem(shown);
    if (told) deps.tell("button", shown.sentence);
  };

  /** Leaves for the answers after which step 2 cannot help. Says whether it left. */
  const leaveFor = (outcome: Problem): boolean => {
    if (outcome.kind !== "error") return false;
    switch (outcome.code) {
      case "claim_ticket_expired":
      case "setup_code_expired":
        sendBack(outcome.code);
        return true;
      case "already_claimed":
      case "claimed_by_you":
        letGo();
        deps.leave({ to: "sign-in", reason: outcome.code });
        return true;
      default:
        return false;
    }
  };

  /**
   * Empties the fields, so that the page lets go of what was typed before the screen goes. A press
   * that waited for options waits no longer: the button is not left busy if the screen stays.
   */
  const letGo = () => {
    stopSettling();
    stopRefresh();
    waiting.set(false);
    fields.set(EMPTY_DRAFT);
  };

  const sendBack = (reason: "claim_ticket_expired" | "setup_code_expired" | "ending") => {
    const draft = untracked(fields);
    letGo();
    deps.leave({ to: "setup-code", reason, draft });
  };

  /** A field changed. The app asks for options once the typing settles. */
  const change = (field: FieldName, value: string) => {
    if (gone || untracked(phase) !== "editing") return;
    const now = untracked(fields);
    if (now[field] === value) return;
    fields.set({ ...now, [field]: value });
    if (untracked(errors)[field] !== null) setError(field, null);
    // A press that waited for options was for the fields as they were: the person types again.
    waiting.set(false);
    status.set("");
    stopSettling();
    settleTimer = setTimeout(() => {
      settleTimer = null;
      pump();
    }, deps.settleMs ?? SETTLE_MS);
  };

  /** The person left a field: what it holds is settled. */
  const settle = () => {
    if (settleTimer === null) return;
    stopSettling();
    pump();
  };

  /** The held options, if they are for exactly the fields as they are and fresh enough to use. */
  const usable = (draft: Draft): Held | null =>
    slot.kind === "held" && asking === null && sameDraft(slot.draft, draft) && fresh(slot) ? slot : null;

  /**
   * The press of "Create a passkey". With options in hand it calls the page host script before
   * anything else, in this turn. A second press while a passkey or the account is under way does
   * nothing.
   */
  const press = () => {
    if (gone || untracked(phase) !== "editing") return;
    const draft = untracked(fields);
    const held = usable(draft);
    if (held !== null && !untracked(unsupported)) {
      // Nothing is awaited before this call: the browser must still count the press.
      const making = deps.passkeys.create(held.options);
      void afterPrompt(making, held);
      return;
    }
    if (untracked(unsupported)) {
      const shown = untracked(problem) ?? browserProblem("unsupported");
      showProblem(shown);
      return deps.tell("button", shown.sentence);
    }
    const missing = lightCheck(draft);
    if (missing.length > 0) {
      errors.set({ ...untracked(errors), ...Object.fromEntries(missing.map((field) => [field, MISSING[field]])) });
      problem.set(null);
      status.set("");
      return deps.tell(missing[0]!, MISSING[missing[0]!]);
    }
    if (slot.kind === "refused" && sameDraft(slot.draft, draft)) {
      // The error went when the field changed. The text is the refused one again: nothing is sent.
      showRefusal(slot.field, slot.sentence);
      return deps.tell(slot.field, slot.sentence);
    }
    // No options for these fields yet, or not fresh: ask now. This press cannot make the passkey
    // once they come, as a press that waits is no longer the person's in the browser's eyes.
    stopSettling();
    if (slot.kind === "failed") slot = { kind: "none" };
    problem.set(null);
    waiting.set(true);
    status.set(words.account.preparing);
    pump();
  };

  const afterPrompt = async (making: Promise<PasskeyOutcome>, held: Held) => {
    slot = { kind: "spent" };
    stopRefresh();
    stopSettling();
    setPhase("prompt");
    waiting.set(false);
    problem.set(null);
    status.set(words.account.makingPasskey);
    const made = await Promise.race([making, silence()]);
    stopPromptTimer();
    if (gone) return;
    if (made.kind !== "created") {
      // The prompt may still be open. The flow does not wait for the page's answer to this: a
      // passkey that comes later is not sent.
      if (made.kind === "silent") deps.passkeys.cancel();
      setPhase("editing");
      // No request was sent: the server still holds these options, unless their time is short.
      if (fresh(held)) {
        slot = held;
        scheduleRefresh(held);
      } else {
        slot = { kind: "none" };
      }
      if (made.kind === "silent") {
        status.set(words.account.noAnswer);
      } else if (made.kind === "cancelled" || made.kind === "aborted") {
        status.set(words.account.cancelled);
      } else {
        const shown = browserProblem(made.kind);
        if (made.kind === "unsupported") unsupported.set(true);
        showProblem(shown);
        deps.tell("button", shown.sentence);
      }
      return pump();
    }
    setPhase("creating");
    status.set(words.account.creatingAccount);
    const answer = await deps.createAccount(made.credential, work.signal);
    if (gone || answer.kind === "cancelled") return;
    if (answer.kind === "ok") {
      setPhase("done");
      status.set("");
      letGo();
      deps.leave({ to: "created" });
      return;
    }
    // The server took the options out before it checked the passkey: they are used up.
    slot = { kind: "none" };
    setPhase("editing");
    status.set("");
    if (leaveFor(answer)) return;
    const refusal = fieldErrorOf(answer);
    if (refusal !== null) {
      showRefusal(refusal.field, refusal.sentence);
      deps.tell(refusal.field, refusal.sentence);
    } else {
      const shown = requestProblem(answer, "account");
      showProblem(shown);
      deps.tell("button", shown.sentence);
    }
    // New options at once, for the next press: after an answer that was lost, they also learn
    // whether the claim went through (`claimed_by_you`).
    pump();
  };

  /** Shows that this browser cannot make passkeys, before anything is typed. */
  void deps.passkeys.supported().then((yes) => {
    if (gone || yes) return;
    unsupported.set(true);
    if (untracked(problem) === null) showProblem(browserProblem("unsupported"));
  });

  // Fields filled in again after step 1 are asked about at once.
  pump();

  /**
   * The screen goes. Stops what runs, closes the browser's prompt if it is open, and gives back
   * what was typed, unless the account was made.
   */
  const dispose = (): Draft => {
    const open = untracked(phase) === "prompt";
    gone = true;
    stopSettling();
    stopRefresh();
    stopPromptTimer();
    asking?.abort();
    asking = null;
    work.abort();
    if (open) deps.passkeys.cancel();
    return untracked(phase) === "done" ? EMPTY_DRAFT : untracked(fields);
  };

  /**
   * The account was made, or the server said the install is claimed, yet asked where setup stands
   * it still sends this browser to step 2: answers that do not fit together. The form says what
   * the server said, with its sentence (which says to reload the page, or to sign in), rather than
   * wait on a button that stays busy.
   */
  const stuck = (code: "claimed_by_you" | "already_claimed") => {
    if (gone) return;
    setPhase("editing");
    waiting.set(false);
    const sentence = errorSentences[code];
    const shown: FormProblem = { sentence, retry: namesRetry(sentence), source: "account" };
    showProblem(shown);
    deps.tell("button", shown.sentence);
  };

  return {
    fields: () => fields(),
    errors: () => errors(),
    problem: () => problem(),
    status: () => status(),
    phase: () => phase(),
    waiting: () => waiting(),
    change,
    settle,
    press,
    stuck,
    dispose,
  };
}
