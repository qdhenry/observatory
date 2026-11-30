// Setup in the browser: ask the server where setup stands, and open the matching screen.
//
// Each step's completion is a fact on the server, not in the browser (the plan's "Resuming"), so
// a person who closes the browser at any step comes back to the same place. The app asks again
// when the page is shown again: after its tab was hidden, after the browser brought it back from
// its back and forward cache, and after the computer woke from sleep.
//
// A screen stays while the app asks again. It is built anew, and takes the focus, only when the
// answer leads to another screen, so a retry or a fresh ask leaves the focus where it was.

import { cleanup, computed, effect, lifecycle, signal, untracked, wakeCount, type JSX } from "nsh";
import type { Client, Outcome } from "../api/client";
import { landingFor, organisationFor, readSetupState, SETUP_STATE_PATH, type Landing, type SetupState } from "../api/setupState";
import { words } from "../wording";
import { SetupShell } from "./SetupShell";
import {
  AccountScreen,
  describeProblem,
  LoadingScreen,
  NextStepScreen,
  ProblemScreen,
  SetupCodeScreen,
  SignInScreen,
  type SetupProblem,
} from "./screens";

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
  let running: AbortController | null = null;

  /** Asks the server where setup stands. Only one request runs at a time. */
  const ask = async (why: "start" | "retry" | "return") => {
    if (running !== null) return;
    const mine = new AbortController();
    running = mine;
    const before = untracked(view);
    if (why === "retry") {
      trying.set(true);
      status.set(words.problems.retrying);
    }
    const outcome = await props.client.get(SETUP_STATE_PATH, readSetupState, { signal: mine.signal });
    if (running !== mine) return;
    running = null;
    trying.set(false);
    if (outcome.kind === "cancelled") return;
    const next = viewOf(outcome);
    if (why === "retry") status.set(sameProblem(before, next) ? words.problems.same : "");
    view.set(next);
  };

  cleanup(() => {
    running?.abort();
    running = null;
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
        return untracked(() => screenFor(view(), problem, trying, status, () => void ask("retry")));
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

function screenFor(
  view: View,
  problem: () => SetupProblem | null,
  trying: () => boolean,
  status: () => string,
  retry: () => void,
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
          return <SetupCodeScreen />;
        case "account":
          return <AccountScreen />;
        case "sign-in":
          return <SignInScreen />;
        case "next-step":
          return <NextStepScreen step={view.landing.step} />;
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
