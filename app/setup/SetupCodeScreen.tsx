// Step 1 of setup: the setup code (step F2 of wiki/plans/install-and-claim.md).
//
// The screen has the heading, one line that says where the code comes from, one labelled field
// and one button, as screen 18 of the prototype has them (docs/prototype/Setup.dc.html).
//
// The field takes what a person types or pastes, as it is: it formats nothing while they type,
// forces no capitals and is not split into boxes. The server reads the code leniently (white space,
// invisible characters, hyphens, dashes, small and wide letters, `O` for `0`, `I` and `L` for `1`),
// and `prepareCode` changes only what a person cannot see or tell apart, as the server reads it.
// The app checks no form of its own beyond that: an empty field,
// and a text longer than the server reads, are the two things it refuses without asking.
//
// The button and the return key send. One try runs at a time: while the server checks, the button
// does nothing, the field is read-only (what the answer is about is what was sent), and no earlier
// error or problem stays on screen. Once the code is right, the field is emptied, the app asks the
// server again where setup stands and opens the screen it names, whose heading takes the focus.
// The code goes to the server in the body of one request, and nowhere else: not to the page's
// address, its storage or a log.
//
// Where the focus goes after each answer, and how a screen reader learns of it:
//
// | The answer                                  | Shown                         | The focus     | Read out                        |
// |---------------------------------------------|-------------------------------|---------------|---------------------------------|
// | Right                                       | The next screen               | Its heading   | The heading                     |
// | Malformed, wrong, expired; empty, too long, | The error, with the field     | The field,    | By the focus coming to the      |
// | the same wrong code again                   | marked invalid                | text selected | field, which the error describes |
// | Already claimed                             | The sign-in, with a note      | Its heading   | The heading, then the note      |
// | Any other: busy, wrong address, no answer,  | A problem under the field;    | The button,   | By the focus coming to the      |
// | an answer that cannot be read, a fault, ... | Try again where it can help   | which it      | button, which the problem       |
// |                                             |                               | describes     | describes                       |
//
// A problem of the code takes the focus to the field, where the person corrects it. Any other
// problem says nothing against the code, so it leaves the field as it is and takes the focus to the
// button. Where the focus is there already, moving it would read nothing, so the sentence is
// announced instead: in a browser a click on the button leaves the focus in the field (NSH cancels
// the press's `mousedown`), so a field error after a click is announced, and after Tab and Enter it
// is read by the focus move. Either way each sentence is read once. The field keeps what was typed
// after every answer but the right one.

import { announce, cleanup, signal, untracked, View, type ViewRef } from "nsh";
import { claim, codeReading, prepareCode } from "../api/claim";
import type { Client, Problem } from "../api/client";
import { errorSentences, words } from "../wording";
import { moveFocusTo } from "../ui/attention";
import { PrimaryButton } from "../ui/Button";
import { ProblemMessage } from "../ui/ProblemMessage";
import { plain } from "../ui/Sentence";
import { StatusLine } from "../ui/StatusLine";
import { TextField, type FieldHandle } from "../ui/TextField";
import { Card, Screen } from "./Screen";
import { describeProblem } from "./screens";

interface SetupCodeScreenProps {
  readonly client: Client;
  /**
   * The code was right: asks the server where setup stands, and resolves with the screen the
   * app shows now. While this screen is still the one shown, the browser holds no ticket.
   */
  readonly onCodeAccepted: () => Promise<string | null>;
  /** The install is claimed already: the app asks the server where setup stands, and goes there. */
  readonly onClaimedAlready: () => Promise<string | null>;
  /**
   * Why the person is here again, after step 2: the proof of the setup code is gone or ends too
   * soon (step F3). Shown boxed under the line; the heading takes the focus, and a screen reader
   * then reads the note by itself.
   */
  readonly notice?: string | null;
}

/** A problem that is not about the code: its sentence, its answer if one came, and whether trying again can help. */
type FormProblem = ReturnType<typeof describeProblem> & { readonly retry: boolean };

/** The error codes after which the same try may succeed: the server or the way to it was the trouble. */
const RETRY_HELPS = new Set(["busy", "not_ready", "internal", "timeout"]);

/** Whether pressing the button again can help: not for a page at the wrong address, nor for a request the server cannot use. */
function retryHelps(problem: Problem): boolean {
  return problem.kind !== "error" || RETRY_HELPS.has(problem.code);
}

