// The frame of every setup screen: the bar at the top and the scrolling page below it, as screen
// 18 of the prototype lays them out (docs/prototype/Setup.dc.html).
//
// The prototype's list of setup's steps under the bar is not shown yet. The server reports no
// list and no state of a step: it knows two steps, and says only whether the install is claimed
// and whether this browser holds a ticket. A list would show eight steps that no server of this
// phase can do, as if they came next, and could mark step 1 done only by guessing, because the
// server records it done at the claim, in step 2. Each screen's line says where it stands instead
// ("Step 1 of 10.", from the app's one list of steps). The list comes with a server that reports
// each step's state.

import { Scroll, Text, View, type JSX } from "nsh";
import { Head } from "nsh/web";
import { words } from "../wording";
import { ToggleButton } from "../ui/Button";
import { isDark, toggleAppearance } from "../ui/appearance";

interface SetupShellProps {
  /** The company's name, for a browser that is signed in only; for every other the bar names Observatory. */
  readonly organisation: string | null;
  readonly children: JSX.Element;
}

export function SetupShell(props: SetupShellProps) {
  return (
    <View class="flex-1 bg-background pt-[env(safe-area-inset-top)] pr-[env(safe-area-inset-right)] pb-[env(safe-area-inset-bottom)] pl-[env(safe-area-inset-left)]">
      <Head title={words.product} lang="en" meta={[{ name: "robots", content: "noindex" }]} />
      <View web={{ element: "header" }} class="border-b border-border bg-card">
        <View class="min-h-16 w-full max-w-[1280px] flex-row items-center justify-between gap-4 self-center px-10 py-2.5 max-md:px-4">
          {/* The company's name can be 200 characters, one word among them: it wraps inside this
              column, which takes the room the toggle leaves. Side by side from 768 points wide. */}
          <View testID="brand" class="min-w-0 flex-1 shrink gap-0.5 md:flex-row md:items-baseline md:gap-3">
            <Text class="shrink-0 text-lg font-bold tracking-[-0.02em] text-heading">{words.product}</Text>
            <Text testID="setting-up" class="min-w-0 shrink text-sm text-subtle">
              {words.shell.settingUp(props.organisation)}
            </Text>
          </View>
          <View class="shrink-0">
            <ToggleButton label={words.shell.darkTheme} pressed={isDark()} onChange={toggleAppearance} testID="theme" />
          </View>
        </View>
      </View>
      <Scroll class="flex-1">
        <View
          web={{ element: "main" }}
          class="w-full max-w-[1280px] gap-6 self-center px-10 pt-7 pb-14 max-md:px-4 max-md:pt-5 max-md:pb-8"
        >
          {props.children}
        </View>
      </Scroll>
    </View>
  );
}
