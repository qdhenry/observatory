// Setup in the browser, against a faked server: each row of the plan's landing table, each state
// a load can end in, where the focus is, and what a screen reader hears. The app runs as a
// browser in the desktop idiom unless a test says so.
//
// Where the focus is shows through the keyboard: Tab moves it to the next control after it, and
// Enter presses the control it is on. So "Tab, then Enter pressed Try again" means the focus was
// on the screen's heading, and "Enter pressed Try again again" means it stayed on the button.

import { describe, expect, open, test } from "nsh/test";
import type { SetupState } from "../api/setupState";
import { HEADLESS_ONLY, openHeadless } from "../testing/headless";
import { SETUP_STATE_URL } from "../testing/origin";
import { errorSentences, unknownErrorSentence, words } from "../wording";

const ENTRY = "../testing/WebApp.tsx";
const ROUTE = `GET ${SETUP_STATE_URL}`;
const ID = "0b9f6c1e-5d0a-4f43-9d0c-2f3f6f0d7c11";

function state(given: Partial<SetupState> = {}): SetupState {
  return { claimed: false, claim_ticket: false, signed_in: false, organisation_name: null, next_step: null, ...given };
}

interface Options {
  width?: number;
  storage?: Record<string, string>;
  clock?: object;
  modules?: typeof HEADLESS_ONLY;
}

function openSetup(route: unknown, options: Options = {}) {
  return open(ENTRY, {
    platform: "web",
    width: options.width ?? 1440,
    height: 900,
    storage: options.storage,
    clock: options.clock,
    modules: options.modules,
    network: { [ROUTE]: route } as never,
  });
}

const answer = (body: SetupState) => ({ body, headers: { "x-request-id": ID } });
const failing = (code = "not_ready") => ({ status: 503, body: { error: { code, request_id: ID } }, headers: { "x-request-id": ID } });

describe("the landing table", () => {
  test("not claimed and no ticket: step 1, the setup code", async () => {
    const app = await openSetup(answer(state()));
    await app.waitFor("id:screen-setup-code");
    expect(app.texts()).toContain(words.screens.setupCode.title);
    expect(app.texts()).toContain(words.screens.setupCode.line);
    expect(app.texts()).toContain("Setting up Observatory");
  });

  test("not claimed with a valid ticket: step 2, the account", async () => {
    const app = await openSetup(answer(state({ claim_ticket: true })));
    await app.waitFor("id:screen-account");
    expect(app.texts()).toContain(words.screens.account.title);
  });

  test("claimed and not signed in: the sign-in, and the bar does not name the company", async () => {
    const app = await openSetup(answer(state({ claimed: true })));
    await app.waitFor("id:screen-sign-in");
    expect(app.texts()).toContain(words.screens.signIn.title);
    expect(app.texts()).toContain("Setting up Observatory");
  });

  test("not signed in, the bar names no company even when an answer carries the name", async () => {
    const app = await openSetup(answer(state({ claimed: true, organisation_name: "Example Co." })));
    await app.waitFor("id:screen-sign-in");
    expect(app.texts()).toContain("Setting up Observatory");
    expect(app.texts().some((text) => text.includes("Example Co."))).toBe(false);
  });

  test("claimed and signed in, with no open step on the server: the vault's page, and the company's name in the bar", async () => {
    const app = await openSetup(answer(state({ claimed: true, signed_in: true, organisation_name: "Example Co.", next_step: null })));
    await app.waitFor("id:screen-next-step");
    expect(app.texts()).toContain(words.screens.vault.title);
    expect(app.texts()).toContain(words.screens.vault.line);
    expect(app.texts()).toContain("Setting up Example Co.");
  });

  test("signed in, with step 1 or 2 named as next: a problem with the answer's id, and Try again", async () => {
    for (const step of ["setup_code", "account"]) {
      const app = await openSetup(answer(state({ claimed: true, signed_in: true, organisation_name: "Example Co.", next_step: step })));
      await app.waitFor("id:problem-first-steps-missing");
      expect(app.texts()).toContain(words.problems.setupStateTitle);
      expect(app.texts()).toContain(words.problems.firstStepsMissing);
      expect(app.texts()).toContain(ID);
      expect(app.shows("id:retry")).toBe(true);
      expect(app.shows("id:screen-next-step")).toBe(false);
    }
  });

  test("a step this page has no words for leads to the page that says setup goes on", async () => {
    const app = await openSetup(answer(state({ claimed: true, signed_in: true, next_step: "model_choice" })));
    await app.waitFor("id:screen-next-step");
    expect(app.texts()).toContain(words.screens.later.title);
  });

  test("a ticket counts for nothing once the install is claimed", async () => {
    const app = await openSetup(answer(state({ claimed: true, claim_ticket: true })));
    await app.waitFor("id:screen-sign-in");
  });

  test("the app asks once, for JSON, at the path of the setup state", async () => {
    const app = await openSetup(answer(state()));
    await app.waitFor("id:screen-setup-code");
    const requests = app.requests();
    expect(requests).toHaveLength(1);
    expect(requests[0]).toMatchObject({ method: "GET", url: SETUP_STATE_URL });
    expect(requests[0].headers.accept ?? requests[0].headers.Accept).toBe("application/json");
  });
});