export function SetupCodeScreen(props: SetupCodeScreenProps) {
  const { title, line } = words.screens.setupCode;
  const typed = signal("");
  const sending = signal(false);
  const fieldError = signal<string | null>(null);
  const problem = signal<FormProblem | null>(null);
  const status = signal("");
  let field: FieldHandle | undefined;
  let button: ViewRef | undefined;
  let buttonFocused = false;
  /** How the server read the code it last called wrong: sending that code again would only spend a try. */
  let lastWrong: string | null = null;
  const running = new AbortController();
  // NSH keeps the last announced sentence in a live region of the page, where a screen reader
  // that reads the page from the top would find it again. It is emptied when it no longer holds.
  let announced = false;
  const forgetAnnounced = () => {
    if (announced) announce("");
    announced = false;
  };
  cleanup(() => {
    running.abort();
    forgetAnnounced();
  });

  /** Reads `sentence` once: by moving the focus to what it describes, or, where the focus is already, by announcing it. */
  const tell = (sentence: string, focusIsThere: boolean, moveFocus: () => void) => {
    if (focusIsThere) {
      announce(plain(sentence));
      announced = true;
    }
    moveFocus();
  };

  /** A problem of the code: shown with the field, which takes the focus. */
  const refuseCode = (sentence: string) => {
    problem.set(null);
    status.set("");
    fieldError.set(sentence);
    tell(sentence, field?.hasFocus() ?? false, () => field?.focusAndSelect());
  };

  /** Any other problem: shown under the field; the button, which it describes, takes the focus. */
  const showProblem = (given: FormProblem) => {
    fieldError.set(null);
    status.set("");
    problem.set(given);
    tell(given.sentence, buttonFocused, () => moveFocusTo(() => button));
  };

  const send = async () => {
    if (untracked(sending)) return;
    forgetAnnounced();
    const prepared = prepareCode(untracked(typed));
    if (prepared.kind === "empty") return refuseCode(words.setupCode.empty);
    if (prepared.kind === "too-long") return refuseCode(errorSentences.setup_code_malformed);
    const reading = codeReading(prepared.code);
    if (reading === lastWrong) return refuseCode(words.setupCode.unchanged);

    // Nothing of the last answer stays while the server checks this one.
    fieldError.set(null);
    problem.set(null);
    sending.set(true);
    status.set(words.setupCode.checking);
    const outcome = await claim(props.client, prepared.code, { signal: running.signal });
    if (outcome.kind === "cancelled") return;

    if (outcome.kind === "ok" || (outcome.kind === "error" && outcome.code === "already_claimed")) {
      // The code is used or no longer needed: the field lets go of it before the screen goes, so
      // that nothing on the page holds it any more. The button stays busy until the next screen.
      typed.set("");
      const claimedAlready = outcome.kind === "error";
      const now = await (claimedAlready ? props.onClaimedAlready() : props.onCodeAccepted());
      if (running.signal.aborted) return;
      sending.set(false);
      status.set("");
      // Still here: the answer did not lead on. After a right code, the browser did not keep its
      // ticket; after `already_claimed`, which cannot lead back here, the code's own sentence.
      if (now === "setup-code") {
        showProblem({ sentence: claimedAlready ? errorSentences.already_claimed : words.setupCode.notKept, retry: false });
      }
      return;
    }

    sending.set(false);
    status.set("");
    if (outcome.kind === "error") {
      switch (outcome.code) {
        case "setup_code_wrong":
          // Only the server's "wrong" arms the check: after any other answer the code was not judged.
          lastWrong = reading;
          return refuseCode(errorSentences.setup_code_wrong);
        case "setup_code_malformed":
          return refuseCode(/u/i.test(prepared.code) ? words.setupCode.hasU : errorSentences.setup_code_malformed);
        case "setup_code_expired":
          return refuseCode(errorSentences.setup_code_expired);
      }
    }
    showProblem({ ...describeProblem(outcome), retry: retryHelps(outcome) });
  };

  const buttonLabel = () => {
    if (sending()) return words.setupCode.sending;
    return problem()?.retry === true ? words.problems.retry : words.setupCode.send;
  };

  return (
    <Screen title={title} line={line} testID="screen-setup-code">
      {/* Only with a note, so step 1 keeps its spacing without one. The line appears empty and
          takes its words a moment later (StatusLine), so a screen reader reads them. */}
      <If when={props.notice}>{(notice) => <StatusLine text={notice()} boxed testID="setup-code-notice" />}</If>
      <View class="w-full max-w-[560px]">
        <Card>
          <TextField
            label={words.setupCode.label}
            hint={words.setupCode.hint}
            error={fieldError()}
            value={typed()}
            onChange={(value) => typed.set(value)}
            onSubmit={() => void send()}
            onHandle={(handle) => (field = handle)}
            testID="setup-code"
            code
            readonly={sending()}
            autoComplete="off"
            autoCapitalize="characters"
            autoCorrect={false}
            returnKeyType="go"
          />
          <If when={problem()}>
            {(shown) => (
              <View class="rounded-(--radius-note) border border-danger-border bg-danger-surface p-4">
                <ProblemMessage sentence={shown().sentence} answer={shown().answer} alert={false} testID="setup-code-problem" />
              </View>
            )}
          </If>
          <View class="flex-row flex-wrap items-center gap-x-4 gap-y-2">
            <View onFocusIn={() => (buttonFocused = true)} onFocusOut={() => (buttonFocused = false)}>
              <PrimaryButton
                label={buttonLabel()}
                busy={sending()}
                hint={problem() === null ? undefined : plain(problem()!.sentence)}
                onPress={() => void send()}
                onRef={(node) => (button = node)}
                testID="send-code"
              />
            </View>
            <StatusLine text={status()} testID="setup-code-status" />
          </View>
        </Card>
      </View>
    </Screen>
  );
}
