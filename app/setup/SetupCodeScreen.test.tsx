// Step 1 of setup, the setup code, against a faked server: the plan's check (the right code, a
// wrong one, an expired one, an install claimed already; `busy` in place of "too many tries",
// which Q dropped on 2026-11-29), every other answer, the forms of a code the server takes, the
// return key, a double press, the field while the server checks, where the focus goes and what a
// screen reader hears, what the field keeps, that nothing of the code is kept, and the layout at
// 390 points wide.
//
// Where the focus is shows through the keyboard. A key goes into the field that has the focus, so
// "x" ending up in the field means the focus was there (testing/focus.ts, which first lets go of
// a selection as the right arrow does, so that the field keeps its text). Enter presses the button that has the
// focus. On a screen that takes the focus to its heading, Shift+Tab reaches the theme toggle
// before it, which Enter then switches: the device keeps "dark".
//
// A test whose name begins "(headless only)" needs what only `nsh test app` has: a stand-in for
// `announce`, or moving the page to the background. Under `--target web` it logs that it skipped
// and ends, and nsh/test reports it as passed: it proves nothing there.
//
// Facts of a real browser that no test here reads, checked in Chrome (see the record of step F2):
// the field's `aria-invalid`, which the test's accessibility tree does not report; the selection
// of the field's text, which a headless run does not apply (one test asserts it under --target
// web); that a click on the button leaves the focus in the field; the button's hint; and what
// stays in the page's memory, which only a heap snapshot shows.

import { describe, expect, open, test, type App, type StubRequest } from "nsh/test";
import { LONGEST_TYPED } from "../api/claim";
import type { SetupState } from "../api/setupState";
import { focusIsIn } from "../testing/focus";
import { HEADLESS_ONLY, openHeadless } from "../testing/headless";
import { CLAIM_URL, SETUP_STATE_URL } from "../testing/origin";
import { plain } from "../ui/Sentence";
import { errorSentences, unknownErrorSentence, words } from "../wording";

const ENTRY = "../testing/WebApp.tsx";
const ID = "0b9f6c1e-5d0a-4f43-9d0c-2f3f6f0d7c11";
/** A code of the right form. Sample data: no server made it. */
const CODE = "K7QM-4XPA";
const TICKET_COOKIE = "observatory-claim=c2VjcmV0; Max-Age=1800; Path=/; HttpOnly; SameSite=Strict";
const HINT = words.setupCode.hint;

function state(given: Partial<SetupState> = {}): SetupState {
  return { claimed: false, claim_ticket: false, signed_in: false, organisation_name: null, next_step: null, ...given };
}

/** The faked server: where setup stands, which it answers every ask with, and the codes it was sent. */
interface Fake {
  state: SetupState;
  readonly codes: string[];
  setupAsks: number;
  /** How long the answer about where setup stands takes, in milliseconds. */
  setupDelay: number;
}

type Answer = (code: string, fake: Fake) => unknown;

interface Options {
  readonly width?: number;
  readonly clock?: object;
  readonly modules?: Record<string, Record<string, unknown>>;
}

/** Opens setup at step 1, with the claim answered by `answer`. */
function step1(answer: Answer, options: Options = {}): { fake: Fake; opening: Promise<App> } {
  const fake: Fake = { state: state(), codes: [], setupAsks: 0, setupDelay: 0 };
  const opening = open(ENTRY, {
    platform: "web",
    width: options.width ?? 1440,
    height: 900,
    clock: options.clock,
    modules: options.modules as never,
    network: {
      [`GET ${SETUP_STATE_URL}`]: () => {
        fake.setupAsks += 1;
        return { body: fake.state, headers: { "x-request-id": ID }, delay: fake.setupDelay };
      },
      [`POST ${CLAIM_URL}`]: (request: StubRequest) => {
        const code = (JSON.parse(request.body ?? "{}") as { code: string }).code;
        fake.codes.push(code);
        return answer(code, fake);
      },
    } as never,
  });
  return { fake, opening };
}

async function openStep1(answer: Answer, options: Options = {}) {
  const { fake, opening } = step1(answer, options);
  const app = await opening;
  await app.waitFor("id:setup-code");
  return { app, fake };
}

/** The code is right: the server gives a ticket, and says so when asked where setup stands. */
const right: Answer = (_code, fake) => {
  fake.state = state({ claim_ticket: true });
  return { body: { ticket_expires_in_seconds: 1800 }, headers: { "x-request-id": ID, "set-cookie": TICKET_COOKIE } };
};

const refusal = (status: number, code: string): Answer => () => ({
  status,
  body: { error: { code, request_id: ID } },
  headers: { "x-request-id": ID },
});