describe("while the app waits, and when the server cannot answer", () => {
  test("it says it is finding where setup stands, in a line a screen reader reads, until the answer comes", async () => {
    // At most 900 ms: in `nsh test --target web` (NSH 0.7.2) a route delayed by more than about
    // a second never answers. Headless runs have no such limit.
    const app = await openSetup({ ...answer(state()), delay: 800 });
    await app.waitFor(`text:${words.loading}`);
    expect(app.accessibility("id:screen-loading")).not.toBeNull();
    await app.waitFor("id:screen-setup-code");
    expect(app.shows("id:screen-loading")).toBe(false);
  });

  test("no answer at all: the server cannot be reached, and no id is offered", async () => {
    const app = await openSetup({ error: "offline" });
    await app.waitFor("id:problem-unreachable");
    expect(app.texts()).toContain(words.problems.setupStateTitle);
    expect(app.texts()).toContain(words.problems.unreachable);
    expect(app.shows("id:request-id")).toBe(false);
    expect(app.texts()).not.toContain(words.problems.noRequestId);
  });

  test("an error answer: its code's sentence, and its id on a line of its own", async () => {
    const app = await openSetup(failing("not_ready"));
    await app.waitFor("id:problem-error");
    expect(app.texts()).toContain(errorSentences.not_ready);
    expect(app.texts()).toContain(words.problems.searchLog);
    // The id is a text of its own and nothing else, so selecting the line copies it whole.
    expect(app.texts()).toContain(ID);
    expect(app.spanStyle(`text:${ID}`).fontFamily).toBe("DM Mono");
  });

  for (const width of [390, 1440, 2560]) {
    test(`at ${width} points wide the problem's card is no wider than a form's card, 560 points, so its sentence stays about 80 characters a line; it starts at the heading's left edge`, async () => {
      // The longest sentence a problem screen shows, with the lines about the server's log under it.
      const app = await openSetup(failing("not_ready"), { width });
      await app.waitFor("id:problem-error");
      const screen = app.layout("id:screen-problem")!;
      const card = app.layout("id:problem-card")!;
      expect(card.width).toBeLessThanOrEqual(560);
      expect(card.x).toBe(screen.x);
      for (const id of ["id:problem-error", "id:problem-sentence", "id:request-id"]) {
        const part = app.layout(id)!;
        expect([id, part.x >= card.x, part.x + part.width <= card.x + card.width, part.clipped]).toEqual([id, true, true, false]);
      }
      // On a window wide enough the card takes its whole 560 points, and no more of the page.
      if (width >= 1440) expect(card.width).toBe(560);
    });
  }

  test("a code this app does not know: the safe sentence, still with the id", async () => {
    const app = await openSetup({ status: 409, body: { error: { code: "install_claimed_elsewhere", request_id: "id-7" } } });
    await app.waitFor("id:problem-error");
    expect(app.texts()).toContain(unknownErrorSentence);
    expect(app.texts()).toContain("id-7");
  });

  test("an answer that is not the server's JSON: unreadable, with the header's id when there is one", async () => {
    const app = await openSetup({ status: 502, body: "<html>Bad gateway</html>", headers: { "content-type": "text/html" } });
    await app.waitFor("id:problem-unreadable");
    expect(app.texts()).toContain(words.problems.unreadable);
    expect(app.texts()).toContain(words.problems.noRequestId);

    const withId = await openSetup({ status: 200, body: { claimed: "no" }, headers: { "x-request-id": "id-8" } });
    await withId.waitFor("id:problem-unreadable");
    expect(withId.texts()).toContain("id-8");
  });

  test("no answer within the time limit: the server did not answer in time", async () => {
    const app = await openSetup({ ...answer(state()), delay: 120_000 }, { clock: {} });
    expect(app.shows("id:screen-loading")).toBe(true);
    await app.clock!.runFor(34_000);
    expect(app.shows("id:screen-problem")).toBe(false);
    await app.clock!.runFor(2_000);
    await app.waitFor("id:problem-timeout");
    expect(app.texts()).toContain(words.problems.timeout);
  });
});

