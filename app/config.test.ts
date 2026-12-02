// What the app is built with: its two nsh.json files and its fonts.

import { describe, expect, test } from "nsh/test";
import { PASSKEY_FUNCTIONS } from "./api/passkeys";
import icon from "./assets/icon.png";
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

describe("the theme's colours (step F5)", () => {
  // WCAG 2.2, which PRODUCT.md commits to: 4.5:1 for text against what is behind it (1.4.3), and
  // 3:1 for what bounds a control, for a focus ring and for a mark that tells something (1.4.11).
  // Each pair is one that a screen of setup draws. The lowest ratio of each list, which the last
  // test measures and pins: the lowest text pair is the main button's white on `primary`, 6.70 in
  // the light theme and 5.17 in the dark one; the lowest edge is a field's border, `input` on
  // `background`, 4.55 in the light theme, and a note's border, `primary` on `background`, 3.94 in
  // the dark one. A field's border in the dark theme, `input` on `card`, is 4.51.
  const channels = (hex: string) => [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16));
  const linear = (value: number) => {
    const c = value / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  };
  const luminance = (hex: string) => {
    const rgb = channels(hex);
    return 0.2126 * linear(rgb[0]!) + 0.7152 * linear(rgb[1]!) + 0.0722 * linear(rgb[2]!);
  };
  const contrast = (a: string, b: string) => {
    const [high, low] = [luminance(a), luminance(b)].sort((x, y) => y - x);
    return (high! + 0.05) / (low! + 0.05);
  };

  /** Text and what it stands on. */
  const TEXT: [string, string][] = [
    ["foreground", "background"],
    ["foreground", "card"],
    ["foreground", "accent"], // a boxed note
    ["foreground", "muted"], // step 2's note about the emergency account
    ["heading", "background"],
    ["heading", "card"],
    ["heading", "accent"], // a quiet button under the pointer
    ["subtle", "background"],
    ["subtle", "card"],
    ["danger-foreground", "danger-surface"],
    ["danger-foreground", "card"], // a field's error
    ["primary-foreground", "primary"],
    ["primary-foreground", "primary-pressed"],
  ];
  /** A control's boundary, a focus ring or a mark, and what it stands on. */
  const EDGES: [string, string][] = [
    ["input", "card"], // a field's border, a quiet button's, and the mark of a step that waits
    ["input", "background"],
    ["danger-border", "card"],
    ["danger-border", "danger-surface"],
    ["ring", "background"], // the ring stands 2 points off its control, on the page or the card
    ["ring", "card"],
    ["success", "card"], // the mark of a step that is done
    ["primary", "background"], // a note's border
  ];

  for (const mode of ["light", "dark"] as const) {
    test(`in the ${mode} theme every text passes 4.5:1, and every boundary, ring and mark 3:1`, () => {
      const tokens = theme.cssVars[mode] as Record<string, string>;
      for (const [over, under] of TEXT) {
        expect([over, under, contrast(tokens[over] ?? "#", tokens[under] ?? "#") >= 4.5]).toEqual([over, under, true]);
      }
      for (const [over, under] of EDGES) {
        expect([over, under, contrast(tokens[over] ?? "#", tokens[under] ?? "#") >= 3]).toEqual([over, under, true]);
      }
    });
  }

  test("the lowest text pair and the lowest edge of each theme are the ones the comment names, and above their limits", () => {
    const round = (value: number) => Math.round(value * 100) / 100;
    /** The pair of `pairs` with the lowest ratio in the theme `mode`: over, under, and the ratio. */
    const lowest = (mode: "light" | "dark", pairs: [string, string][]) => {
      const tokens = theme.cssVars[mode] as Record<string, string>;
      const measured = pairs.map(([over, under]): [string, string, number] => [over, under, contrast(tokens[over] ?? "#", tokens[under] ?? "#")]);
      const [over, under, ratio] = measured.reduce((least, pair) => (pair[2] < least[2] ? pair : least));
      return [over, under, round(ratio)];
    };
    expect(lowest("light", TEXT)).toEqual(["primary-foreground", "primary", 6.7]);
    expect(lowest("dark", TEXT)).toEqual(["primary-foreground", "primary", 5.17]);
    expect(lowest("light", EDGES)).toEqual(["input", "background", 4.55]);
    expect(lowest("dark", EDGES)).toEqual(["primary", "background", 3.94]);
    for (const mode of ["light", "dark"] as const) {
      expect(lowest(mode, TEXT)[2]).toBeGreaterThanOrEqual(4.5);
      expect(lowest(mode, EDGES)[2]).toBeGreaterThanOrEqual(3);
    }
    // A field's border in the dark theme, which stands on the card.
    expect(round(contrast(theme.cssVars.dark.input, theme.cssVars.dark.card))).toBe(4.51);
  });
});

describe("the page's icon (step F5)", () => {
  test("the browser app names its icon, a square PNG of 1024 pixels, and the other platforms name none", () => {
    // `nsh package --target web` resizes it to 32, 180, 192 and 512 pixels and names the first in
    // the page as its icon, so a browser asks for no /favicon.ico (which answered 404 until step
    // F5). Only `web` is set: the macOS app keeps the system's icon until Observatory has a logo
    // (PRODUCT.md). The PNG is this project's own drawing, made by app/assets/icon.py.
    expect((shipped as { icon?: unknown }).icon).toEqual({ web: "assets/icon.png" });
    expect(icon.size).toEqual({ width: 1024, height: 1024 });
    expect("icon" in testing).toBe(false);
    expect("icon" in noHost).toBe(false);
  });
});

describe("fonts", () => {
  test("the theme names the families the font files hold, with a system font after each", () => {
    expect(FAMILIES).toEqual({ sans: "DM Sans", mono: "DM Mono" });
    expect(theme.cssVars.theme["font-sans"]).toBe(`${FAMILIES.sans}, sans-serif`);
    expect(theme.cssVars.theme["font-mono"]).toBe(`${FAMILIES.mono}, ui-monospace, monospace`);
  });
});