const slow = (answer: Answer, delay: number): Answer => (code, fake) => ({ ...(answer(code, fake) as object), delay });

/** Answers `answers[0]` to the first try, `answers[1]` to the second, and the last to every later one. */
const inTurn = (...answers: Answer[]): Answer => {
  let tries = 0;
  return (code, fake) => answers[Math.min(tries++, answers.length - 1)]!(code, fake);
};

/** The answers of the server's claim route, as `error::ERRORS` pairs codes and statuses. */
const WRONG = refusal(403, "setup_code_wrong");
const MALFORMED = refusal(422, "setup_code_malformed");
const EXPIRED = refusal(410, "setup_code_expired");
const BUSY = refusal(503, "busy");
const CLAIMED: Answer = (code, fake) => {
  fake.state = state({ claimed: true });
  return refusal(409, "already_claimed")(code, fake);
};

/** The description a screen reader reads after the field's name. */
const description = (app: App) => app.accessibility("id:setup-code")?.description ?? "";

/** Whether the keyboard focus is in the field: a key typed now goes into it, and is taken out again (testing/focus.ts). */
const focusIsInTheField = (app: App) => focusIsIn(app, "setup-code");

/** Whether the tests run headless (`nsh test app`) rather than in a browser (`--target web`), which refuses stand-ins. */
async function isHeadless(): Promise<boolean> {
  try {
    (await open(ENTRY, { platform: "web", modules: HEADLESS_ONLY, network: {} as never })).dispose();
    return true;
  } catch (error) {
    if ((error as { code?: string }).code === "ERR_NSH_TEST_UNSUPPORTED") return false;
    throw error;
  }
}

/** Whether the keyboard focus is on the screen's heading: Shift+Tab reaches the theme toggle before it. */
async function focusIsOnTheHeading(app: App): Promise<boolean> {
  await app.keyboard.press("shift+Tab");
  await app.keyboard.press("Enter");
  await app.wait(50);
  return app.storage().appearance === "dark";
}

describe("the screen", () => {
  test("it has the heading, the line, one labelled field with its hint, and one button", async () => {
    const { app } = await openStep1(right);
    for (const text of [words.screens.setupCode.title, words.screens.setupCode.line, words.setupCode.label, HINT, words.setupCode.send]) {
      expect(app.texts()).toContain(text);
    }
    expect(app.accessibility("id:setup-code")).toMatchObject({ label: words.setupCode.label, description: HINT });
    expect(app.accessibility("id:send-code")).toMatchObject({ role: "button", name: words.setupCode.send, busy: false });
    // One field and one button on the form: the other button is the bar's theme toggle.
    expect(app.count("role:button")).toBe(2);
    expect(app.shows("id:setup-code-error")).toBe(false);
  });

  test("the field and the button are at least 44 points high, at 390 and at 1440 points wide", async () => {
    for (const width of [390, 1440]) {
      const { app } = await openStep1(right, { width });
      for (const selector of ["id:setup-code", "id:send-code"]) {
        const box = app.layout(selector)!;
        expect([width, selector, box.height >= 44, box.width >= 44]).toEqual([width, selector, true, true]);
      }
    }
  });

});