describe("trying again, and where the focus is", () => {
  test("a problem screen takes the focus to its heading: Tab then reaches Try again", async () => {
    let asked = 0;
    const app = await openSetup(() => {
      asked += 1;
      return failing();
    });
    await app.waitFor("id:problem-error");
    await app.keyboard.press("Tab");
    await app.keyboard.press("Enter");
    await app.waitUntil(() => asked === 2);
    expect(app.storage().appearance).toBeUndefined(); // the theme toggle, before the heading, was not pressed
  });

  test("Try again keeps the screen and the focus while it asks, shows that it is trying, and says what came of it", async () => {
    let asked = 0;
    const app = await openSetup(() => {
      asked += 1;
      return { ...failing(), delay: asked === 1 ? 0 : 400 };
    });
    await app.waitFor("id:problem-error");
    await app.keyboard.press("Tab");
    await app.keyboard.press("Enter");
    // While it asks: the screen stays, the button says it is trying and is busy, and the line under it says so.
    await app.waitFor(`text:${words.problems.retrying} >> nth=0`);
    expect(app.shows("id:screen-problem")).toBe(true);
    expect(app.accessibility("id:retry")).toMatchObject({ busy: true });
    await app.waitUntil(() => app.texts().filter((text) => text === words.problems.retrying).length === 2);
    // A second press while it asks asks nothing more.
    await app.keyboard.press("Enter");
    expect(asked).toBe(2);
    // The same answer: the line says so, and the focus is still on the button.
    await app.waitFor(`text:${words.problems.same}`);
    expect(app.texts()).toContain(words.problems.retry);
    await app.keyboard.press("Enter");
    await app.waitUntil(() => asked === 3);
  });

  test("the alert holds the sentence and not the request's id, which changes with every answer and would make the same sentence be read again", async () => {
    let asked = 0;
    const app = await openSetup(() => {
      asked += 1;
      return { status: 503, body: { error: { code: "not_ready", request_id: `id-${asked}` } } };
    });
    await app.waitFor("id:problem-error");
    expect(app.accessibility("role:alert")).toMatchObject({ name: errorSentences.not_ready });
    await app.press("id:retry");
    await app.waitFor("text:id-2");
    expect(app.accessibility("role:alert")).toMatchObject({ name: errorSentences.not_ready });
    expect(app.texts()).toContain(words.problems.same);
  });

  test("another problem after a retry changes the words in place, and the focus stays on the button", async () => {
    let asked = 0;
    const app = await openSetup(() => {
      asked += 1;
      return asked === 1 ? { error: "offline" } : failing("internal");
    });
    await app.waitFor("id:problem-unreachable");
    await app.keyboard.press("Tab");
    await app.keyboard.press("Enter");
    await app.waitFor("id:problem-error");
    expect(app.texts()).toContain(errorSentences.internal);
    expect(app.texts()).not.toContain(words.problems.same);
    await app.keyboard.press("Enter");
    await app.waitUntil(() => asked === 3);
  });

  test("try again opens the screen the server then names", async () => {
    let asked = 0;
    const app = await openSetup(() => {
      asked += 1;
      return asked === 1 ? { error: "offline" } : answer(state({ claim_ticket: true }));
    });
    await app.waitFor("id:problem-unreachable");
    await app.press("id:retry");
    await app.waitFor("id:screen-account");
    expect(asked).toBe(2);
  });

  test("a screen that appears takes the focus to its heading, and the heading is no stop of Tab afterwards", async () => {
    const app = await open("../testing/ScreenProbe.tsx", { platform: "web", width: 900 });
    await app.wait(50);
    await app.keyboard.press("Tab");
    await app.keyboard.press("Enter"); // "Next screen", the first screen's button after its heading
    await app.waitFor("id:screen-second");
    await app.keyboard.press("Tab");
    await app.keyboard.press("Enter");
    await app.waitFor("text:Pressed: after the second heading");
    await app.keyboard.press("shift+Tab");
    await app.keyboard.press("Enter");
    await app.waitFor("text:Pressed: before");
  });
});

