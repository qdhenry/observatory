// A line that says what is happening, for everyone, and that a screen reader reads by itself.
//
// It is a polite live region. A screen reader reads a change of a region that is already on
// screen, and not the words a region appears with, so the line appears empty and takes its words
// a moment later. Each later change is read too. An empty line takes no room.

import { effect, signal, Text, View } from "nsh";

export function StatusLine(props: { readonly text: string; readonly testID?: string }) {
  const shown = signal("");
  effect(() => {
    const text = props.text;
    setTimeout(() => shown.set(text), 0);
  });
  return (
    <View accessibilityLiveRegion="polite" testID={props.testID}>
      <If when={shown()}>
        {(text) => <Text class="text-[15px] leading-normal text-subtle">{text()}</Text>}
      </If>
    </View>
  );
}