describe("the right code", () => {
  test("typed in small letters with a space: the app asks where setup stands again, opens step 2, and its heading takes the focus", async () => {
    const { app, fake } = await openStep1(right);
    await app.type("id:setup-code", "k7qm 4xpa");
    await app.press("id:send-code");
    await app.waitFor("id:screen-account");
    expect(fake.codes).toEqual(["k7qm4xpa"]);
    expect(fake.setupAsks).toBe(2);
    expect(app.requests().map((request) => `${request.method} ${request.url}`)).toEqual([
      `GET ${SETUP_STATE_URL}`,
      `POST ${CLAIM_URL}`,
      `GET ${SETUP_STATE_URL}`,
    ]);
    expect(await focusIsOnTheHeading(app)).toBe(true);
  });

  test("the return key sends, as the button does", async () => {
    const { app, fake } = await openStep1(right);
    await app.type("id:setup-code", `${CODE}\n`);
    await app.waitFor("id:screen-account");
    expect(fake.codes).toEqual([CODE]);
  });

  test("while the server checks, the button says so and is busy, a line says so, and another press sends nothing", async () => {
    const { app, fake } = await openStep1(slow(right, 400));
    await app.type("id:setup-code", CODE);
    await app.press("id:send-code");
    await app.waitFor(`text:${words.setupCode.checking}`);
    expect(app.accessibility("id:send-code")).toMatchObject({ name: words.setupCode.sending, busy: true });
    await app.press("id:send-code");
    await app.waitFor("id:screen-account");
    expect(fake.codes).toEqual([CODE]);
  });

  test("while the server checks, the field is read-only: what was sent stays, and the answer is about it", async () => {
    const { app, fake } = await openStep1(slow(WRONG, 400));
    await app.type("id:setup-code", "6666-6666\n");
    await app.waitFor(`text:${words.setupCode.checking}`);
    expect(app.enabled("id:setup-code")).toBe(false);
    // Headless, typing into a read-only input is refused; in a browser its keys change nothing.
    await app.type("id:setup-code", CODE).catch(() => undefined);
    expect(app.value("id:setup-code")).toBe("6666-6666");
    // A key pressed in the read-only field changes nothing in a browser either. A headless run's
    // keyboard (NSH 0.7.2) types into a read-only input, so that is checked in a browser only.
    if (!(await isHeadless())) {
      await app.keyboard.press("x");
      expect(app.value("id:setup-code")).toBe("6666-6666");
    }
    await app.waitFor("id:setup-code-error");
    expect(app.enabled("id:setup-code")).toBe(true);
    expect(app.value("id:setup-code")).toBe("6666-6666");
    expect(fake.codes).toEqual(["6666-6666"]);
  });

  test("the field is emptied once the server takes the code, before the next screen opens", async () => {
    const { app, fake } = await openStep1(right);
    // At most 900 ms: in `nsh test --target web` a route delayed by more than about a second never answers.
    fake.setupDelay = 800;
    await app.type("id:setup-code", `${CODE}\n`);
    // The app asks where setup stands only after the claim's answer came, so this is after it.
    await app.waitUntil(() => fake.setupAsks === 2);
    expect(app.shows("id:screen-setup-code")).toBe(true);
    expect(app.value("id:setup-code")).toBe("");
    expect(app.accessibility("id:send-code")).toMatchObject({ busy: true });
    await app.waitFor("id:screen-account");
  });

  test("the code is in the body of one request, and nowhere else: not in an address, the page's storage or its texts", async () => {
    const { app } = await openStep1(right);
    await app.type("id:setup-code", "k7qm 4xpa\n");
    await app.waitFor("id:screen-account");
    const forms = [CODE, "K7QM4XPA", "k7qm 4xpa", "K7QM", "4XPA"].map((form) => form.toLowerCase());
    const carries = (text: string | null | undefined) => forms.some((form) => (text ?? "").toLowerCase().includes(form));
    expect(app.requests().filter((request) => carries(request.body))).toHaveLength(1);
    expect(app.requests().some((request) => carries(request.url) || Object.values(request.headers).some(carries))).toBe(false);
    expect(Object.entries(app.storage()).some(([key, value]) => carries(key) || carries(value))).toBe(false);
    expect(app.texts().some(carries)).toBe(false);
  });

  test("the right code, and then no answer about where setup stands: the problem screen, whose Try again opens step 2", async () => {
    let asks = 0;
    const app = await open(ENTRY, {
      platform: "web",
      width: 1440,
      height: 900,
      network: {
        [`GET ${SETUP_STATE_URL}`]: () => {
          asks += 1;
          if (asks === 2) return { error: "offline" };
          return { body: state({ claim_ticket: asks > 2 }), headers: { "x-request-id": ID } };
        },
        [`POST ${CLAIM_URL}`]: { body: { ticket_expires_in_seconds: 1800 }, headers: { "x-request-id": ID, "set-cookie": TICKET_COOKIE } },
      } as never,
    });
    await app.waitFor("id:setup-code");
    await app.type("id:setup-code", `${CODE}\n`);
    await app.waitFor("id:problem-unreachable");
    await app.press("id:retry");
    await app.waitFor("id:screen-account");
  });

  test("the server takes the code but this browser keeps no ticket: the field is empty, and the problem says to allow cookies and type the code again", async () => {
    const { app, fake } = await openStep1(() => ({ body: { ticket_expires_in_seconds: 1800 }, headers: { "x-request-id": ID } }));
    await app.type("id:setup-code", `${CODE}\n`);
    await app.waitFor("id:setup-code-problem");
    expect(app.texts()).toContain(words.setupCode.notKept);
    expect(app.value("id:setup-code")).toBe("");
    // Trying the same again cannot help: the button stays Continue, for the code typed again.
    expect(app.accessibility("id:send-code")).toMatchObject({ name: words.setupCode.send, busy: false });
    expect(fake.setupAsks).toBe(2);
  });
});

