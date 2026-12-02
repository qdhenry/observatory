// Setup in the browser: ask the server where setup stands, and open the matching screen.
//
// Each step's completion is a fact on the server, not in the browser (the plan's "Resuming"), so
// a person who closes the browser at any step comes back to the same place. The app asks again
// when the page is shown again: after its tab was hidden, after the browser brought it back from
// its back and forward cache, and after the computer woke from sleep.
//
// A screen stays while the app asks again. It is built anew, and takes the focus, only when the
// answer leads to another screen, so a retry or a fresh ask leaves the focus where it was.
//
// An ask made because the page is shown again is the app's own, not the person's. So it never
// costs them their place:
//
// - When it fails (the server cannot be reached for a moment), a screen of setup that stands stays
//   as it is, with what is typed in it. The screen's own requests say what is wrong, when the
//   person goes on. Only the first ask and a retry show the problem screen.
// - While step 2 has the browser's prompt open, or waits for the server to create the account, it
//   is not made, and an answer that comes then is dropped. The screen's going would close the
//   prompt and end the claim's request; step 2's own answer says what comes next. The same holds
//   for the sign-in and the reset (step F4), while a prompt is open or a request of the person's
//   runs: each says so itself (`onBusy`).
//
// A note belongs to its screen: step 1's says why the person is there again, the sign-in's how
// they came to it (an install claimed already, an account made without a session, a session that
// ended, a sign-out). It stays while that screen stays, also over a problem screen, and goes only
// when the server's answer opens another screen.
//
// The sign-in asks again once the server signed the person in, and the page of a signed-in person
// once the session is ended or the server says there is none (`ask("code")`, as step 1 does).
//
// Step 1 asks again too, once the server took the setup code or said the install is claimed
// already (`ask("code")`): that ask goes first, and a fresh ask that runs meanwhile gives way.
// Step 2 does the same once the account is made, or the server says the install is claimed.
//
// When step 1 must come first again (the claim ticket or its code is gone, or ends too soon), step
// 2 hands the app what was typed, and the app opens step 1 itself, with a note that says why. It
// keeps the three fields in the page's memory, never in its storage or address, until step 2
// opens again, and for 15 minutes at most (`DRAFT_KEPT_MS`): a company's name and a work email
// should not wait in a browser that someone else may use next. It drops them at once at the
// sign-in or any later step. It keeps them the same way when step 2 gives way to the problem
// screen, so that Try again opens step 2 as it was.

import { cleanup, computed, effect, lifecycle, signal, untracked, wakeCount, type JSX } from "nsh";
import { isEmptyDraft, type Draft } from "../api/account";
import type { Client, Outcome } from "../api/client";
import { landingFor, organisationFor, readSetupState, SETUP_STATE_PATH, type Landing, type SetupState } from "../api/setupState";
import { errorSentences, words } from "../wording";
import { AccountScreen, type AccountScreenProps } from "./AccountScreen";
import type { Phase } from "./accountFlow";
import { SetupCodeScreen } from "./SetupCodeScreen";
import { SetupShell } from "./SetupShell";
import { describeProblem, LoadingScreen, NextStepScreen, ProblemScreen, type SetupProblem } from "./screens";
import type { SignedInProps } from "./SignedIn";
import { SignInScreen } from "./SignInScreen";

/** How long the app keeps what was typed at step 2 while step 1 comes first again. */
export const DRAFT_KEPT_MS = 15 * 60 * 1000;

/** What step 1's note says when step 2 sent the person back, by the reason. */
const BACK_NOTICE: Readonly<Record<Parameters<AccountScreenProps["onSentBack"]>[0], string>> = {
  claim_ticket_expired: errorSentences.claim_ticket_expired,
  setup_code_expired: errorSentences.setup_code_expired,
  ending: words.account.ending,
};

/** A landing that opens a screen of its own: every landing but the one shown as a problem. */
type ScreenLanding = Exclude<Landing, { readonly screen: "first-steps-missing" }>;

