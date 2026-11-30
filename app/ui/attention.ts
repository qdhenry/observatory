// How a screen brings something to a person's attention: it moves the focus there, and makes
// sure a screen reader says it. A form (step F2 onwards) moves the focus to where the person acts
// next: an error of a field to the field (`TextField`, whose error it describes), any other
// problem to the button that tries again, with the sentence in a `ProblemMessage`.

import { announce, platform, setAccessibilityFocus, type ViewRef } from "nsh";

/**
 * Moves the keyboard focus, and a screen reader's, to `target` once the view is on screen.
 *
 * The keyboard focus moves only to a view that is a stop of Tab: an input, a button, or a view
 * with `focusable`. A heading takes it as `FocusHeading` does: it is a stop until it loses the
 * focus, as `tabindex="-1"` makes a heading on a web page. Then Tab goes on from there.
 */
export function moveFocusTo(target: () => ViewRef | undefined): void {
  setTimeout(() => {
    const node = target();
    if (node === undefined) return;
    node.focus();
    setAccessibilityFocus(node);
  }, 0);
}

/**
 * Has the screen reader say `sentence`. A view with `role="alert"` is read by itself on the web
 * and on macOS, so this speaks only on the other platforms, and a sentence is never read twice.
 */
export function sayToScreenReader(sentence: string): void {
  if (platform.os !== "web" && platform.os !== "macos") announce(sentence);
}