describe("asking again when the page is shown again", () => {
  test("a page shown again asks again, and opens the screen the server now names", async () => {
    let asked = 0;
    const app = await openHeadless(
      openSetup(
        () => {
          asked += 1;
          return answer(state({ claim_ticket: asked > 1 }));
        },
        { modules: HEADLESS_ONLY },
      ),
      "only a headless run moves the app to the background",
    );
    if (app === null) return;
    await app.waitFor("id:screen-setup-code");
    await app.setLifecycle("background");
    expect(asked).toBe(1);
    await app.setLifecycle("active");
    await app.waitFor("id:screen-account");
    expect(asked).toBe(2);
  });

  test("the same answer keeps the screen and the focus", async () => {
    let asked = 0;
    const app = await openHeadless(
      openSetup(() => {
        asked += 1;
        return failing();
      }, { modules: HEADLESS_ONLY }),
      "only a headless run moves the app to the background",
    );
    if (app === null) return;
    await app.waitFor("id:problem-error");
    await app.keyboard.press("Tab");
    await app.setLifecycle("background");
    await app.setLifecycle("active");
    await app.waitUntil(() => asked === 2);
    await app.keyboard.press("Enter"); // still on Try again
    await app.waitUntil(() => asked === 3);
  });

  test("a computer that wakes from sleep asks again", async () => {
    let asked = 0;
    const app = await openHeadless(
      openSetup(() => {
        asked += 1;
        return answer(state());
      }, { modules: HEADLESS_ONLY }),
      "only a headless run plays a wake from sleep",
    );
    if (app === null) return;
    await app.waitFor("id:screen-setup-code");
    await app.wake();
    await app.waitUntil(() => asked === 2);
  });
});