describe("forms of the code that the server takes", () => {
  // Each is sent as `prepareCode` makes it: the server then reads the same 8 symbols as from the
  // text as typed. What is typed key by key goes through `type`, what is pasted through `paste`.
  const TYPED: [string, string, string][] = [
    ["small letters and a space", "k7qm 4xpa", "k7qm4xpa"],
    ["capitals and the hyphen", "K7QM-4XPA", "K7QM-4XPA"],
    ["no hyphen", "K7QM4XPA", "K7QM4XPA"],
    ["the look-alikes O, I and L", "KOQM-ILPA", "KOQM-ILPA"],
    ["a dash in place of the hyphen", "K7QM–4XPA", "K7QM–4XPA"],
    ["the wide letters of an input method", "Ｋ７ＱＭ－４ＸＰＡ", "K7QM-4XPA"],
  ];
  for (const [kind, typed, sent] of TYPED) {
    test(`typed with ${kind}`, async () => {
      const { app, fake } = await openStep1(right);
      await app.type("id:setup-code", typed);
      await app.submit("id:setup-code");
      await app.waitFor("id:screen-account");
      expect(fake.codes).toEqual([sent]);
    });
  }

  const PASTED: [string, string, string][] = [
    ["white space around it and a line break", "  K7QM-4XPA \t\n", "K7QM-4XPA"],
    ["a no-break space", "K7QM 4XPA", "K7QM4XPA"],
    ["a zero-width space and a byte order mark from a chat", "﻿K7QM​-4XPA", "K7QM-4XPA"],
    ["a variation selector and a combining grapheme joiner", "K7QM️-4XPA͏", "K7QM-4XPA"],
  ];
  for (const [kind, pasted, sent] of PASTED) {
    test(`pasted with ${kind}`, async () => {
      const { app, fake } = await openStep1(right);
      await app.paste("id:setup-code", { text: pasted });
      await app.submit("id:setup-code");
      await app.waitFor("id:screen-account");
      expect(fake.codes).toEqual([sent]);
    });
  }

  test("a form the app cannot judge goes to the server, which judges it", async () => {
    const { app, fake } = await openStep1(MALFORMED);
    await app.type("id:setup-code", "K7QM-4XP\n");
    await app.waitFor("id:setup-code-error");
    expect(fake.codes).toEqual(["K7QM-4XP"]);
  });
});

