// A test entry for where the focus goes when a screen appears. Nothing in App.tsx imports it.
//
// A button stands before the screens, as the theme toggle stands before them in the bar, and each
// screen has a button after its heading. So Tab from the heading reaches the screen's button,
// and Tab from nowhere (the focus lost) reaches the one before. "Next screen" swaps the first
// screen for a second one; "Pressed: …" says which button a key pressed last.

import { mount, signal, Text, View } from "nsh";
import { SecondaryButton } from "../ui/Button";
import { Screen } from "../setup/Screen";

function ScreenProbe() {
  const pressed = signal("nothing");
  const second = signal(false);
  return (
    <View class="flex-1 gap-4 p-4">
      <SecondaryButton label="Before the screen" onPress={() => pressed.set("before")} />
      <If
        when={second()}
        else={
          <Screen title="The first screen" testID="screen-first">
            <SecondaryButton label="Next screen" onPress={() => second.set(true)} />
          </Screen>
        }
      >
        <Screen title="The second screen" testID="screen-second">
          <SecondaryButton label="After the second heading" onPress={() => pressed.set("after the second heading")} />
        </Screen>
      </If>
      <Text testID="pressed">{`Pressed: ${pressed()}`}</Text>
    </View>
  );
}

mount(ScreenProbe);
