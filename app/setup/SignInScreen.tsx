// The sign-in: the install is claimed and this browser is not signed in (step F4 of
// wiki/plans/install-and-claim.md).
//
// The screen has the heading, one line, a note when how the person came here needs saying, one
// button, "Sign in", with the line beside it, and under the card the way in for a person whose
// passkey is lost: "I have a reset code", which opens the reset in this screen's place
// (ResetScreen.tsx). Screen 18 of the prototype (docs/prototype/Setup.dc.html) has no sign-in of
// its own, so this follows its steps 1 and 2: the same card, button, notes and words.
//
// Once the server asks for a recovery code (`recovery_code_required`, while single sign-on
// works), the card also shows one field for a code of the recovery kit, above the button. A code
// is 16 symbols, shown as `XXXX-XXXX-XXXX-XXXX`: the field is wide enough for the 19 characters,
// and its hint shows the form.
//
// What the screen does is in signInFlow.ts: the options it holds from the moment it shows, the
// press, which calls the page host script with nothing awaited before it, and every answer. This
// file draws it, and moves the focus where the flow says.
//
// Where the focus goes, and how a screen reader learns of it, as at steps 1 and 2:
//
// | What happened                                       | Shown                          | The focus      |
// |-----------------------------------------------------|--------------------------------|----------------|
// | The server asks for a recovery code, or refuses one | The field, with its error      | The field      |
// | A press with the field empty                        | The field's error              | The field      |
// | Any other problem: of the server, the network, the browser, the passkey | A problem above the button; Try again where it can help | The button, whose hint it is |
// | The prompt was closed or ran out of time            | The line under the button      | Stays          |
// | Signed in                                           | The page the server names      | Its heading    |
// | "I have a reset code", and back                     | The reset, or the sign-in      | Its heading    |
//
// Where the focus is already, the sentence is announced instead, so each is read once. A problem
// of the options that the flow fetched by itself is shown at once and told at the next press.
//
// The button is never disabled, so a keyboard always reaches it, and a press always says what it
// does. While the browser asks for the passkey and the server signs the person in, the field is
// read-only, the button is busy, another press does nothing, and the reset cannot be opened.
//
// A note belongs to the screen: how the person came here (SetupApp.tsx), or, after a reset, that
// the new passkey is the account's only way in. It stays until another screen opens.

import { announce, cleanup, signal, Text, untracked, View, type ViewRef } from "nsh";
import type { Client } from "../api/client";
import { pagePasskeys, type Passkeys } from "../api/passkeys";
import { LONGEST_RECOVERY_CODE, requestSignInOptions, signIn } from "../api/signIn";
import { words } from "../wording";
import { moveFocusTo } from "../ui/attention";
import { PrimaryButton, SecondaryButton } from "../ui/Button";
import { ProblemMessage } from "../ui/ProblemMessage";
import { plain, Sentence } from "../ui/Sentence";
import { StatusLine } from "../ui/StatusLine";
import { TextField, type FieldHandle } from "../ui/TextField";
import { ResetScreen } from "./ResetScreen";
import { Card, Screen } from "./Screen";
import { createSignInFlow } from "./signInFlow";

export interface SignInScreenProps {
  readonly client: Client;
  /** The page's passkeys; the app's own unless a test gives others. */
  readonly passkeys?: Passkeys;
  /** How the person came here, when that needs saying (SetupApp.tsx). */
  readonly notice?: string | null;
  /**
   * The server signed the person in: the app asks where setup stands, and resolves with the key
   * of the screen it shows then. While that is still the sign-in, the browser kept no session.
   */
  readonly onSignedIn: () => Promise<string | null>;
  /**
   * Whether a prompt of the browser is open or a request of the person's runs. Meanwhile the app
   * must not take the screen away: its going closes the prompt and ends the request.
   */
  readonly onBusy?: (busy: boolean) => void;
}

/** The sign-in, and in its place the reset while the person chose "I have a reset code". */
export function SignInScreen(props: SignInScreenProps) {
  const resetting = signal(false);
  /** Said by the sign-in once a reset is done, in place of how the person came here. */
  const resetNote = signal<string | null>(null);
  return (
    <View>
      {() =>
        resetting()
          ? untracked(() => (
              <ResetScreen
                client={props.client}
                passkeys={props.passkeys}
                onBusy={props.onBusy}
                onBack={() => resetting.set(false)}
                onDone={() => {
                  resetNote.set(words.screens.signIn.resetDone);
                  resetting.set(false);
                }}
              />
            ))
          : untracked(() => (
              <SignInForm
                client={props.client}
                passkeys={props.passkeys}
                notice={resetNote() ?? props.notice}
                onSignedIn={props.onSignedIn}
                onBusy={props.onBusy}
                onReset={() => resetting.set(true)}
              />
            ))
      }
    </View>
  );
}