describe("the shell", () => {
  test("the screen's title is the page's one level-1 heading, and the problem is an alert", async () => {
    const app = await openSetup({ error: "offline" });
    await app.waitFor("id:problem-unreachable");
    expect(app.accessibility(`role:header[${words.problems.setupStateTitle}]`)).toMatchObject({ level: 1 });
    expect(JSON.stringify(app.accessibility())).toContain('"role":"alert"');
    expect(app.shows(`role:button[${words.problems.retry}]`)).toBe(true);
  });

  test("the theme starts light, switches to dark, and the choice is kept on this device", async () => {
    const app = await openSetup(answer(state()));
    await app.waitFor("id:screen-setup-code");
    expect(app.accessibility("id:theme")).toMatchObject({ role: "button", pressed: "false" });
    await app.press("id:theme");
    expect(app.accessibility("id:theme")).toMatchObject({ pressed: "true" });
    expect(app.storage().appearance).toBe("dark");

    const again = await openSetup(answer(state()), { storage: { appearance: "dark" } });
    await again.waitFor("id:screen-setup-code");
    await again.waitUntil(() => again.accessibility("id:theme")?.pressed === "true");
  });

  test("the heading is in DM Sans, in the theme's heading colour, in each theme", async () => {
    const app = await openSetup(answer(state()));
    await app.waitFor("id:screen-setup-code");
    const title = `text:${words.screens.setupCode.title}`;
    expect(app.spanStyle(title)).toMatchObject({ color: "#0f172aff", fontFamily: "DM Sans" });
    await app.press("id:theme");
    expect(app.spanStyle(title).color).toBe("#d0daf0ff");
  });

  test("every control is at least 44 points high and wide", async () => {
    const app = await openSetup({ error: "offline" }, { width: 390 });
    await app.waitFor("id:problem-unreachable");
    for (const selector of ["id:theme", "id:retry"]) {
      const box = app.layout(selector)!;
      expect(box.height).toBeGreaterThanOrEqual(44);
      expect(box.width).toBeGreaterThanOrEqual(44);
    }
  });

  const NAMES = {
    // The database takes a company's name of 1 to 200 characters.
    "200 characters with spaces": "Example Company of the North Holdings Group ".repeat(5).slice(0, 200).trim(),
    "200 characters in one word": "Northfield".repeat(20),
  };

  for (const width of [390, 1440]) {
    for (const [kind, name] of Object.entries(NAMES)) {
      test(`at ${width} points wide a company name of ${kind} wraps beside the toggle, and nothing leaves the page`, async () => {
        const app = await openSetup(answer(state({ claimed: true, signed_in: true, organisation_name: name })), { width });
        await app.waitFor("id:screen-next-step");
        const text = app.layout("id:setting-up")!;
        const toggle = app.layout("id:theme")!;
        const apart =
          text.x + text.width <= toggle.x || toggle.x + toggle.width <= text.x ||
          text.y + text.height <= toggle.y || toggle.y + toggle.height <= text.y;
        expect(apart).toBe(true);
        for (const box of [text, toggle]) {
          expect(box.x).toBeGreaterThanOrEqual(0);
          expect(box.x + box.width).toBeLessThanOrEqual(width);
        }
        expect(text.height).toBeGreaterThan(20); // it wrapped onto more than one line
      });
    }
  }

  test("at 390 points wide no text runs past the edge of the window", async () => {
    const screens: [unknown, string][] = [
      [answer(state()), "id:screen-setup-code"],
      [answer(state({ claim_ticket: true })), "id:screen-account"],
      [answer(state({ claimed: true })), "id:screen-sign-in"],
      [answer(state({ claimed: true, signed_in: true, organisation_name: "Example Company of the North Inc." })), "id:screen-next-step"],
      [answer(state({ claimed: true, signed_in: true, next_step: "model_choice" })), "id:screen-next-step"],
      [failing("internal"), "id:problem-error"],
      [{ error: "offline" }, "id:problem-unreachable"],
    ];
    for (const [route, screen] of screens) {
      const app = await openSetup(route, { width: 390 });
      await app.waitFor(screen);
      const texts = [...new Set(app.texts())];
      let measured = 0;
      for (const text of texts) {
        const box = app.layout(`text:${text} >> nth=0`);
        if (box === null) continue;
        measured += 1;
        expect(box.x).toBeGreaterThanOrEqual(0);
        expect(box.x + box.width).toBeLessThanOrEqual(390);
      }
      expect(measured).toBe(texts.length);
    }
  });
});