describe("answers about the code: the error is with the field, which takes the focus and keeps what was typed", () => {
  const CASES: [string, Answer, string, string][] = [
    ["a wrong code", WRONG, "ABCD-1234", errorSentences.setup_code_wrong],
    ["a code of the wrong form", MALFORMED, "K7QM-4XP", errorSentences.setup_code_malformed],
    ["a code with a U, which no code has", MALFORMED, "K7QU-4XPA", words.setupCode.hasU],
    ["an expired code, one cancelled after 30 wrong tries, or none made", EXPIRED, CODE, errorSentences.setup_code_expired],
  ];
  for (const [kind, answer, typed, sentence] of CASES) {
    test(kind, async () => {
      const { app, fake } = await openStep1(answer);
      await app.type("id:setup-code", typed);
      await app.press("id:send-code");
      await app.waitFor("id:setup-code-error");
      expect(fake.codes).toHaveLength(1);
      // In a browser a command that would be cut starts a line of its own (ui/Sentence.tsx): the
      // space before it is then a line break, so the sentence is compared with its spaces as one.
      expect(app.texts().map((text) => text.replace(/\s+/g, " "))).toContain(plain(sentence));
      // The error comes first in what is read after the field's name, then the hint.
      expect(description(app).replace(/\s+/g, " ")).toBe(`${plain(sentence)} ${HINT}`);
      expect(app.value("id:setup-code")).toBe(typed);
      expect(await focusIsInTheField(app)).toBe(true);
      expect(app.shows("id:setup-code-problem")).toBe(false);
      expect(app.accessibility("id:send-code")).toMatchObject({ name: words.setupCode.send, busy: false });
      expect(app.texts()).not.toContain(words.setupCode.checking);
    });
  }

  test("the sentences promise nothing about the tries left, and the expired one names the command, set apart", () => {
    expect(errorSentences.setup_code_wrong).not.toMatch(/30|mistake/);
    expect(errorSentences.setup_code_expired).toContain("There is none");
    expect(errorSentences.setup_code_expired).toContain("`observatory setup-code`");
    expect(errorSentences.setup_code_expired).toContain("whoever runs the server");
  });

  test("the command in a sentence is shown in the monospaced font, without its backticks", async () => {
    const { app } = await openStep1(EXPIRED);
    await app.type("id:setup-code", `${CODE}\n`);
    await app.waitFor("id:setup-code-error");
    expect(app.texts().some((text) => text.includes("`"))).toBe(false);
    expect(app.spanStyle("id:setup-code-error >> text:observatory setup-code").fontFamily).toBe("DM Mono");
  });

  test("a wrong code sent again is not sent while the server would read it as the same code: no try is spent", async () => {
    // Each pair: the code the server called wrong, then a text that it reads as the same code.
    const PAIRS: [string, string][] = [
      ["ABCD-1234", "ABCD-1234"],
      ["66666666", "6666-6666"],
      ["ABCD-1234", "abcd 1234"],
      ["ABC0-1234", "ABCO-1234"],
      ["ABC1-1234", "abci-L234"],
    ];
    for (const [first, again] of PAIRS) {
      const { app, fake } = await openStep1(WRONG);
      await app.type("id:setup-code", `${first}\n`);
      await app.waitFor(`text:${errorSentences.setup_code_wrong}`);
      await app.clear("id:setup-code");
      await app.type("id:setup-code", `${again}\n`);
      await app.waitFor(`text:${words.setupCode.unchanged}`);
      expect([again, fake.codes]).toEqual([again, [first]]);
      expect(description(app)).toBe(`${words.setupCode.unchanged} ${HINT}`);
      // Changed, it goes to the server again.
      await app.clear("id:setup-code");
      await app.type("id:setup-code", "ABCD-1235\n");
      await app.waitUntil(() => fake.codes.length === 2);
    }
  });

  test("only the server's wrong arms that check: a code the server did not judge is sent again", async () => {
    const { app, fake } = await openStep1(inTurn(BUSY, WRONG));
    await app.type("id:setup-code", `${CODE}\n`);
    await app.waitFor("id:setup-code-problem");
    await app.press("id:send-code");
    await app.waitFor("id:setup-code-error");
    expect(fake.codes).toEqual([CODE, CODE]);
  });

  test("after an error the field's text is selected, so what is typed or pasted next takes its place", async () => {
    // A headless run does not apply an input's selection, so there the key goes after the text;
    // in a browser (`nsh test app --target web`) the selection holds.
    const headless = await isHeadless();
    const { app } = await openStep1(WRONG);
    await app.type("id:setup-code", "ABCD-1234");
    await app.press("id:send-code");
    await app.waitFor("id:setup-code-error");
    await app.wait(50);
    await app.keyboard.press("x");
    expect(app.value("id:setup-code")).toBe(headless ? "ABCD-1234x" : "x");
  });

  test("a wrong code, then the right one: step 2", async () => {
    const { app, fake } = await openStep1(inTurn(WRONG, right));
    await app.type("id:setup-code", "ABCD-1234\n");
    await app.waitFor("id:setup-code-error");
    await app.clear("id:setup-code");
    await app.type("id:setup-code", `${CODE}\n`);
    await app.waitFor("id:screen-account");
    expect(fake.codes).toEqual(["ABCD-1234", CODE]);
  });

  test("an empty field, or one of spaces only, sends nothing and says what to type", async () => {
    for (const typed of ["", "   "]) {
      const { app, fake } = await openStep1(right);
      if (typed !== "") await app.type("id:setup-code", typed);
      await app.press("id:send-code");
      await app.waitFor("id:setup-code-error");
      expect(app.texts()).toContain(words.setupCode.empty);
      expect(fake.codes).toEqual([]);
      expect(await focusIsInTheField(app)).toBe(true);
    }
  });

  test("a text longer than the server reads is not sent, and gets the sentence the server would give", async () => {
    const { app, fake } = await openStep1(right);
    await app.paste("id:setup-code", { text: "A".repeat(LONGEST_TYPED + 1) });
    await app.submit("id:setup-code");
    await app.waitFor("id:setup-code-error");
    expect(app.texts()).toContain(errorSentences.setup_code_malformed);
    expect(fake.codes).toEqual([]);
  });
});

describe("an install claimed already", () => {
  test("the app asks where setup stands, lands on the sign-in, whose heading takes the focus, and says why; the field let go of the code", async () => {
    const { app, fake } = await openStep1(CLAIMED);
    fake.setupDelay = 800;
    await app.type("id:setup-code", `${CODE}\n`);
    await app.waitUntil(() => fake.setupAsks === 2);
    expect(app.value("id:setup-code")).toBe("");
    await app.waitFor("id:screen-sign-in");
    await app.waitFor(`text:${words.screens.signIn.claimedAlready}`);
    expect(fake.setupAsks).toBe(2);
    expect(app.texts()).not.toContain(plain(errorSentences.already_claimed));
    expect(await focusIsOnTheHeading(app)).toBe(true);
  });

  test("the note says what to do when the account is not the reader's, or its passkey is lost", () => {
    expect(words.screens.signIn.claimedAlready).toContain("Sign in if that account is yours");
    expect(words.screens.signIn.claimedAlready).toContain("ask the person who set up this install");
    expect(errorSentences.already_claimed).not.toContain("reset-admin");
  });

  test("a sign-in that the app opens at the start says nothing of a setup code", async () => {
    const { opening, fake } = step1(right);
    fake.state = state({ claimed: true });
    const app = await opening;
    await app.waitFor("id:screen-sign-in");
    await app.wait(50);
    expect(app.texts()).not.toContain(words.screens.signIn.claimedAlready);
  });
});

