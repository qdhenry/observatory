// A labelled text field: its label above it, the error when there is one, a hint, and the field.
// Steps F2 to F4 build their forms from it: step 1 has one field, step 2 three.
//
// For a screen reader the field's name is its label, and its description is the error and then
// the hint, which it reads after the name (`accessibilityDescribedBy`, ARIA's `aria-describedby`
// on the web): the error first, because it matters most. An error also marks the field as
// invalid (ARIA's `aria-invalid`). The error is told in words, in bold; the red border only adds
// colour, and tells nothing that the words do not. The error stands above the field, so it is not
// hidden behind a phone's keyboard or an autofill list.
//
// A click on the label does not put the focus in the field, as an HTML `<label>` would: NSH 0.7.2
// has no way to tie a label to an input, and a label that took the press itself would be drawn
// on the web as a button named like the field (NSH gives every view that takes presses
// `role="button"`, whatever its `role`). NSH has no `name` or `id` for an input and no "required"
// state either: a form says in words which field may stay empty.
//
// The field says nothing by itself when its error appears: the screen decides where the focus
// goes, and announces the error when the focus is in the field already (see `FieldHandle`).

import {
  platform,
  setAccessibilityFocus,
  signal,
  Text,
  View,
  type AutoCapitalize,
  type AutoComplete,
  type InputRef,
  type KeyboardType,
  type ReturnKeyType,
  type ViewRef,
} from "nsh";
import { Input } from "nsh/base";
import { Sentence } from "./Sentence";

/** What a screen can do with its field. */
export interface FieldHandle {
  /**
   * Moves the keyboard focus, and a screen reader's, into the field once the views of this turn
   * are on screen, and selects its text: what is typed or pasted next takes its place, and an
   * arrow key keeps it for a change of one letter. A screen reader that comes to the field reads
   * its name, that it is invalid, and its error.
   */
  focusAndSelect(): void;
  /**
   * Moves the keyboard focus into the field, its caret at the end, and selects nothing: what a
   * person does when the return key takes them on to the next field of a form (step 2).
   */
  focus(): void;
  /** Whether the field has the keyboard focus now. */
  hasFocus(): boolean;
}

interface TextFieldProps {
  readonly label: string;
  readonly hint?: string;
  /** What is wrong with what the field holds, or `null`. A command in it stands between backticks. */
  readonly error: string | null;
  readonly value: string;
  readonly onChange: (value: string) => void;
  /** The return key: the field keeps the focus. */
  readonly onSubmit: () => void;
  /** The field lost the keyboard focus. */
  readonly onBlur?: () => void;
  /** Receives what a screen can do with the field. */
  readonly onHandle?: (handle: FieldHandle) => void;
  readonly testID: string;
  /** The field holds a code: in the monospaced font, larger and spaced, so that each letter is easy to tell apart. */
  readonly code?: boolean;
  /** With `code`: the code is longer than a setup code, as a recovery code's 19 characters are, and the field is wider for it. */
  readonly long?: boolean;
  /** The text can be read and selected but not changed, as while what it holds is being sent. */
  readonly readonly?: boolean;
  /** The text is hidden, as a password's. */
  readonly masked?: boolean;
  /** The most characters it takes; a longer paste is cut. Leave it out where a cut would hide a mistake. */
  readonly maxLength?: number;
  readonly keyboardType?: KeyboardType;
  readonly autoComplete?: AutoComplete;
  readonly autoCapitalize?: AutoCapitalize;
  readonly autoCorrect?: boolean;
  readonly returnKeyType?: ReturnKeyType;
}

export function TextField(props: TextFieldProps) {
  const description = signal<ViewRef | null>(null);
  let input: InputRef | undefined;
  let focused = false;
  const invalid = () => props.error !== null;
  // A browser's email field has no selection: `setSelectionRange` throws for `<input type="email">`
  // (HTML), which NSH 0.7.2 draws for `keyboardType="email-address"`, and NSH's page stops for good
  // on that throw ("RefCell already borrowed"). Found in step F5, in Chrome: the return key in
  // step 2's first field, and an email that the server refused, each ended the page. So an email
  // field in a browser takes the focus and no selection; the browser puts the caret at its end.
  const selects = () => !(platform.os === "web" && props.keyboardType === "email-address");

  props.onHandle?.({
    focusAndSelect: () => {
      setTimeout(() => {
        if (input === undefined) return;
        input.focus();
        setAccessibilityFocus(input);
        if (selects()) input.setSelection(0, props.value.length);
      }, 0);
    },
    focus: () => {
      setTimeout(() => {
        if (input === undefined) return;
        input.focus();
        if (selects()) input.setSelection(props.value.length, props.value.length);
      }, 0);
    },
    hasFocus: () => focused,
  });

  return (
    <View class="gap-2">
      <Text testID={`${props.testID}-label`} class="text-sm font-semibold text-heading">
        {props.label}
      </Text>
      <View ref={(node: ViewRef) => description.set(node)} testID={`${props.testID}-description`} class="gap-2">
        <If when={props.error}>
          {(error) => (
            <Sentence
              text={error()}
              testID={`${props.testID}-error`}
              class="text-[15px] leading-normal font-semibold text-danger-foreground"
            />
          )}
        </If>
        <If when={props.hint}>
          {(hint) => <Text class="text-sm leading-normal text-subtle">{hint()}</Text>}
        </If>
      </View>
      <Input
        ref={(node: InputRef) => (input = node)}
        testID={props.testID}
        value={props.value}
        onChange={({ value }) => props.onChange(value)}
        onSubmit={() => props.onSubmit()}
        submitBehavior="submit"
        onFocus={() => (focused = true)}
        onBlur={() => {
          focused = false;
          props.onBlur?.();
        }}
        readonly={props.readonly ?? false}
        masked={props.masked ?? false}
        maxLength={props.maxLength}
        keyboardType={props.keyboardType}
        accessibilityLabel={props.label}
        accessibilityDescribedBy={description()}
        accessibilityState={{ invalid: invalid() }}
        autoComplete={props.autoComplete}
        autoCapitalize={props.autoCapitalize}
        autoCorrect={props.autoCorrect}
        returnKeyType={props.returnKeyType}
        class={
          "min-h-11 w-full rounded-(--radius) border-2 bg-card px-3.5 text-heading " +
          "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring " +
          (!props.code
            ? "text-[15px]"
            : props.long
              ? "min-h-[52px] max-w-[340px] font-mono text-[18px] tracking-[0.04em]"
              : "min-h-[52px] max-w-[300px] font-mono text-[20px] tracking-[0.08em]")
        }
        classList={{ "border-input": !invalid(), "border-danger-border": invalid() }}
      />
    </View>
  );
}
