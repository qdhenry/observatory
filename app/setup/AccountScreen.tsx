// Step 2 of setup: the first org admin's account (step F3 of wiki/plans/install-and-claim.md).
//
// The screen follows step 2 of screen 18 of the prototype (docs/prototype/Setup.dc.html): the
// heading, one line, the fields, one button, "Create a passkey", the line beside it, and the boxed
// note about the emergency account. The prototype has two fields side by side; the company's name
// came into the spec on 2026-11-28, and an error stands above its field, so the three fields stand
// one under the other, as wide as step 1's.
//
// What the screen does is in accountFlow.ts: when the passkey's options are fetched and held, the
// press, which calls the page host script with nothing awaited before it, and every answer. This
// file draws it, and moves the focus where the flow says.
//
// Where the focus goes, and how a screen reader learns of it, as at step 1:
//
// | What happened                                     | Shown                         | The focus      |
// |---------------------------------------------------|-------------------------------|----------------|
// | A press with a field empty or not yet an email    | Each such field's error       | The first one  |
// | The server refused a field                        | Its error, above it           | That field     |
// | Any other problem: of the server, the network, the browser, the passkey | A problem under the fields; Try again where it can help | The button, whose hint it is |
// | The prompt was closed or ran out of time          | The line beside the button    | Stays          |
// | The account was made                              | The page the server names     | Its heading    |
// | The setup code's proof is gone or ends too soon   | Step 1, with a note           | Its heading    |
// | The install is claimed                            | The sign-in, with a note      | Its heading    |
//
// Where the focus is already, the sentence is announced instead, so each is read once. What the
// app learns while the person types is shown at once and told at the next press (accountFlow.ts).
//
// The button is never disabled, so a keyboard always reaches it, and a press always says what it
// does: it makes the passkey, says what a field needs, or says that the passkey is being got ready
// and then that it can be made. While the browser makes the passkey and the server creates the
// account, the fields are read-only, the button is busy, and another press does nothing.
//
// What was typed goes to the server in the body of the request for options, and nowhere else: not
// to the page's address, its storage or a log. The fields are emptied before the screen goes; when
// step 1 has to come first again, the app keeps them in the page's memory for 15 minutes
// (SetupApp.tsx). The passkey goes in the body of the claim, and is kept nowhere.

import { announce, cleanup, Text, View, type ViewRef } from "nsh";
import { createAccount, LONGEST, requestOptions, type Draft, type FieldName } from "../api/account";
import type { Client } from "../api/client";
import { pagePasskeys, type Passkeys } from "../api/passkeys";
import { words } from "../wording";
import { moveFocusTo } from "../ui/attention";
import { PrimaryButton } from "../ui/Button";
import { ProblemMessage } from "../ui/ProblemMessage";
import { plain, Sentence } from "../ui/Sentence";
import { StatusLine } from "../ui/StatusLine";
import { TextField, type FieldHandle } from "../ui/TextField";
import { createAccountFlow, type Leaving, type Phase } from "./accountFlow";
import { Card, Screen } from "./Screen";

export interface AccountScreenProps {
  readonly client: Client;
  /** The page's passkeys; the app's own unless a test gives others. */
  readonly passkeys?: Passkeys;
  /** What the person typed before step 1 had to come first again, if the app still keeps it. */
  readonly initial: Draft | null;
  /** The account was made: the app asks the server where setup stands, and goes there. */
  readonly onCreated: () => Promise<string | null>;
  /** The claim ticket or its code is gone, or ends too soon: step 1 again, with what was typed. */
  readonly onSentBack: (reason: Extract<Leaving, { to: "setup-code" }>["reason"], draft: Draft) => void;
  /** The install is claimed: the app asks where setup stands, and lands on the sign-in. */
  readonly onClaimed: (reason: Extract<Leaving, { to: "sign-in" }>["reason"]) => Promise<string | null>;
  /** The screen goes, with what was typed in it: empty once the account is made. */
  readonly onGone: (draft: Draft) => void;
  /**
   * The form entered a phase. While the browser makes the passkey or the server creates the
   * account, the app must not take the screen away: its going closes the prompt and ends the claim.
   */
  readonly onPhase?: (phase: Phase) => void;
}

/** How each field asks the device's keyboard and autofill for help. */
const FIELD = {
  name: {
    label: words.account.nameLabel,
    hint: undefined,
    maxLength: LONGEST.name,
    keyboardType: "default",
    autoComplete: "name",
    autoCapitalize: "words",
    returnKeyType: "next",
  },
  email: {
    label: words.account.emailLabel,
    hint: words.account.emailHint,
    maxLength: LONGEST.email,
    keyboardType: "email-address",
    autoComplete: "email",
    autoCapitalize: "none",
    returnKeyType: "next",
  },
  organisation: {
    label: words.account.organisationLabel,
    hint: undefined,
    maxLength: LONGEST.organisation,
    keyboardType: "default",
    autoComplete: "organization",
    autoCapitalize: "words",
    returnKeyType: "go",
  },
} as const;

