// The places setup opens at, and the states every load has: waiting, and a problem.
//
// Step 1, the setup code, is SetupCodeScreen.tsx (step F2), step 2, the account, is
// AccountScreen.tsx (step F3), and the sign-in is SignInScreen.tsx (step F4). The next step is
// still the placeholder of step F1: it has its heading and its line, and says that its form is
// not built yet; F5 builds it. Since step F4 it says who is signed in, and has the sign-out
// (SignedIn.tsx).

import { Text } from "nsh";
import type { Client } from "../api/client";
import { words } from "../wording";
import { SecondaryButton } from "../ui/Button";
import { ProblemMessage } from "../ui/ProblemMessage";
import { StatusLine } from "../ui/StatusLine";
import { describeProblem, type SetupProblem } from "./problems";
import { Card, Screen } from "./Screen";
import { SignedIn, type SignedInProps } from "./SignedIn";

export { describeProblem, type SetupProblem } from "./problems";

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

/**
 * Signed in: the next step that is not done. In phase 2 the server has no open step after the
 * claim, so this is the vault, and F5 builds the page. A step this page has no words for (a newer
 * server's) gets the page that says setup goes on. Under it: who is signed in, and the sign-out.
 */
export function NextStepScreen(props: { readonly step: string; readonly client: Client } & Pick<SignedInProps, "onSignedOut" | "onNotSignedIn">) {
  const { title, line } = props.step === "vault" ? words.screens.vault : words.screens.later;
  return (
    <Screen title={title} line={line} testID="screen-next-step">
      <NotBuilt />
      <SavedNote />
      <SignedIn client={props.client} onSignedOut={props.onSignedOut} onNotSignedIn={props.onNotSignedIn} />
    </Screen>
  );
}

/** While the app waits for the server. The line is read out, as a status. */
export function LoadingScreen() {
  return <StatusLine text={words.loading} testID="screen-loading" />;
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
