// Where the keyboard focus is, for the app's tests, headless and in a browser (`--target web`).
//
// nsh/test 0.7.2 does not say which view has the focus, so a test asks as a person would find
// out: it types a key and looks where it went.

import type { App } from "nsh/test";

/**
 * Whether the keyboard focus is in the input `id`: a key typed now goes into it. The input holds
 * the same text afterwards.
 *
 * A field that took the focus for its error has its text selected (`FieldHandle.focusAndSelect`),
 * and a real browser keeps that selection, so a letter typed there takes the place of the whole
 * text: what a person wants who types the field anew, and not what a look at the focus may do.
 * (Until 2026-12-02 this typed the letter at once. In a browser that emptied the field, and the
 * test's next lines saw an empty field and a second request.) So the right arrow comes first, as
 * a person presses it to keep the text and change its end: the selection goes and the caret
 * stands at the text's end. Headless an input has no selection, and its caret is at the end
 * already. Then one letter goes in at the end, and Backspace takes it out again.
 */
export async function focusIsIn(app: App, id: string): Promise<boolean> {
  const before = app.value(`id:${id}`) ?? "";
  await app.keyboard.press("ArrowRight");
  await app.keyboard.press("x");
  const after = app.value(`id:${id}`) ?? "";
  if (after === before) return false;
  if (after !== `${before}x`) throw new Error(`a key typed into ${id} gave "${after}", not "${before}x": the caret was not at the text's end`);
  await app.keyboard.press("Backspace");
  return true;
}
