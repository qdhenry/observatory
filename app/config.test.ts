// What the app is built with: its two nsh.json files and its fonts.

import { describe, expect, test } from "nsh/test";
import shipped from "./nsh.json";
import testing from "./testing/nsh.json";
import theme from "./theme.json";
import { FAMILIES } from "./ui/fonts";

describe("nsh.json", () => {
  test("the app that ships reaches no host but the page's own, and asks for no other capability", () => {
    // In a browser the page's own origin needs no grant, and the macOS app's standard menu (About,
    // Hide, Quit, Cmd+Q) is the host's: tried in a real window on 2026-11-29, it quits without
    // `"application": true`, which only the app's own calls to menus and quitting would need.
    expect(shipped.capabilities).toEqual({ network: { hosts: [] } });
  });

  test("only the test entries reach observatory.test, and they are built as the app is", () => {
    // app/testing/nsh.json is the nsh.json of the entries in app/testing/, which only tests open.
    expect(testing.capabilities).toEqual({ network: { hosts: ["observatory.test"] } });
    expect(testing.appearance).toBe(shipped.appearance);
    expect(testing.nsh).toBe(shipped.nsh);
    expect(testing.theme).toBe(`../${shipped.theme}`);
  });

  test("the version of nsh is one exact version, which the gate checks before it runs nsh", () => {
    expect(shipped.nsh).toMatch(/^=\d+\.\d+\.\d+$/);
  });
});

describe("fonts", () => {
  test("the theme names the families the font files hold, with a system font after each", () => {
    expect(FAMILIES).toEqual({ sans: "DM Sans", mono: "DM Mono" });
    expect(theme.cssVars.theme["font-sans"]).toBe(`${FAMILIES.sans}, sans-serif`);
    expect(theme.cssVars.theme["font-mono"]).toBe(`${FAMILIES.mono}, ui-monospace, monospace`);
  });
});
