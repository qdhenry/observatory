// The entry: the browser gets setup, the desktop app the notice of phase 2.

import { expect, open, test } from "nsh/test";
import { HEADLESS_ONLY, openHeadless } from "./testing/headless";
import { words } from "./wording";

const openDesktop = (width = 1440) =>
  openHeadless(
    open("./App.tsx", { platform: "macos", width, height: 900, modules: HEADLESS_ONLY }),
    "in a browser the app is always the web's, whatever platform the test names",
  );

test("the macOS app shows the notice that points to the browser, in the shell of setup, and asks the server nothing", async () => {
  const app = await openDesktop();
  if (app === null) return;
  await app.waitFor("id:screen-desktop");
  // The bar names no company, and the notice shows no address: the app has asked no server.
  expect(app.texts()).toEqual([
    words.product,
    words.shell.settingUp(null),
    words.shell.darkTheme,
    words.desktop.title,
    words.desktop.line,
    words.desktop.open,
    words.desktop.where,
  ]);
  expect(app.requests()).toEqual([]);
  expect(app.accessibility(`role:header[${words.desktop.title}]`)).toMatchObject({ level: 1 });
});

test("the desktop notice takes the focus to its heading, and has both themes", async () => {
  const app = await openDesktop();
  if (app === null) return;
  await app.waitFor("id:screen-desktop");
  const title = `text:${words.desktop.title}`;
  expect(app.spanStyle(title)).toMatchObject({ color: "#0f172aff", fontFamily: "DM Sans" });
  // The focus is on the heading, the last stop of the window: Tab goes round to the first one, the toggle.
  await app.wait(50);
  expect(app.storage().appearance).toBeUndefined();
  await app.keyboard.press("Tab");
  await app.keyboard.press("Enter");
  expect(app.storage().appearance).toBe("dark");
  expect(app.spanStyle(title).color).toBe("#d0daf0ff");
  expect(app.spanStyle(`text:${words.desktop.open}`).color).toBe("#c8d4e8ff");
  expect(app.requests()).toEqual([]);
});

for (const width of [390, 1440]) {
  test(`at ${width} points wide the desktop notice keeps every text inside the window, and its toggle is 44 points`, async () => {
    const app = await openDesktop(width);
    if (app === null) return;
    await app.waitFor("id:screen-desktop");
    for (const text of [...new Set(app.texts())]) {
      const box = app.layout(`text:${text} >> nth=0`)!;
      expect(box.x).toBeGreaterThanOrEqual(0);
      expect(box.x + box.width).toBeLessThanOrEqual(width);
    }
    const toggle = app.layout("id:theme")!;
    expect(toggle.height).toBeGreaterThanOrEqual(44);
    expect(toggle.width).toBeGreaterThanOrEqual(44);
  });
}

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
