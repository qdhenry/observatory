// Who is signed in, and the sign-out: the last lines of a page that a signed-in person sees (step
// F4 of wiki/plans/install-and-claim.md). In phase 2 that page is the vault's (screens.tsx).
//
// It asks the server who is signed in (`GET /api/v1/me`, a use of the session) once, as it
// appears, and shows the person's name and work email beside the button "Sign out": after the
// button, so that the button does not move under a press when the answer comes. An answer of
// `not_signed_in` means the session ended: the app asks where setup stands, and lands on the
// sign-in, whose note says why. Any other failure of that request shows nothing: the line is no
// act of the person's, and the button works without it.
//
// "Sign out" ends the session (`POST /api/v1/sign-out`), and the app then asks where setup stands
// and lands on the sign-in. One sign-out runs at a time. A problem is shown above the button,
// which takes the focus and reads "Try again" where the sentence says to press it; where the
// focus is on the button already, the sentence is announced instead, so each is read once. A
// session that ended meanwhile (`not_signed_in`) counts as signed out.

import { announce, cleanup, signal, Text, untracked, View, type ViewRef } from "nsh";
import type { Client } from "../api/client";
import type { Me } from "../api/generated/Me";
import { getMe, signOut } from "../api/signIn";
import { words } from "../wording";
import { moveFocusTo } from "../ui/attention";
import { SecondaryButton } from "../ui/Button";
import { ProblemMessage } from "../ui/ProblemMessage";
import { plain } from "../ui/Sentence";
import { StatusLine } from "../ui/StatusLine";
import { namesRetry } from "./holding";
import { describeProblem } from "./problems";

export interface SignedInProps {
  readonly client: Client;
  /** The session is ended: the app asks where setup stands, and resolves with the key of the screen it shows then. */
  readonly onSignedOut: () => Promise<string | null>;
  /** The server says nobody is signed in on this browser: the app asks where setup stands, and goes there. */
  readonly onNotSignedIn: () => Promise<string | null>;
}

type Shown = ReturnType<typeof describeProblem> & { readonly retry: boolean };

export function SignedIn(props: SignedInProps) {
  const me = signal<Me | null>(null);
  const sending = signal(false);
  const problem = signal<Shown | null>(null);
  const status = signal("");
  let button: ViewRef | undefined;
  let buttonFocused = false;
  const running = new AbortController();
  // NSH keeps the last announced sentence in a live region of the page: it is emptied once it no longer holds.
  let announced = false;
  const forgetAnnounced = () => {
    if (announced) announce("");
    announced = false;
  };
  cleanup(() => {
    running.abort();
    forgetAnnounced();
  });

  void getMe(props.client, { signal: running.signal }).then((outcome) => {
    if (running.signal.aborted) return;
    if (outcome.kind === "ok") me.set(outcome.value);
    else if (outcome.kind === "error" && outcome.code === "not_signed_in") void props.onNotSignedIn();
  });

  /** Shows a problem, which clears the line under the button, and reads it once. */
  const showProblem = (shown: Shown) => {
    status.set("");
    problem.set(shown);
    if (buttonFocused) {
      announce(plain(shown.sentence));
      announced = true;
    }
    moveFocusTo(() => button);
  };

  const press = async () => {
    if (untracked(sending)) return;
    forgetAnnounced();
    problem.set(null);
    sending.set(true);
    status.set(words.signedIn.signingOut);
    const outcome = await signOut(props.client, { signal: running.signal });
    if (outcome.kind === "cancelled") return;
    if (outcome.kind === "ok" || (outcome.kind === "error" && outcome.code === "not_signed_in")) {
      // The button stays busy until the sign-in opens.
      const now = await props.onSignedOut();
      if (running.signal.aborted) return;
      sending.set(false);
      status.set("");
      // Still here: the server ended the session, yet says this browser is signed in.
      if (now !== null && now.startsWith("next-step")) showProblem({ sentence: words.signedIn.still, retry: namesRetry(words.signedIn.still) });
      return;
    }
    sending.set(false);
    const described = describeProblem(outcome);
    showProblem({ ...described, retry: namesRetry(described.sentence) });
  };

  const buttonLabel = () => {
    if (sending()) return words.signedIn.signingOut;
    return problem()?.retry === true ? words.problems.retry : words.signedIn.signOut;
  };

  return (
    <View testID="signed-in" class="w-full max-w-[560px] gap-3 border-t border-border pt-4">
      <If when={problem()}>
        {(shown) => (
          <View class="rounded-(--radius-note) border border-danger-border bg-danger-surface p-4">
            <ProblemMessage sentence={shown().sentence} answer={shown().answer} alert={false} testID="sign-out-problem" />
          </View>
        )}
      </If>
      <View class="flex-row flex-wrap items-center gap-x-4 gap-y-2">
        <View onFocusIn={() => (buttonFocused = true)} onFocusOut={() => (buttonFocused = false)}>
          <SecondaryButton
            label={buttonLabel()}
            busy={sending()}
            hint={problem() === null ? undefined : plain(problem()!.sentence)}
            onPress={() => void press()}
            onRef={(node) => (button = node)}
            testID="sign-out"
          />
        </View>
        <If when={me()}>
          {(who) => (
            <Text testID="signed-in-as" class="min-w-0 shrink text-sm leading-normal text-subtle">
              {words.signedIn.as(who().name, who().email)}
            </Text>
          )}
        </If>
      </View>
      <StatusLine text={status()} testID="sign-out-status" />
    </View>
  );
}
