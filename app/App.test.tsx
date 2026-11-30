// The entry: the browser gets setup, the desktop app the notice of phase 2.

import { expect, open, test } from "nsh/test";
import { HEADLESS_ONLY, openHeadless } from "./testing/headless";
import { words } from "./wording";

test("the macOS app shows the notice that points to the browser, and asks the server nothing", async () => {
  const app = await openHeadless(
    open("./App.tsx", { platform: "macos", modules: HEADLESS_ONLY }),
    "in a browser the app is always the web's, whatever platform the test names",
  );
  if (app === null) return;
  await app.waitFor("id:screen-desktop");
  expect(app.texts()).toEqual([words.desktop.title, words.desktop.line]);
  expect(app.requests()).toEqual([]);
});

test("in a browser it is setup, which asks the page's own origin by a relative path", async () => {
  // Headless (`nsh test app`) there is no page, so the relative path is no address and nothing
  // goes out: the request fails before the network, as for a server that cannot be reached. In a
  // browser (`nsh test app --target web`) the same path goes to the origin that served the page,
  // the development page, which has no API: its answer is one the app cannot read. Either way no
  // request goes to any other host, so the test's routes see none.
  const app = await open("./App.tsx", { platform: "web", network: { "GET *": { status: 500 } } });
  await app.waitUntil(() => app.shows("id:problem-unreachable") || app.shows("id:problem-unreadable"));
  expect(app.texts()).toContain("Setting up Observatory");
  expect(app.requests()).toEqual([]);
});
