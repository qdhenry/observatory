// The reset of the first org admin's passkey, which the sign-in opens in its own place when the
// person chooses "I have a reset code" (step F4 of wiki/plans/install-and-claim.md).
//
// The screen has the heading, one line, where a reset code comes from, one field for the code,
// one button and, under the card, the way back to the sign-in. The button reads "Check the code"
// until the server took the code, and then "Create a passkey": that press makes the new passkey.
// Once the server saved it, nobody is signed in: the sign-in opens again, with a note that the
// new passkey is the account's only way in now.
//
// What the screen does is in resetFlow.ts. This file draws it, and moves the focus where the
// flow says:
//
// | What happened                                          | Shown                        | The focus      |
// |--------------------------------------------------------|------------------------------|----------------|
// | A press with the field empty, or a code the server refused | The field's error        | The field      |
// | The server took the code                               | The line under the button    | Stays          |
// | Any other problem: of the server, the network, the browser, the passkey | A problem above the button; Try again where it can help | The button, whose hint it is |
// | The prompt was closed or ran out of time               | The line under the button    | Stays          |
// | The page is shown again while a checked code is held   | The button reads Check the code until the page has checked the code again by itself | Stays |
// | A reset got no answer, and the code no longer works since | A problem above the button: the new passkey may be saved, sign in with it first | The way back to the sign-in, whose hint it is |
// | The new passkey is saved                               | The sign-in, with a note     | Its heading    |
//
// Where the focus is already, the sentence is announced instead, so each is read once.
//
// The page shown again is the signal that the app asks where setup stands on (shownAgain.ts): what
// the reset held while the page was away may no longer be the server's, and resetFlow.ts says why
// the button must not make a passkey from it.
//
// The button is never disabled. While the server checks the code, the browser makes the passkey
// and the server saves it, the field is read-only, the button is busy, another press does
// nothing, and the way back is closed.
//
// The code goes to the server in the bodies of its two requests, and nowhere else: not to the
// page's address, its storage or a log. The field is emptied once the reset is done, and when
// the screen goes.

import { announce, cleanup, View, type ViewRef } from "nsh";
import type { Client } from "../api/client";
import { pagePasskeys, type Passkeys } from "../api/passkeys";
import { requestResetOptions, resetPasskey } from "../api/signIn";
import { words } from "../wording";
import { moveFocusTo } from "../ui/attention";
import { PrimaryButton, SecondaryButton } from "../ui/Button";
import { ProblemMessage } from "../ui/ProblemMessage";
import { plain, Sentence } from "../ui/Sentence";
import { StatusLine } from "../ui/StatusLine";
import { TextField, type FieldHandle } from "../ui/TextField";
import { createResetFlow } from "./resetFlow";
import { Card, Screen } from "./Screen";
import { onShownAgain } from "./shownAgain";

export interface ResetScreenProps {
  readonly client: Client;
  /** The page's passkeys; the app's own unless a test gives others. */
  readonly passkeys?: Passkeys;
  /** The new passkey is saved: the sign-in opens again, and says so. */
  readonly onDone: () => void;
  /** The person goes back to the sign-in. */
  readonly onBack: () => void;
  /** Whether a prompt of the browser is open or a request of the person's runs: the app must not take the screen away. */
  readonly onBusy?: (busy: boolean) => void;
}

export function ResetScreen(props: ResetScreenProps) {
  const { title, line } = words.screens.reset;
  let field: FieldHandle | undefined;
  let button: ViewRef | undefined;
  let buttonFocused = false;
  let back: ViewRef | undefined;
  let backFocused = false;
  // NSH keeps the last announced sentence in a live region of the page: it is emptied once it no longer holds.
  let announced = false;
  const forgetAnnounced = () => {
    if (announced) announce("");
    announced = false;
  };

  /** Reads `sentence` once: by moving the focus to what it describes, or, where the focus is already, by announcing it. */
  const tell = (target: "code" | "button" | "leave", sentence: string) => {
    const there = target === "button" ? buttonFocused : target === "leave" ? backFocused : (field?.hasFocus() ?? false);
    if (there) {
      announce(plain(sentence));
      announced = true;
    }
    if (target === "button") moveFocusTo(() => button);
    else if (target === "leave") moveFocusTo(() => back);
    else field?.focusAndSelect();
  };

  const flow = createResetFlow({
    requestOptions: (code, signal) => requestResetOptions(props.client, code, { signal }),
    reset: (code, credential, signal) => resetPasskey(props.client, code, credential, { signal }),
    passkeys: props.passkeys ?? pagePasskeys,
    onPhase: (phase) => props.onBusy?.(phase === "checking" || phase === "prompt" || phase === "saving"),
    tell,
    done: () => props.onDone(),
  });

  // What the reset holds may be another tab's work by now: it checks the code again first.
  onShownAgain(() => flow.shownAgain());

  cleanup(() => {
    flow.dispose();
    props.onBusy?.(false);
    forgetAnnounced();
  });

  const press = () => {
    forgetAnnounced();
    flow.press();
  };

  const idle = () => flow.phase() === "idle";

  /** The sentence of a problem that names the way back to the sign-in: that button's hint, not the form's. */
  const leaveHint = () => (flow.problem()?.source === "saved" ? plain(flow.problem()!.sentence) : undefined);

  const buttonLabel = () => {
    switch (flow.phase()) {
      case "checking":
        return words.reset.checking;
      case "prompt":
        return words.reset.waiting;
      case "saving":
      case "done":
        return words.reset.saving;
      case "idle":
        if (flow.problem()?.retry === true) return words.problems.retry;
        return flow.ready() ? words.reset.create : words.reset.check;
    }
  };

  return (
    <Screen title={title} line={line} testID="screen-reset">
      <View class="w-full max-w-[560px] gap-6">
        <Card>
          <Sentence text={words.reset.where} testID="reset-where" class="text-[15px] leading-normal text-subtle" />
          <TextField
            label={words.reset.label}
            hint={words.reset.hint}
            error={flow.codeError()}
            value={flow.typed()}
            onChange={(value) => flow.change(value)}
            onSubmit={press}
            onHandle={(handle) => (field = handle)}
            testID="reset-code"
            code
            readonly={!idle()}
            autoComplete="off"
            autoCapitalize="characters"
            autoCorrect={false}
            returnKeyType="go"
          />
          <If when={flow.problem()}>
            {(shown) => (
              <View class="rounded-(--radius-note) border border-danger-border bg-danger-surface p-4">
                <ProblemMessage sentence={shown().sentence} answer={shown().answer} alert={false} testID="reset-problem" />
              </View>
            )}
          </If>
          <View class="gap-2">
            <View onFocusIn={() => (buttonFocused = true)} onFocusOut={() => (buttonFocused = false)} class="self-start">
              <PrimaryButton
                label={buttonLabel()}
                busy={!idle() || flow.waiting()}
                hint={flow.problem() === null || leaveHint() !== undefined ? undefined : plain(flow.problem()!.sentence)}
                onPress={press}
                onRef={(node) => (button = node)}
                testID="reset-send"
              />
            </View>
            <StatusLine text={flow.status()} testID="reset-status" />
          </View>
        </Card>
        <View onFocusIn={() => (backFocused = true)} onFocusOut={() => (backFocused = false)} class="self-start">
          <SecondaryButton
            label={words.reset.back}
            hint={leaveHint()}
            onPress={() => {
              // Mid-reset the screen stays: its going would close the prompt and end the request.
              if (flow.phase() === "idle") props.onBack();
            }}
            onRef={(node) => (back = node)}
            testID="reset-back"
          />
        </View>
      </View>
    </Screen>
  );
}
