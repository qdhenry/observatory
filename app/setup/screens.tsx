// The places setup opens at, and the states every load has: waiting, and a problem.
//
// Step 1, the setup code, is SetupCodeScreen.tsx (step F2), step 2, the account, is
// AccountScreen.tsx (step F3), and the sign-in is SignInScreen.tsx (step F4). The page of a
// signed-in person is here (step F5): in phase 2 it says that steps 1 and 2 are done and that the
// vault comes with a later version, and it says who is signed in, and has the sign-out
// (SignedIn.tsx). Until step F5 it was the placeholder of step F1, with "This part is not built yet."

import { Text, View } from "nsh";
import type { Client } from "../api/client";
import { words } from "../wording";
import { SecondaryButton } from "../ui/Button";
import { ProblemMessage } from "../ui/ProblemMessage";
import { StatusLine } from "../ui/StatusLine";
import { describeProblem, type SetupProblem } from "./problems";
import { Card, Screen } from "./Screen";
import { SignedIn, type SignedInProps } from "./SignedIn";

export { describeProblem, type SetupProblem } from "./problems";

/**
 * The mark beside a step: a ring with a tick for a step that is done, in the theme's `success`,
 * and a ring with a dash for one that waits, as the prototype marks a step that is done and one
 * that is not started (docs/prototype/Setup.dc.html: `circle-check`, and `minus` in the step list).
 * It is drawn from views, because a test entry cannot import an image of app/assets/. It only adds
 * a picture: the step's sentence starts with the same fact in words, so the mark has no name.
 */
function StepMark(props: { readonly done: boolean }) {
  return (
    <View
      testID={props.done ? "mark-done" : "mark-later"}
      importantForAccessibility="no-hide-descendants"
      class="mt-0.5 size-5 shrink-0 items-center justify-center rounded-full border-2"
      classList={{ "border-success": props.done, "border-input": !props.done }}
    >
      {props.done ? (
        <View class="mb-0.5 h-2 w-1 border-r-2 border-b-2 border-success" style={{ rotate: "45deg" }} />
      ) : (
        <View class="h-0.5 w-2 bg-input" />
      )}
    </View>
  );
}

function StepRow(props: { readonly name: string; readonly text: string; readonly done: boolean; readonly first?: boolean; readonly testID: string }) {
  return (
    <View
      web={{ element: "li" }}
      testID={props.testID}
      class="flex-row items-start gap-3 px-5 py-4 max-md:px-4"
      classList={{ "border-t border-border": props.first !== true }}
    >
      <StepMark done={props.done} />
      <View class="min-w-0 flex-1 gap-0.5">
        <Text class="text-[15px] leading-normal font-semibold text-heading">{props.name}</Text>
        <Text class="text-sm leading-normal text-foreground">{props.text}</Text>
      </View>
    </View>
  );
}

/**
 * Where setup stands in phase 2: steps 1 and 2 done, and the vault, which no server of this
 * version has. The rows are a card of their own, as the prototype lists what is done and what
 * waits (the rows of "What your unit still needs" in docs/prototype/Setup.dc.html).
 */
function StepsSoFar() {
  const { setupCode, account, vault } = words.after;
  return (
    <View
      web={{ element: "ol" }}
      accessibilityLabel={words.after.stepsLabel}
      testID="steps-so-far"
      class="w-full max-w-[560px] rounded-(--radius-card) border border-border bg-card"
    >
      <StepRow name={setupCode.name} text={setupCode.text} done first testID="step-setup-code" />
      <StepRow name={account.name} text={account.text} done testID="step-account" />
      <StepRow name={vault.name} text={vault.text} done={false} testID="step-vault" />
    </View>
  );
}

/** A step that this page has no screen for: a newer server names it, so the page is reloaded. */
function NoScreen() {
  return (
    <View class="w-full max-w-[560px] gap-3">
      <Card>
        <Text web={{ element: "p" }} testID="no-screen" class="text-[15px] leading-normal text-foreground">
          {words.screens.later.noScreen}
        </Text>
      </Card>
      <Text class="text-sm leading-normal text-subtle">{words.shell.saved}</Text>
    </View>
  );
}

/**
 * Signed in: the next step that is not done. In phase 2 the server has no open step after the
 * claim, so this is the vault's page: what is done, what comes with a later version, and how to
 * come back. A step this page has no words for (a newer server's) gets the page that says setup
 * goes on, and to reload. Under either: who is signed in, and the sign-out.
 */
export function NextStepScreen(props: { readonly step: string; readonly client: Client } & Pick<SignedInProps, "onSignedOut" | "onNotSignedIn">) {
  const vault = props.step === "vault";
  const { title, line } = vault ? words.screens.vault : words.screens.later;
  return (
    <Screen title={title} line={line} testID="screen-next-step">
      {vault ? (
        <View class="w-full max-w-[560px] gap-4">
          <StepsSoFar />
          <Text web={{ element: "p" }} testID="until-then" class="text-[15px] leading-normal text-foreground">
            {words.after.untilThen}
          </Text>
        </View>
      ) : (
        <NoScreen />
      )}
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

/**
 * The app could not learn where setup stands. The person can try again from the same place.
 *
 * The card is as wide as a form's card at most (560 points), so its sentence stays about 80
 * characters a line on a wide window. Until 2026-12-02 it ran the width of the page: 165
 * characters a line at 1440 points.
 */
export function ProblemScreen(props: ProblemScreenProps) {
  const described = () => describeProblem(props.problem);
  return (
    <Screen title={props.title} testID="screen-problem">
      <View testID="problem-card" class="w-full max-w-[560px]">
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
      </View>
    </Screen>
  );
}
