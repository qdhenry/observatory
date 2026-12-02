// A line that says what is happening, for everyone, and that a screen reader reads by itself.
//
// It is a polite live region. A screen reader reads a change of a region that is already on
// screen, and not the words a region appears with, so the line appears empty and takes its words
// a moment later. Each later change is read too. An empty line takes no room: it is taken out of
// its parent's layout while it is empty, so that it does not get the gap that the parent puts
// between its children either. Until step F5 an empty line under a button made the card's lower
// edge stand 8 to 16 points further off than its upper edge.
//
// `boxed` shows the words as a note in a box: what a screen says about how the person came to it,
// as the sign-in does after a setup code was sent to an install that is claimed already, and step
// 1 does after step 2 sent the person back. A note's command, between backticks in wording.ts, is
// shown in the monospaced font (ui/Sentence.tsx). A note is as wide as a form's card at most
// (560 points), so that its lines stay short on a wide window and its edges stand in line with the
// card under it; until step F5 a note ran the width of the page, 176 characters to a line.

import { effect, signal, Text, View } from "nsh";
import { Sentence } from "./Sentence";

export function StatusLine(props: { readonly text: string; readonly testID?: string; readonly boxed?: boolean }) {
  const shown = signal("");
  effect(() => {
    const text = props.text;
    setTimeout(() => shown.set(text), 0);
  });
  return (
    <View
      accessibilityLiveRegion="polite"
      testID={props.testID}
      classList={{ absolute: shown() === "", "w-full max-w-[560px]": props.boxed === true }}
    >
      <If when={shown()}>
        {(text) =>
          props.boxed ? (
            <View class="rounded-(--radius-note) border border-primary bg-accent px-4 py-3">
              <Sentence text={text()} class="text-[15px] leading-normal text-foreground" />
            </View>
          ) : (
            <Text class="text-[15px] leading-normal text-subtle">{text()}</Text>
          )
        }
      </If>
    </View>
  );
}
