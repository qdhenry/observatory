// What the app is built with: its two nsh.json files and its fonts.

import { describe, expect, test } from "nsh/test";
import { PASSKEY_FUNCTIONS } from "./api/passkeys";
import shipped from "./nsh.json";
import testing from "./testing/nsh.json";
import noHost from "./testing/no-host/nsh.json";
import theme from "./theme.json";
import { FAMILIES } from "./ui/fonts";

describe("nsh.json", () => {
  test("the app that ships reaches no host but the page's own, and may call only the page's four passkey functions", () => {
    // In a browser the page's own origin needs no grant, and the macOS app's standard menu (About,
    // Hide, Quit, Cmd+Q) is the host's: tried in a real window on 2026-11-29, it quits without
    // `"application": true`, which only the app's own calls to menus and quitting would need.
    // Since step F3 the app calls the page host script (app/web/host.js) by exact names, three then
    // and four since step F4, whose sign-in added `passkey.get`: no prefix, so no other name the
    // page might answer can be reached. An app with `capabilities`
    // may do only what it lists, so the grant changes nothing else.
    expect(shipped.capabilities).toEqual({ network: { hosts: [] }, host: [...PASSKEY_FUNCTIONS] });
    expect(PASSKEY_FUNCTIONS).toEqual(["passkey.supported", "passkey.create", "passkey.get", "passkey.cancel"]);
    expect(shipped.web).toEqual({ host: "./web/host.js" });
  });

  test("only the test entries reach observatory.test, and they are built as the app is", () => {
    // app/testing/nsh.json is the nsh.json of the entries in app/testing/, which only tests open.
    // In a browser they call the stand-in for the page host script, which touches no real
    // passkey; the entry in no-host/ has no page host at all. (A headless run gives every app the
    // page host of app/nsh.json instead: see testing/fakePasskeys.js.)
    expect(testing.capabilities).toEqual({ network: { hosts: ["observatory.test"] }, host: [...PASSKEY_FUNCTIONS] });
    expect(testing.web).toEqual({ host: "./fakePasskeys.js" });
    expect(noHost.capabilities).toEqual(testing.capabilities);
    expect("web" in noHost).toBe(false);
    for (const entry of [testing, noHost]) {
      expect(entry.appearance).toBe(shipped.appearance);
      expect(entry.nsh).toBe(shipped.nsh);
    }
    expect(testing.theme).toBe(`../${shipped.theme}`);
    expect(noHost.theme).toBe(`../../${shipped.theme}`);
  });

  test("the version of nsh is one exact version, which the gate checks before it runs nsh", () => {
    expect(shipped.nsh).toMatch(/^=\d+\.\d+\.\d+$/);
  });
});

describe("the main button's fills", () => {
  // WCAG 2.2 success criterion 1.4.3: 4.5:1 for the button's text on each fill it can have.
  const channels = (hex: string) => [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16));
  const linear = (value: number) => {
    const c = value / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  };
  const luminance = (rgb: number[]) => 0.2126 * linear(rgb[0]!) + 0.7152 * linear(rgb[1]!) + 0.0722 * linear(rgb[2]!);
  const contrast = (a: number[], b: number[]) => {
    const [high, low] = [luminance(a), luminance(b)].sort((x, y) => y - x);
    return (high! + 0.05) / (low! + 0.05);
  };
  /** `fill` at `alpha` over `under`, as `bg-primary/90` draws over the card. */
  const over = (fill: number[], under: number[], alpha: number) => fill.map((value, at) => Math.round(value * alpha + under[at]! * (1 - alpha)));

  for (const mode of ["light", "dark"] as const) {
    test(`in the ${mode} theme the text passes 4.5:1 at rest, hovered and pressed`, () => {
      const tokens = theme.cssVars[mode] as Record<string, string>;
      const text = channels(tokens["primary-foreground"]!);
      const fills: [string, number[]][] = [
        ["at rest (primary)", channels(tokens.primary!)],
        ["hovered (primary at 90% over the card)", over(channels(tokens.primary!), channels(tokens.card!), 0.9)],
        ["pressed (primary-pressed)", channels(tokens["primary-pressed"] ?? "#")],
      ];
      for (const [state, fill] of fills) expect([state, contrast(text, fill) >= 4.5]).toEqual([state, true]);
    });
  }
});

describe("fonts", () => {
  test("the theme names the families the font files hold, with a system font after each", () => {
    expect(FAMILIES).toEqual({ sans: "DM Sans", mono: "DM Mono" });
    expect(theme.cssVars.theme["font-sans"]).toBe(`${FAMILIES.sans}, sans-serif`);
    expect(theme.cssVars.theme["font-mono"]).toBe(`${FAMILIES.mono}, ui-monospace, monospace`);
  });
});
