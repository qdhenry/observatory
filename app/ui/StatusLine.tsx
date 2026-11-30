// A line that says what is happening, for everyone, and that a screen reader reads by itself.
//
// It is a polite live region. A screen reader reads a change of a region that is already on
// screen, and not the words a region appears with, so the line appears empty and takes its words
// a moment later. Each later change is read too. An empty line takes no room.
//
// `boxed` shows the words as a note in a box: what a screen says about how the person came to it,
// as the sign-in does after a setup code was sent to an install that is claimed already.

import { effect, signal, Text, View } from "nsh";

export function StatusLine(props: { readonly text: string; readonly testID?: string; readonly boxed?: boolean }) {
  const shown = signal("");
  effect(() => {
    const text = props.text;
    setTimeout(() => shown.set(text), 0);
  });
  return (
    <View accessibilityLiveRegion="polite" testID={props.testID}>
      <If when={shown()}>
        {(text) =>
          props.boxed ? (
            <View class="rounded-(--radius-note) border border-primary bg-accent px-4 py-3">
              <Text web={{ element: "p" }} class="text-[15px] leading-normal text-foreground">
                {text()}
              </Text>
            </View>
          ) : (
            <Text class="text-[15px] leading-normal text-subtle">{text()}</Text>
          )
        }
      </If>
    </View>
  );
}