describe("answers that are not about the code: a problem under the field, which the button carries, and the button takes the focus", () => {
  const offline: Answer = () => ({ error: "offline" });
  // The kind, the answer, the sentence, whether it came with an id, whether Try again can help.
  const CASES: [string, Answer, string, boolean, boolean][] = [
    ["the server is busy", BUSY, errorSentences.busy, true, true],
    ["the server is not ready", refusal(503, "not_ready"), errorSentences.not_ready, true, true],
    ["the server failed", refusal(500, "internal"), errorSentences.internal, true, true],
    ["the server's own time ran out", refusal(503, "timeout"), errorSentences.timeout, true, true],
    ["no answer at all", offline, words.problems.unreachable, false, true],
    ["the page is at another address than the server's", refusal(421, "wrong_host"), errorSentences.wrong_host, true, false],
    ["the request came from another site", refusal(403, "wrong_origin"), errorSentences.wrong_origin, true, false],
    ["the server could not use the request", refusal(400, "bad_request"), errorSentences.bad_request, true, false],
    ["a code this page does not know", refusal(409, "setup_code_used"), unknownErrorSentence, true, false],
  ];
  for (const [kind, answer, sentence, withId, retry] of CASES) {
    test(`${kind}: ${retry ? "Try again" : "Continue, as trying again cannot help"}`, async () => {
      const { app, fake } = await openStep1(answer);
      await app.type("id:setup-code", `${CODE}\n`);
      await app.waitFor("id:setup-code-problem");
      expect(app.texts()).toContain(sentence);
      expect(app.texts().includes(ID)).toBe(withId);
      // Nothing is said against the code: the field keeps it, and is not described by the problem.
      expect(app.value("id:setup-code")).toBe(CODE);
      expect(description(app)).toBe(HINT);
      expect(app.shows("id:setup-code-error")).toBe(false);
      expect(app.accessibility("id:send-code")).toMatchObject({ name: retry ? words.problems.retry : words.setupCode.send, busy: false });
      // The button's sentence names what can help: Try again only where it can.
      expect(sentence.toLowerCase().includes(`press ${words.problems.retry.toLowerCase()}`)).toBe(retry);
      // The problem is no alert: the focus coming to the button reads it.
      expect(JSON.stringify(app.accessibility())).not.toContain('"role":"alert"');
      // The focus is on the button: a key does not go into the field, and Enter sends again.
      expect(await focusIsInTheField(app)).toBe(false);
      await app.keyboard.press("Enter");
      await app.waitUntil(() => fake.codes.length === 2);
    });
  }

  test("an answer that cannot be read: the sentence, with the id of its headers", async () => {
    const { app } = await openStep1(() => ({ status: 502, body: "<html>Bad gateway</html>", headers: { "content-type": "text/html", "x-request-id": "id-9" } }));
    await app.type("id:setup-code", `${CODE}\n`);
    await app.waitFor("id:setup-code-problem");
    expect(app.texts()).toContain(words.problems.unreadable);
    expect(app.texts()).toContain("id-9");
  });

  test("no answer within the time limit: the server did not answer in time", async () => {
    const { app } = await openStep1(slow(right, 120_000), { clock: {} });
    await app.type("id:setup-code", `${CODE}\n`);
    await app.clock!.runFor(34_000);
    expect(app.shows("id:setup-code-problem")).toBe(false);
    expect(app.accessibility("id:send-code")).toMatchObject({ busy: true });
    await app.clock!.runFor(2_000);
    await app.waitFor("id:setup-code-problem");
    expect(app.texts()).toContain(words.problems.timeout);
  });

  test("no problem or error of the last answer stays on screen while the server checks the next try", async () => {
    // The wrong answer waits 200 ms, was 400 until 2026-12-02. In `nsh test --target web` a delayed
    // route sometimes never answers until the page gets an input (see the note at `setupDelay`):
    // with 400 ms this test stopped at "Checking…" after a change to ui/Sentence.tsx that changed
    // nothing of this screen, and a press on any button let the answer through.
    const { app } = await openStep1(inTurn(BUSY, slow(WRONG, 200), slow(BUSY, 400)));
    await app.type("id:setup-code", `${CODE}\n`);
    await app.waitFor("id:setup-code-problem");
    await app.press("id:send-code");
    await app.waitFor(`text:${words.setupCode.checking}`);
    expect(app.shows("id:setup-code-problem")).toBe(false);
    await app.waitFor("id:setup-code-error");
    await app.clear("id:setup-code");
    await app.type("id:setup-code", "ABCD-1235\n");
    await app.waitFor(`text:${words.setupCode.checking}`);
    expect(app.shows("id:setup-code-error")).toBe(false);
    expect(description(app)).toBe(HINT);
  });

  test("a problem, then an error about the code: the problem goes, the error is with the field, and the button reads Continue", async () => {
    const { app } = await openStep1(inTurn(BUSY, WRONG));
    await app.type("id:setup-code", `${CODE}\n`);
    await app.waitFor("id:setup-code-problem");
    await app.press("id:send-code");
    await app.waitFor("id:setup-code-error");
    expect(app.shows("id:setup-code-problem")).toBe(false);
    expect(app.accessibility("id:send-code")).toMatchObject({ name: words.setupCode.send });
    expect(await focusIsInTheField(app)).toBe(true);
  });

  test("busy, then the right code: Try again goes on to step 2", async () => {
    const { app } = await openStep1(inTurn(BUSY, right));
    await app.type("id:setup-code", `${CODE}\n`);
    await app.waitFor("id:setup-code-problem");
    await app.press("id:send-code");
    await app.waitFor("id:screen-account");
  });
});

