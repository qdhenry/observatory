// Light or dark. The app starts light (PRODUCT.md: "Light theme by default, with a dark theme",
// and `appearance` in nsh.json). A person can switch, and the choice is kept on this device.

import { colorScheme, setColorScheme, Storage } from "nsh";

const KEY = "appearance";

/** Shows the appearance kept on this device, if a person chose one before. */
export function restoreAppearance(): void {
  Storage.getItem(KEY)
    .then((kept) => {
      if (kept === "light" || kept === "dark") setColorScheme(kept);
    })
    .catch(() => {
      // Nothing kept, or the browser keeps no data for the site: the app stays light.
    });
}

export const isDark = () => colorScheme() === "dark";

/** Switches between light and dark, and keeps the choice on this device. */
export function toggleAppearance(): void {
  const next = isDark() ? "light" : "dark";
  setColorScheme(next);
  Storage.setItem(KEY, next).catch(() => {
    // The browser refused to keep it: the choice holds until the page is closed.
  });
}