export function AccountScreen(props: AccountScreenProps) {
  const { title, line } = words.screens.account;
  const handles: Partial<Record<FieldName, FieldHandle>> = {};
  let button: ViewRef | undefined;
  let buttonFocused = false;
  // NSH keeps the last announced sentence in a live region of the page: it is emptied once it no longer holds.
  let announced = false;
  const forgetAnnounced = () => {
    if (announced) announce("");
    announced = false;
  };

  /** Reads `sentence` once: by moving the focus to what it describes, or, where the focus is already, by announcing it. */
  const tell = (target: FieldName | "button", sentence: string) => {
    const there = target === "button" ? buttonFocused : (handles[target]?.hasFocus() ?? false);
    if (there) {
      announce(plain(sentence));
      announced = true;
    }
    if (target === "button") moveFocusTo(() => button);
    else handles[target]?.focusAndSelect();
  };

  const flow = createAccountFlow({
    requestOptions: (draft, signal) => requestOptions(props.client, draft, { signal }),
    createAccount: (credential, signal) => createAccount(props.client, credential, { signal }),
    passkeys: props.passkeys ?? pagePasskeys,
    initial: props.initial,
    onPhase: (phase) => props.onPhase?.(phase),
    tell,
    leave: (leaving) => {
      switch (leaving.to) {
        // Still here after the ask: the server says the install is claimed, yet that this browser holds a ticket.
        case "created":
          void props.onCreated().then((now) => {
            if (now === "account") flow.stuck("claimed_by_you");
          });
          return;
        case "setup-code":
          return props.onSentBack(leaving.reason, leaving.draft);
        case "sign-in":
          void props.onClaimed(leaving.reason).then((now) => {
            if (now === "account") flow.stuck(leaving.reason);
          });
          return;
      }
    },
  });

  cleanup(() => {
    props.onGone(flow.dispose());
    forgetAnnounced();
  });

  const press = () => {
    forgetAnnounced();
    flow.press();
  };

  const field = (name: FieldName, next: FieldName | null) => {
    const given = FIELD[name];
    return (
      <TextField
        label={given.label}
        hint={given.hint}
        error={flow.errors()[name]}
        value={flow.fields()[name]}
        onChange={(value) => flow.change(name, value)}
        onBlur={() => flow.settle()}
        onSubmit={() => (next === null ? press() : handles[next]?.focus())}
        onHandle={(handle) => (handles[name] = handle)}
        testID={`account-${name}`}
        readonly={flow.phase() !== "editing"}
        maxLength={given.maxLength}
        keyboardType={given.keyboardType}
        autoComplete={given.autoComplete}
        autoCapitalize={given.autoCapitalize}
        autoCorrect={false}
        returnKeyType={given.returnKeyType}
      />
    );
  };

  const buttonLabel = () => {
    const phase = flow.phase();
    if (phase === "prompt") return words.account.waiting;
    if (phase === "creating" || phase === "done") return words.account.creating;
    return flow.problem()?.retry === true ? words.problems.retry : words.account.send;
  };

  return (
    <Screen title={title} line={line} testID="screen-account">
      <View class="w-full max-w-[560px]">
        <Card>
          <Text web={{ element: "p" }} testID="account-all-needed" class="text-[15px] leading-normal text-subtle">
            {words.account.allNeeded}
          </Text>
          {field("name", "email")}
          {field("email", "organisation")}
          {field("organisation", null)}
          <If when={flow.problem()}>
            {(shown) => (
              <View class="rounded-(--radius-note) border border-danger-border bg-danger-surface p-4">
                <ProblemMessage sentence={shown().sentence} answer={shown().answer} alert={false} testID="account-problem" />
              </View>
            )}
          </If>
          <View class="gap-2 border-t border-border pt-4">
            <View class="flex-row flex-wrap items-center gap-x-4 gap-y-2">
              <View onFocusIn={() => (buttonFocused = true)} onFocusOut={() => (buttonFocused = false)}>
                <PrimaryButton
                  label={buttonLabel()}
                  busy={flow.phase() !== "editing" || flow.waiting()}
                  hint={flow.problem() === null ? undefined : plain(flow.problem()!.sentence)}
                  onPress={press}
                  onRef={(node) => (button = node)}
                  testID="create-passkey"
                />
              </View>
              <Text class="min-w-0 shrink text-sm leading-normal text-subtle">{words.account.passkeyNote}</Text>
            </View>
            <StatusLine text={flow.status()} testID="account-status" />
          </View>
          <View class="rounded-(--radius-note) bg-muted px-4 py-3">
            <Sentence text={words.account.emergencyNote} class="text-sm leading-normal text-foreground" />
          </View>
        </Card>
      </View>
    </Screen>
  );
}