describe("what a screen reader hears", () => {
  async function withAnnouncements(answer: Answer) {
    const said: string[] = [];
    const { fake, opening } = step1(answer, {
      modules: { ...HEADLESS_ONLY, nsh: { ...HEADLESS_ONLY.nsh, announce: (sentence: string) => void said.push(sentence) } },
    });
    const app = await openHeadless(opening, "only a headless run takes a stand-in for announce");
    if (app !== null) await app.waitFor("id:setup-code");
    return { app, fake, said: () => said.filter((sentence) => sentence !== ""), all: said };
  }

  test("(headless only) an error with the focus in the field is announced once: the return key, or a click in a browser", async () => {
    // In a browser a click on the button leaves the focus in the field, as Enter in the field does.
    const { app, said } = await withAnnouncements(EXPIRED);
    if (app === null) return;
    await app.type("id:setup-code", `${CODE}\n`);
    await app.waitFor("id:setup-code-error");
    expect(said()).toEqual([plain(errorSentences.setup_code_expired)]);
  });

  test("(headless only) an error after Tab and Enter on the button is not announced: the focus moves to the field, which the error describes", async () => {
    const { app, said } = await withAnnouncements(WRONG);
    if (app === null) return;
    await app.type("id:setup-code", "ABCD-1234");
    await app.keyboard.press("Tab");
    await app.keyboard.press("Enter");
    await app.waitFor("id:setup-code-error");
    await app.wait(50);
    expect(said()).toEqual([]);
    expect(await focusIsInTheField(app)).toBe(true);
    expect(description(app)).toBe(`${errorSentences.setup_code_wrong} ${HINT}`);
  });

  test("(headless only) a problem after Enter in the field is not announced: the focus moves to the button, which the problem describes", async () => {
    const { app, said } = await withAnnouncements(BUSY);
    if (app === null) return;
    await app.type("id:setup-code", `${CODE}\n`);
    await app.waitFor("id:setup-code-problem");
    await app.wait(50);
    expect(said()).toEqual([]);
    expect(await focusIsInTheField(app)).toBe(false);
  });

  test("(headless only) the same problem again, with the focus on the button, is announced once each time, and no line repeats it", async () => {
    const { app, said } = await withAnnouncements(BUSY);
    if (app === null) return;
    await app.type("id:setup-code", `${CODE}\n`);
    await app.waitFor("id:setup-code-problem");
    for (const times of [1, 2]) {
      await app.keyboard.press("Enter");
      await app.waitUntil(() => said().length === times);
      await app.waitFor("id:setup-code-problem");
    }
    expect(said()).toEqual([errorSentences.busy, errorSentences.busy]);
    expect(app.texts()).not.toContain(words.problems.same);
  });

  test("(headless only) what was announced is emptied once the next screen opens, so the page holds no old error", async () => {
    const { app, all } = await withAnnouncements(inTurn(WRONG, right));
    if (app === null) return;
    await app.type("id:setup-code", "ABCD-1234\n");
    await app.waitFor("id:setup-code-error");
    await app.clear("id:setup-code");
    await app.type("id:setup-code", `${CODE}\n`);
    await app.waitFor("id:screen-account");
    expect(all.at(-1)).toBe("");
  });
});