function SignInForm(props: SignInScreenProps & { readonly onReset: () => void }) {
  const { title, line } = words.screens.signIn;
  let field: FieldHandle | undefined;
  let button: ViewRef | undefined;
  let buttonFocused = false;
  // NSH keeps the last announced sentence in a live region of the page: it is emptied once it no longer holds.
  let announced = false;
  const forgetAnnounced = () => {
    if (announced) announce("");
    announced = false;
  };

  /** Reads `sentence` once: by moving the focus to what it describes, or, where the focus is already, by announcing it. */
  const tell = (target: "code" | "button", sentence: string) => {
    const there = target === "button" ? buttonFocused : (field?.hasFocus() ?? false);
    if (there) {
      announce(plain(sentence));
      announced = true;
    }
    if (target === "button") moveFocusTo(() => button);
    // The field may appear with this very sentence: it is there once this turn's views are on screen.
    else setTimeout(() => field?.focusAndSelect(), 0);
  };

  const flow = createSignInFlow({
    requestOptions: (signal) => requestSignInOptions(props.client, { signal }),
    signIn: (credential, recoveryCode, signal) => signIn(props.client, credential, recoveryCode, { signal }),
    passkeys: props.passkeys ?? pagePasskeys,
    onPhase: (phase) => props.onBusy?.(phase === "prompt" || phase === "sending"),
    tell,
    // Still here after the ask: the server signed the person in, yet says this browser is not signed in.
    signedIn: () =>
      void props.onSignedIn().then((now) => {
        if (now === "sign-in") flow.stuck();
      }),
  });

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

  const buttonLabel = () => {
    const phase = flow.phase();
    if (phase === "prompt") return words.signIn.waiting;
    if (phase === "sending" || phase === "done") return words.signIn.sending;
    return flow.problem()?.retry === true ? words.problems.retry : words.signIn.send;
  };

  return (
    <Screen title={title} line={line} testID="screen-sign-in">
      {/* Only with a note, so the sign-in keeps its spacing without one. The line appears empty and
          takes its words a moment later (StatusLine), so a screen reader reads them. */}
      <If when={props.notice}>{(notice) => <StatusLine text={notice()} boxed testID="sign-in-notice" />}</If>
      <View class="w-full max-w-[560px] gap-6">
        <Card>
          <If when={flow.codeNeeded()}>
            <TextField
              label={words.signIn.codeLabel}
              hint={words.signIn.codeHint}
              error={flow.codeError()}
              value={flow.code()}
              onChange={(value) => flow.change(value)}
              onSubmit={press}
              onHandle={(handle) => (field = handle)}
              testID="recovery-code"
              code
              long
              readonly={!idle()}
              maxLength={LONGEST_RECOVERY_CODE * 4}
              autoComplete="off"
              autoCapitalize="none"
              autoCorrect={false}
              returnKeyType="go"
            />
          </If>
          <If when={flow.problem()}>
            {(shown) => (
              <View class="rounded-(--radius-note) border border-danger-border bg-danger-surface p-4">
                <ProblemMessage sentence={shown().sentence} answer={shown().answer} alert={false} testID="sign-in-problem" />
              </View>
            )}
          </If>
          <View class="gap-2">
            <View class="flex-row flex-wrap items-center gap-x-4 gap-y-2">
              <View onFocusIn={() => (buttonFocused = true)} onFocusOut={() => (buttonFocused = false)}>
                <PrimaryButton
                  label={buttonLabel()}
                  busy={!idle() || flow.waiting()}
                  hint={flow.problem() === null ? undefined : plain(flow.problem()!.sentence)}
                  onPress={press}
                  onRef={(node) => (button = node)}
                  testID="sign-in"
                />
              </View>
              <Text class="min-w-0 shrink text-sm leading-normal text-subtle">{words.signIn.note}</Text>
            </View>
            <StatusLine text={flow.status()} testID="sign-in-status" />
          </View>
        </Card>
        <View class="gap-3">
          <Sentence text={words.signIn.lost} testID="sign-in-lost" class="text-[15px] leading-normal text-subtle" />
          <SecondaryButton
            label={words.signIn.haveResetCode}
            onPress={() => {
              // Mid-sign-in the screen stays: its going would close the prompt and end the request.
              if (flow.phase() === "idle") props.onReset();
            }}
            testID="have-reset-code"
            class="self-start"
          />
        </View>
      </View>
    </Screen>
  );
}
