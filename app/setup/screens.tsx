// The places setup opens at, and the states every load has: waiting, and a problem.
//
// Step 1, the setup code, is SetupCodeScreen.tsx (step F2). The other landing screens are still
// the placeholders of step F1: each has its heading and its line, and says that its form is not
// built yet. F3 builds step 2, F4 the sign-in, F5 the next step.

import { Text } from "nsh";
import type { Problem } from "../api/client";
import { sentenceForError, words } from "../wording";
import { SecondaryButton } from "../ui/Button";
import { ProblemMessage } from "../ui/ProblemMessage";
import { StatusLine } from "../ui/StatusLine";
import { Card, Screen } from "./Screen";

function NotBuilt() {
  return (
    <Card>
      <Text web={{ element: "p" }} class="text-[15px] leading-normal text-foreground">
        {words.screens.notBuilt}
      </Text>
    </Card>
  );
}

function SavedNote() {
  return <Text class="text-[13px] text-subtle">{words.shell.saved}</Text>;
}

/** Step 2: the first org admin's account. F3 builds its form. */
export function AccountScreen() {
  const { title, line } = words.screens.account;
  return (
    <Screen title={title} line={line} testID="screen-account">
      <NotBuilt />
      <SavedNote />
    </Screen>
  );
}

/**
 * The install is claimed and this browser is not signed in. F4 builds it. `notice` says how the
 * person came here, when that needs saying: after a setup code sent to an install that is claimed
 * already. The heading takes the focus, and a screen reader then reads the notice by itself.
 */
export function SignInScreen(props: { readonly notice?: string | null }) {
  const { title, line } = words.screens.signIn;
  return (
    <Screen title={title} line={line} testID="screen-sign-in">
      <StatusLine text={props.notice ?? ""} boxed testID="sign-in-notice" />
      <NotBuilt />
    </Screen>
  );
}

/**
 * Signed in: the next step that is not done. In phase 2 the server has no open step after the
 * claim, so this is the vault, and F5 builds the page. A step this page has no words for (a newer
 * server's) gets the page that says setup goes on.
 */
export function NextStepScreen(props: { readonly step: string }) {
  const { title, line } = props.step === "vault" ? words.screens.vault : words.screens.later;
  return (
    <Screen title={title} line={line} testID="screen-next-step">
      <NotBuilt />
      <SavedNote />
    </Screen>
  );
}

/** While the app waits for the server. The line is read out, as a status. */
export function LoadingScreen() {
  return <StatusLine text={words.loading} testID="screen-loading" />;
}

/**
 * A problem with where setup stands: one of a request, or an answer that does not fit together, as
 * a signed-in browser whose first steps the server says are not done.
 */
export type SetupProblem = Problem | { readonly kind: "first-steps-missing"; readonly requestId: string | null };

/** The sentence for a problem, and the answer it came with, if any. */
export function describeProblem(problem: SetupProblem): { sentence: string; answer?: { requestId: string | null } } {
  switch (problem.kind) {
    case "first-steps-missing":
      return { sentence: words.problems.firstStepsMissing, answer: { requestId: problem.requestId } };
    case "unreachable":
      return { sentence: words.problems.unreachable };
    case "timeout":
      return { sentence: words.problems.timeout };
    case "unreadable":
      return { sentence: words.problems.unreadable, answer: { requestId: problem.requestId } };
    case "error":
      return { sentence: sentenceForError(problem.code), answer: { requestId: problem.requestId } };
  }
}

interface ProblemScreenProps {
  readonly title: string;
  /** The problem now. It changes in place when a retry gives another one, and the screen stays. */
  readonly problem: SetupProblem;
  /** Whether a retry runs: the button says so, and keeps the focus. */
  readonly trying: boolean;
  /** What the line under the button says: that the app is trying again, or what came of it. */
  readonly status: string;
  readonly onRetry: () => void;
}

/** The app could not learn where setup stands. The person can try again from the same place. */
export function ProblemScreen(props: ProblemScreenProps) {
  const described = () => describeProblem(props.problem);
  return (
    <Screen title={props.title} testID="screen-problem">
      <Card tone="problem">
        <ProblemMessage sentence={described().sentence} answer={described().answer} testID={`problem-${props.problem.kind}`} />
        <SecondaryButton
          label={props.trying ? words.problems.retrying : words.problems.retry}
          busy={props.trying}
          onPress={props.onRetry}
          testID="retry"
          class="self-start"
        />
        <StatusLine text={props.status} testID="retry-status" />
      </Card>
    </Screen>
  );
}
