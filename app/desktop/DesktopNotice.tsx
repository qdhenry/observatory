// The macOS app in phase 2. It cannot sign in yet (Apple ties an app's passkeys to addresses fixed
// when the app is built: spec decision O20), so it shows one notice that points to the browser.
//
// This is the seam step F5 builds on: the plan gives F5 "the desktop notice that points to the
// browser", with its screenshots. F1 only makes sure the desktop app opens here and not on setup.

import { Text, View } from "nsh";
import { words } from "../wording";

export function DesktopNotice() {
  return (
    <View testID="screen-desktop" class="flex-1 items-center justify-center bg-background p-10">
      <View class="max-w-[560px] gap-3">
        <Text role="header" accessibilityLevel={1} class="text-[26px] leading-[1.15] font-extrabold text-heading">
          {words.desktop.title}
        </Text>
        <Text class="text-[15px] leading-normal text-subtle">{words.desktop.line}</Text>
      </View>
    </View>
  );
}
