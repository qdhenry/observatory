// The app's two kinds of button. Each is at least 44 points high and wide, takes the keyboard
// focus with a visible ring, and says what it does in its own text.

import { Text } from "nsh";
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
}

/** The one main action of a screen. */
export function PrimaryButton(props: ButtonProps) {
  return (
    <Button
      onPress={props.onPress}
      testID={props.testID}
      class={`${SHAPE} bg-primary hover:bg-primary/90 active:bg-primary/80 ${props.class ?? ""}`}
    >
      <Text class="text-[15px] font-semibold text-primary-foreground">{props.label}</Text>
    </Button>
  );
}

/** Any other action. */
export function SecondaryButton(props: ButtonProps) {
  return (
    <Button
      onPress={props.onPress}
      busy={props.busy ?? false}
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
