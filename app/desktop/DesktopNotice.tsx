// The macOS app in phase 2. It cannot sign in yet (Apple ties an app's passkeys to addresses fixed
// when the app is built: spec decision O20), so it shows one notice that points to the browser.
//
// The notice is a screen as setup's are (step F5): the shell's bar with the theme toggle, a
// heading that takes the focus, one line under it, and a card. The app does not know the server's
// address in this phase, so the card shows none: it says where a person finds it. The app asks
// the server nothing.

import { Text, View } from "nsh";
import { Card, Screen } from "../setup/Screen";
import { SetupShell } from "../setup/SetupShell";
import { words } from "../wording";

export function DesktopNotice() {
  return (
    <SetupShell organisation={null}>
      <Screen title={words.desktop.title} line={words.desktop.line} testID="screen-desktop">
        <View class="w-full max-w-[560px]">
          <Card>
            <Text web={{ element: "p" }} testID="desktop-open" class="text-[15px] leading-normal text-foreground">
              {words.desktop.open}
            </Text>
            <Text web={{ element: "p" }} testID="desktop-where" class="text-[15px] leading-normal text-subtle">
              {words.desktop.where}
            </Text>
          </Card>
        </View>
      </Screen>
    </SetupShell>
  );
}