/** What the page shows. */
type View =
  | { readonly kind: "loading" }
  | { readonly kind: "landing"; readonly landing: ScreenLanding; readonly organisation: string | null }
  | { readonly kind: "problem"; readonly problem: SetupProblem };

/** Two views with one key are one screen: the screen stays, and only its words change. */
function keyOf(view: View): string {
  if (view.kind !== "landing") return view.kind;
  return view.landing.screen === "next-step" ? `next-step:${view.landing.step}` : view.landing.screen;
}

function viewOf(outcome: Exclude<Outcome<SetupState>, { kind: "cancelled" }>): View {
  if (outcome.kind !== "ok") return { kind: "problem", problem: outcome };
  const landing = landingFor(outcome.value);
  // An answer that cannot happen: the app shows it as a problem, with the answer's id.
  if (landing.screen === "first-steps-missing") {
    return { kind: "problem", problem: { kind: "first-steps-missing", requestId: outcome.requestId } };
  }
  return { kind: "landing", landing, organisation: organisationFor(outcome.value) };
}

export function SetupApp(props: { readonly client: Client }) {
  const view = signal<View>({ kind: "loading" });
  const trying = signal(false);
  const status = signal("");
  /** What the sign-in says of how the person came to it: set when step 1 or 2 heard that the install is claimed. */
  const signInNotice = signal<string | null>(null);
  /** What step 1 says of why the person is there again: set when step 2 gave way to it. */
  const codeNotice = signal<string | null>(null);
  let running: AbortController | null = null;
  /** Where step 2's form is, while step 2 is shown: it says so itself (`onPhase`). */
  let accountPhase: Phase = "editing";
  /** Step 2 has the browser's prompt open, or waits for the server to create the account. */
  const accountBusy = () => accountPhase === "prompt" || accountPhase === "creating";
  /** The sign-in or the reset has the browser's prompt open, or a request of the person's runs: it says so itself (`onBusy`). */
  let signInBusy = false;
  /** A screen is in the middle of what the person started: an ask of the app's own must not take it away. */
  const busy = () => accountBusy() || signInBusy;

  /** What was typed at step 2, while step 1 comes first again: in memory only, for `DRAFT_KEPT_MS`. */
  let draft: { readonly fields: Draft; readonly wall: number; readonly mono: number } | null = null;
  let draftTimer: ReturnType<typeof setTimeout> | null = null;
  const dropDraft = () => {
    if (draftTimer !== null) clearTimeout(draftTimer);
    draftTimer = null;
    draft = null;
  };
  const isStep1 = (shown: View) => shown.kind === "landing" && shown.landing.screen === "setup-code";
  /** Step 1's note: why the person is there again, and that what they typed at step 2 is kept, if it is. */
  const noteStep1 = (sentence: string) => codeNotice.set(draft === null ? sentence : `${sentence} ${words.setupCode.draftKept}`);
  /**
   * Keeps what step 2 held as it went, if step 1 or the problem screen is what comes now: step 2
   * may open again after either. Any other screen drops it.
   */
  const keepDraft = (fields: Draft) => {
    const now = untracked(view);
    if (isEmptyDraft(fields) || !(isStep1(now) || now.kind === "problem")) return;
    dropDraft();
    draft = { fields, wall: Date.now(), mono: performance.now() };
    draftTimer = setTimeout(dropDraft, DRAFT_KEPT_MS);
    const notice = untracked(codeNotice);
    if (notice !== null && !notice.endsWith(words.setupCode.draftKept)) codeNotice.set(`${notice} ${words.setupCode.draftKept}`);
  };
  /** Gives step 2 what was typed, once: the app keeps it no longer. A computer that slept counts its time asleep. */
  const takeDraft = (): Draft | null => {
    const kept = draft;
    dropDraft();
    if (kept === null) return null;
    const elapsed = Math.max(Date.now() - kept.wall, performance.now() - kept.mono);
    return elapsed < DRAFT_KEPT_MS ? kept.fields : null;
  };

  /**
   * Asks the server where setup stands, and resolves with the key of the screen shown then, or
   * `null` when this ask gave way. Only one request runs at a time: a second ask does nothing,
   * apart from step 1's, before which the one that runs gives way.
   */
  const ask = async (why: "start" | "retry" | "return" | "code"): Promise<string | null> => {
    // Step 2, the sign-in or the reset is mid-passkey or mid-request: its own answer says what comes next.
    if (why === "return" && busy()) return null;
    if (running !== null) {
      if (why !== "code") return null;
      running.abort();
      trying.set(false);
    }
    const mine = new AbortController();
    running = mine;
    const before = untracked(view);
    if (why === "retry") {
      trying.set(true);
      status.set(words.problems.retrying);
    }
    const outcome = await props.client.get(SETUP_STATE_PATH, readSetupState, { signal: mine.signal });
    if (running !== mine) return null;
    running = null;
    trying.set(false);
    if (outcome.kind === "cancelled") return null;
    if (why === "return") {
      // The person pressed while this ask ran: the answer must not take the screen away.
      if (busy()) return null;
      // The ask failed, and a screen of setup stands: it stays, with what is typed in it.
      if (outcome.kind !== "ok" && before.kind === "landing") return keyOf(before);
    }
    const next = viewOf(outcome);
    if (why === "retry") status.set(sameProblem(before, next) ? words.problems.same : "");
    // A note goes when another screen opens, and stays over a problem screen: the sign-in's is set
    // before the ask that leads there, and that ask can fail first.
    if (next.kind === "landing") {
      if (next.landing.screen !== "sign-in") signInNotice.set(null);
      if (!isStep1(next)) {
        codeNotice.set(null);
      } else if (keyOf(before) === "account") {
        // Step 2 gave way to step 1 by the server's word, as when the page comes back after the
        // claim ticket's 30 minutes: step 1 says why. Step 2's cleanup then hands over what was typed.
        codeNotice.set(errorSentences.claim_ticket_expired);
      } else if (before.kind === "problem" && draft !== null && untracked(codeNotice) === null) {
        // The same, with the problem screen between the two: what was typed is kept already.
        noteStep1(errorSentences.claim_ticket_expired);
      }
      if (next.landing.screen === "sign-in" || next.landing.screen === "next-step") dropDraft();
    }
    view.set(next);
    return keyOf(next);
  };

  /** Step 2 cannot go on: step 1 again, opened by the app, with the note and what was typed. */
  const sendBack: AccountScreenProps["onSentBack"] = (reason, fields) => {
    running?.abort();
    running = null;
    trying.set(false);
    signInNotice.set(null);
    codeNotice.set(BACK_NOTICE[reason]);
    view.set({ kind: "landing", landing: { screen: "setup-code" }, organisation: null });
    keepDraft(fields);
  };

  const steps: StepActions = {
    client: props.client,
    onCodeAccepted: () => ask("code"),
    onClaimedAlready: () => {
      signInNotice.set(words.screens.signIn.claimedAlready);
      return ask("code");
    },
    signInNotice: () => signInNotice(),
    codeNotice: () => codeNotice(),
    signIn: {
      onSignedIn: () => ask("code"),
      onBusy: (now) => {
        signInBusy = now;
      },
    },
    signedIn: {
      onSignedOut: () => {
        signInNotice.set(words.screens.signIn.signedOut);
        return ask("code");
      },
      // The session ended: the sign-in says so, with the sentence of the server's answer.
      onNotSignedIn: () => {
        signInNotice.set(errorSentences.not_signed_in);
        return ask("code");
      },
    },
    account: {
      takeDraft,
      // The sign-in's note is for the browser that the server does not take as signed in: the vault ignores it.
      onCreated: () => {
        signInNotice.set(words.screens.signIn.createdNotSignedIn);
        return ask("code");
      },
      onSentBack: sendBack,
      onClaimed: (reason) => {
        signInNotice.set(reason === "claimed_by_you" ? words.screens.signIn.createdNotSignedIn : words.screens.signIn.claimedFirst);
        return ask("code");
      },
      onGone: (fields) => {
        accountPhase = "editing";
        keepDraft(fields);
      },
      onPhase: (phase) => {
        accountPhase = phase;
      },
    },
  };

  cleanup(() => {
    running?.abort();
    running = null;
    dropDraft();
  });
  void ask("start");
  askAgainOnReturn(() => void ask("return"));

  const key = computed(() => keyOf(view()));
  const organisation = () => {
    const now = view();
    return now.kind === "landing" ? now.organisation : null;
  };
  const problem = () => {
    const now = view();
    return now.kind === "problem" ? now.problem : null;
  };

  return (
    <SetupShell organisation={organisation()}>
      {() => {
        key();
        return untracked(() => screenFor(view(), problem, trying, status, () => void ask("retry"), steps));
      }}
    </SetupShell>
  );
}