describe("the page shown again", () => {
  // NSH 0.7.2 moves a page to the background in a headless run only (`setLifecycle`), and nothing
  // else leaves step 1 while the server checks a code, so these cannot run in a browser.
  async function headless(answer: Answer) {
    const { fake, opening } = step1(answer, { modules: HEADLESS_ONLY });
    const app = await openHeadless(opening, "only a headless run moves the page to the background");
    if (app !== null) await app.waitFor("id:setup-code");
    return { app, fake };
  }

  test("(headless only) the screen that goes away while the server checks shows nothing of the try", async () => {
    const { app, fake } = await headless(slow(WRONG, 300));
    if (app === null) return;
    await app.type("id:setup-code", `${CODE}\n`);
    fake.state = state({ claimed: true });
    await app.setLifecycle("background");
    await app.setLifecycle("active");
    await app.waitFor("id:screen-sign-in");
    await app.wait(400);
    expect(app.shows("id:setup-code-error")).toBe(false);
    expect(app.texts()).not.toContain(errorSentences.setup_code_wrong);
    expect(app.texts()).not.toContain(words.screens.signIn.claimedAlready);
  });

  test("(headless only) the sign-in's note stays while the sign-in stays, and goes once another screen opens", async () => {
    const { app, fake } = await headless(CLAIMED);
    if (app === null) return;
    await app.type("id:setup-code", `${CODE}\n`);
    await app.waitFor(`text:${words.screens.signIn.claimedAlready}`);
    // The page shown again lands on the sign-in again: the note still says how the person came there.
    const asked = app.requests().length;
    await app.setLifecycle("background");
    await app.setLifecycle("active");
    await app.waitUntil(() => app.requests().length > asked);
    await app.wait(50);
    expect(app.shows("id:screen-sign-in")).toBe(true);
    expect(app.texts()).toContain(words.screens.signIn.claimedAlready);
    // Another screen opens, and the sign-in after it is a landing of its own: no note.
    const claimed = fake.state;
    fake.state = state();
    await app.setLifecycle("background");
    await app.setLifecycle("active");
    await app.waitFor("id:screen-setup-code");
    fake.state = claimed;
    await app.setLifecycle("background");
    await app.setLifecycle("active");
    await app.waitFor("id:screen-sign-in");
    await app.wait(50);
    expect(app.texts()).not.toContain(words.screens.signIn.claimedAlready);
  });
});

describe("at 390 points wide", () => {
  const LONGEST_ERROR = [
    errorSentences.setup_code_malformed,
    errorSentences.setup_code_wrong,
    errorSentences.setup_code_expired,
    words.setupCode.hasU,
    words.setupCode.unchanged,
    words.setupCode.empty,
  ].reduce((longest, sentence) => (sentence.length > longest.length ? sentence : longest));

  const SCREENS: [string, Answer, string][] = [
    ["the longest error of the code", EXPIRED, "id:setup-code-error"],
    ["a problem with its id", refusal(503, "not_ready"), "id:setup-code-problem"],
    ["the problem of a browser that keeps no ticket", () => ({ body: { ticket_expires_in_seconds: 1800 } }), "id:setup-code-problem"],
  ];

  test("the longest error is the expired code's, which the first case shows", () => {
    expect(LONGEST_ERROR).toBe(errorSentences.setup_code_expired);
  });

  for (const [kind, answer, shown] of SCREENS) {
    test(`with ${kind}, no text and no control runs past the edge of the window`, async () => {
      const { app } = await openStep1(answer, { width: 390 });
      await app.type("id:setup-code", `${CODE}\n`);
      await app.waitFor(shown);
      const texts = [...new Set(app.texts())];
      let measured = 0;
      for (const text of texts) {
        const box = app.layout(`text:${text} >> nth=0`);
        if (box === null) continue;
        measured += 1;
        expect([text, box.x >= 0, box.x + box.width <= 390, box.clipped]).toEqual([text, true, true, false]);
      }
      expect(measured).toBe(texts.length);
      for (const selector of ["id:setup-code", "id:send-code"]) {
        const box = app.layout(selector)!;
        expect([selector, box.x >= 0, box.x + box.width <= 390]).toEqual([selector, true, true]);
      }
    });
  }

  test("the sign-in, with its note after an install claimed already, fits too", async () => {
    const { app } = await openStep1(CLAIMED, { width: 390 });
    await app.type("id:setup-code", `${CODE}\n`);
    await app.waitFor(`text:${words.screens.signIn.claimedAlready}`);
    for (const text of new Set(app.texts())) {
      const box = app.layout(`text:${text} >> nth=0`)!;
      expect([text, box.x >= 0, box.x + box.width <= 390]).toEqual([text, true, true]);
    }
  });
});
