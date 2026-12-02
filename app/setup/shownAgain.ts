// The signal that the page is shown again, which the app and the reset both act on: the app asks
// the server where setup stands (SetupApp.tsx), and the reset checks its code again before its
// button may make a passkey (ResetScreen.tsx, resetFlow.ts). What a page held while it was away
// may no longer be true: another tab, or another person, went on meanwhile.

import { effect, lifecycle, untracked, wakeCount } from "nsh";

/**
 * Calls `again` when the page is shown again after it was hidden (a tab in the background, a page
 * the browser kept in its back and forward cache), and after the computer woke from sleep. It
 * lasts as long as the screen that called it.
 */
export function onShownAgain(again: () => void): void {
  let hidden = untracked(lifecycle) === "background";
  effect(() => {
    const now = lifecycle();
    if (now === "background") {
      hidden = true;
    } else if (hidden) {
      hidden = false;
      untracked(again);
    }
  });
  let wakes = untracked(wakeCount);
  effect(() => {
    const now = wakeCount();
    if (now !== wakes) {
      wakes = now;
      untracked(again);
    }
  });
}