/** Whether a retry ended with the words it started with. */
function sameProblem(before: View, after: View): boolean {
  return (
    before.kind === "problem" &&
    after.kind === "problem" &&
    describeProblem(before.problem).sentence === describeProblem(after.problem).sentence
  );
}

/** What the landing screens need of the app: the client, the asks of step 1, and what step 2 hands over. */
interface StepActions {
  readonly client: Client;
  readonly onCodeAccepted: () => Promise<string | null>;
  readonly onClaimedAlready: () => Promise<string | null>;
  readonly signInNotice: () => string | null;
  readonly codeNotice: () => string | null;
  readonly signIn: { readonly onSignedIn: () => Promise<string | null>; readonly onBusy: (busy: boolean) => void };
  readonly signedIn: Pick<SignedInProps, "onSignedOut" | "onNotSignedIn">;
  readonly account: Pick<AccountScreenProps, "onCreated" | "onSentBack" | "onClaimed" | "onGone" | "onPhase"> & {
    readonly takeDraft: () => Draft | null;
  };
}

function screenFor(
  view: View,
  problem: () => SetupProblem | null,
  trying: () => boolean,
  status: () => string,
  retry: () => void,
  steps: StepActions,
): JSX.Element {
  switch (view.kind) {
    case "loading":
      return <LoadingScreen />;
    case "problem":
      return (
        <ProblemScreen
          title={words.problems.setupStateTitle}
          problem={problem() ?? view.problem}
          trying={trying()}
          status={status()}
          onRetry={retry}
        />
      );
    case "landing":
      switch (view.landing.screen) {
        case "setup-code":
          return (
            <SetupCodeScreen
              client={steps.client}
              onCodeAccepted={steps.onCodeAccepted}
              onClaimedAlready={steps.onClaimedAlready}
              notice={steps.codeNotice()}
            />
          );
        case "account":
          return (
            <AccountScreen
              client={steps.client}
              initial={steps.account.takeDraft()}
              onCreated={steps.account.onCreated}
              onSentBack={steps.account.onSentBack}
              onClaimed={steps.account.onClaimed}
              onGone={steps.account.onGone}
              onPhase={steps.account.onPhase}
            />
          );
        case "sign-in":
          return (
            <SignInScreen
              client={steps.client}
              notice={steps.signInNotice()}
              onSignedIn={steps.signIn.onSignedIn}
              onBusy={steps.signIn.onBusy}
            />
          );
        case "next-step":
          return (
            <NextStepScreen
              step={view.landing.step}
              client={steps.client}
              onSignedOut={steps.signedIn.onSignedOut}
              onNotSignedIn={steps.signedIn.onNotSignedIn}
            />
          );
      }
  }
}

/**
 * Calls `again` when the page is shown again after it was hidden (a tab in the background, a page
 * the browser kept in its back and forward cache), and after the computer woke from sleep.
 */
function askAgainOnReturn(again: () => void): void {
  let hidden = untracked(lifecycle) === "background";
  effect(() => {
    const now = lifecycle();
    if (now === "background") {
      hidden = true;
    } else if (hidden) {
      hidden = false;
      untracked(again);
    }
  });
  let wakes = untracked(wakeCount);
  effect(() => {
    const now = wakeCount();
    if (now !== wakes) {
      wakes = now;
      untracked(again);
    }
  });
}
