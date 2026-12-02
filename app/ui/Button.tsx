// The app's two kinds of button. Each is at least 44 points high and wide, takes the keyboard
// focus with a visible ring, and says what it does in its own text.

import { Text, type ViewRef } from "nsh";
import { Button, Toggle } from "nsh/base";

const SHAPE =
  "min-h-11 min-w-11 flex-row items-center justify-center rounded-(--radius) px-5 " +
  "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring";

const QUIET = "border border-input bg-card hover:bg-accent active:bg-accent";

interface ButtonProps {
  readonly label: string;
  readonly onPress: () => void;
  readonly testID?: string;
  /**
   * Its action runs: screen readers say it is busy. It still takes presses and keeps the focus,
   * so the press handler ignores a press while busy.
   */
  readonly busy?: boolean;
  /** More classes, for the button's place in its layout. */
  readonly class?: string;
  /** Receives the button's node, for a screen that moves the focus to it. */
  readonly onRef?: (node: ViewRef) => void;
  /**
   * What a screen reader reads after the button's name. A form gives it the problem the button
   * answers, so that the focus coming to the button reads the problem too.
   */
  readonly hint?: string;
}

/**
 * The one main action of a screen. Pressed, it takes `primary-pressed`, a darker fill of its own:
 * `primary` at 80% over the card was 4.44:1 against its white text in the light theme, under the
 * 4.5:1 that WCAG 2.2 asks (1.4.3); config.test.ts measures each fill in both themes.
 */
export function PrimaryButton(props: ButtonProps) {
  return (
    <Button
      ref={props.onRef}
      onPress={props.onPress}
      busy={props.busy ?? false}
      accessibilityHint={props.hint ?? null}
      testID={props.testID}
      class={`${SHAPE} bg-primary hover:bg-primary/90 active:bg-primary-pressed ${props.class ?? ""}`}
    >
      <Text class="text-[15px] font-semibold text-primary-foreground">{props.label}</Text>
    </Button>
  );
}

/** Any other action. */
export function SecondaryButton(props: ButtonProps) {
  return (
    <Button
      ref={props.onRef}
      onPress={props.onPress}
      busy={props.busy ?? false}
      accessibilityHint={props.hint ?? null}
      testID={props.testID}
      class={`${SHAPE} ${QUIET} ${props.class ?? ""}`}
    >
      <Text class="text-sm font-semibold text-heading">{props.label}</Text>
    </Button>
  );
}

/** A button that stays on or off. Screen readers say it is a toggle button, and whether it is on. */
export function ToggleButton(props: {
  readonly label: string;
  readonly pressed: boolean;
  readonly onChange: () => void;
  readonly testID?: string;
}) {
  return (
    <Toggle
      pressed={props.pressed}
      onChange={props.onChange}
      testID={props.testID}
      class={`group ${SHAPE} ${QUIET} aria-pressed:border-primary aria-pressed:bg-primary`}
    >
      <Text class="text-sm font-semibold text-heading group-aria-pressed:text-primary-foreground">{props.label}</Text>
    </Toggle>
  );
}
