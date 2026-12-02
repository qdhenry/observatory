// What the forms that use a passkey share (accountFlow.ts, signInFlow.ts, resetFlow.ts): how long
// options a form holds may still be used, the limit of the browser's prompt, and whether a
// sentence names the Try again button.
//
// A browser makes or uses a passkey only in answer to the person's own press, so a form holds the
// server's options before the press (wiki/questions/nsh-passkey-user-activation.md). Options work
// for `expires_in_seconds`, and give the browser's prompt 300 of them. A form uses options only
// while more than those 300 are left (`NEW_OPTIONS_BEFORE_SECONDS`): used later, they could run
// out while the person is in the prompt.

import { NEW_OPTIONS_BEFORE_SECONDS } from "../api/account";
import { words } from "../wording";

/** The clocks a form counts on, in milliseconds; tests give their own. */
export interface Clock {
  readonly wall: () => number;
  readonly mono: () => number;
}

/** The page's own clocks. */
export const pageClock: Clock = { wall: () => Date.now(), mono: () => performance.now() };

/** When options came, and how long they work. */
export interface Timed {
  readonly seconds: number;
  readonly wall: number;
  readonly mono: number;
}

/**
 * How many milliseconds are left of what came with `seconds`, counted on both the wall clock and
 * the page's monotonic clock, whichever has run further: one stops while a computer sleeps, the
 * other can jump.
 */
export function remainingMs(timed: Timed, clock: Clock): number {
  return timed.seconds * 1000 - Math.max(clock.wall() - timed.wall, clock.mono() - timed.mono);
}

/** Whether more than the 300 seconds of the browser's prompt are left: only then may options be used. */
export function isFresh(timed: Timed, clock: Clock): boolean {
  return remainingMs(timed, clock) > NEW_OPTIONS_BEFORE_SECONDS * 1000;
}

/** How many milliseconds until `timed` is no longer fresh, and one more. */
export function freshForMs(timed: Timed, clock: Clock): number {
  return Math.max(0, remainingMs(timed, clock) - NEW_OPTIONS_BEFORE_SECONDS * 1000) + 1;
}

/**
 * How long a form waits for the browser's answer to a passkey: 30 seconds past the 300 that the
 * options give the browser's prompt (`NEW_OPTIONS_BEFORE_SECONDS`). A browser that keeps its own
 * limit has answered by then. The page itself waits without a limit (app/api/passkeys.ts), so a
 * browser that never answers would leave a button at "Waiting…" for good.
 */
export const PROMPT_LIMIT_MS = 330_000;

/** What a form gets when the browser's prompt gave no answer within the limit. */
export const SILENT = { kind: "silent" } as const;

/** The limit of one prompt at a time: `silence` resolves once `ms` have passed, unless `stop` came first. */
export function promptLimit(ms: number): { readonly silence: () => Promise<typeof SILENT>; readonly stop: () => void } {
  let timer: ReturnType<typeof setTimeout> | null = null;
  const stop = () => {
    if (timer !== null) clearTimeout(timer);
    timer = null;
  };
  const silence = () =>
    new Promise<typeof SILENT>((resolve) => {
      stop();
      timer = setTimeout(() => {
        timer = null;
        resolve(SILENT);
      }, ms);
    });
  return { silence, stop };
}

const PRESS_RETRY = new RegExp(`\\b[Pp]ress ${words.problems.retry}\\b`);

/**
 * Whether a sentence says to press Try again. A form's button reads "Try again" under such a
 * sentence and under no other, so the two cannot disagree; wording.test.ts holds which sentences
 * say so.
 */
export function namesRetry(sentence: string): boolean {
  return PRESS_RETRY.test(sentence);
}
