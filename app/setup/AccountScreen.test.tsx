// Step 2 of setup, the account, against a faked server and a stand-in for the page host script:
// the plan's check (success, a cancelled passkey, a browser without passkeys); the fields and their
// errors; when the passkey's options are fetched and held, and that stale options are never used;
// the press, which calls the page with no request before it; every answer of the browser and the
// server; a double press; the screen going away mid-prompt; what is kept of what was typed; and the
// layout at 390 points wide.
//
// The stand-in (app/testing/fakePasskeys.js) does what the options' challenge says: the faked
// server below puts "make", "cancelled", "hold", ... there. In a browser (`--target web`) the page
// of each test app runs it, named by app/testing/nsh.json. Headless, NSH 0.7.2 gives every app the
// page host of app/nsh.json, the script that ships, so these tests give `open` the stand-in's
// functions as `host.handlers` instead. So most tests run the same way in both kinds of run.
//
// A test whose name begins "(headless only)" needs what only `nsh test app` has: the handlers' own
// record of the calls, a stand-in for `announce`, or moving the page to the background. Under
// `--target web` it logs that it skipped and ends, and nsh/test reports it as passed.
//
// What no test here can read, and the real browser trial of step F3 checked instead: each input's
// keyboard and autofill hints, `aria-invalid`, and that the browser counts the press as the
// person's own when the page host script runs (`navigator.userActivation.isActive`).

import { describe, expect, open, test, type App, type StubRequest } from "nsh/test";
import type { SetupState } from "../api/setupState";
import { fakeFunctions } from "../testing/fakePasskeys.js";
import { focusIsIn } from "../testing/focus";
import { HEADLESS_ONLY } from "../testing/headless";
import { ACCOUNT_OPTIONS_URL, ACCOUNT_URL, CLAIM_URL, ME_URL, SETUP_STATE_URL, SIGN_IN_OPTIONS_URL, SIGN_IN_URL } from "../testing/origin";
import { plain } from "../ui/Sentence";
import { errorSentences, unknownErrorSentence, words } from "../wording";
import { SETTLE_MS } from "./accountFlow";
import { DRAFT_KEPT_MS } from "./SetupApp";

const ENTRY = "../testing/WebApp.tsx";
const NO_HOST = "../testing/no-host/NoHostApp.tsx";
const ID = "0b9f6c1e-5d0a-4f43-9d0c-2f3f6f0d7c11";
/** Sample data: no person or company of these names is meant. */
const NAME = "Ada Byron";
const EMAIL = "ada@northwind.example";
const COMPANY = "Northwind Freight";
const CODE = "K7QM-4XPA";
const TICKET_COOKIE = "observatory-claim=c2VjcmV0; Max-Age=1800; Path=/; HttpOnly; SameSite=Strict";
/** When the tests' clock starts. */
const START = Date.parse("2026-11-30T09:00:00Z");

function state(given: Partial<SetupState> = {}): SetupState {
  return { claimed: false, claim_ticket: true, signed_in: false, organisation_name: null, next_step: null, ...given };
}

interface OptionsBody {
  readonly name: string;
  readonly email: string;
  readonly organisation_name: string;
}

/** The faked server of step 2, and of step 1 for a person sent back. */
interface Fake {
  state: SetupState;
  /** The bodies of the requests for options, in order. */
  readonly asked: OptionsBody[];
  /** The challenges it gave, in order: the last is the one it holds. */
  readonly issued: string[];
  /** The credentials it was sent. */
  readonly claims: Record<string, unknown>[];
  /** The passkeys' answers that the sign-in sent it (step F4), each of which signs the browser in. */
  readonly signIns: Record<string, unknown>[];
  /** The stand-in's word for the next options (fakePasskeys.js). */
  word: string;
  seconds: number;
  optionsDelay: number;
  accountDelay: number;
  /** The server cannot be reached when asked where setup stands. */
  stateDown: boolean;
  options?: (body: OptionsBody, fake: Fake) => unknown;
  account?: (credential: Record<string, unknown>, fake: Fake) => unknown;
}

const refusal = (status: number, code: string) => ({ status, body: { error: { code, request_id: ID } }, headers: { "x-request-id": ID } });

/** The server's answers to step 2, as `error::ERRORS` pairs codes and statuses. */
const STATUS: Readonly<Record<string, number>> = {
  busy: 503,
  claim_ticket_expired: 403,
  setup_code_expired: 410,
  already_claimed: 409,
  claimed_by_you: 409,
  name_malformed: 422,
  email_malformed: 422,
  organisation_name_malformed: 422,
  passkey_expired: 410,
  passkey_refused: 403,
  passkey_not_discoverable: 422,
  passkey_busy: 503,
  not_ready: 503,
  internal: 500,
  timeout: 503,
  wrong_host: 421,
  wrong_origin: 403,
  bad_request: 400,
  teapot: 418,
};

const refuse = (code: string) => () => refusal(STATUS[code]!, code);

/** Answers `answers[0]` to the first request, `answers[1]` to the second, and the last to every later one. */
function inTurn<A>(...answers: ((given: A, fake: Fake) => unknown)[]): (given: A, fake: Fake) => unknown {
  let calls = 0;
  return (given, fake) => answers[Math.min(calls++, answers.length - 1)]!(given, fake);
}

function giveOptions(_body: OptionsBody, fake: Fake) {
  const challenge = `${fake.word}#${fake.issued.length + 1}`;
  fake.issued.push(challenge);
  return {
    body: {
      options: { challenge, rp: { id: "observatory.test", name: "Observatory" }, user: { id: "dXNlcg", name: "x", displayName: "x" } },
      expires_in_seconds: fake.seconds,
    },
    headers: { "x-request-id": ID },
    delay: fake.optionsDelay,
  };
}

/** The claim: made when the passkey was made with the options the server holds, else refused, as the server does. */
function claim(credential: Record<string, unknown>, fake: Fake) {
  if (credential.challenge !== fake.issued.at(-1)) return refusal(403, "passkey_refused");
  const body = fake.asked.at(-1)!;
  fake.state = { claimed: true, claim_ticket: false, signed_in: true, organisation_name: body.organisation_name.trim(), next_step: null };
  return { body: { session_expires_in_seconds: 604800 }, headers: { "x-request-id": ID }, delay: fake.accountDelay };
}

let headlessRun: boolean | null = null;

/** Whether the tests run headless (`nsh test app`) rather than in a browser (`--target web`), which refuses stand-ins. */
async function isHeadless(): Promise<boolean> {
  if (headlessRun !== null) return headlessRun;
  try {
    (await open(ENTRY, { platform: "web", modules: HEADLESS_ONLY, network: {} as never })).dispose();
    headlessRun = true;
  } catch (error) {
    if ((error as { code?: string }).code !== "ERR_NSH_TEST_UNSUPPORTED") throw error;
    headlessRun = false;
  }
  return headlessRun;
}

/** What the page host's handlers got, headless: each call's name and data, and how many requests the app had sent then. */
interface HostCall {
  readonly name: string;
  readonly data: unknown;
  readonly requestsBefore: number;
}

interface Options {
  readonly width?: number;
  readonly height?: number;
  readonly fake?: Partial<Fake>;
  readonly entry?: string;
  readonly colorScheme?: "light" | "dark";
  readonly announce?: (sentence: string) => void;
  /** Leaves the page host as the run gives it: the script that ships, headless. */
  readonly realHost?: boolean;
}

async function openStep2(options: Options = {}) {
  const fake: Fake = {
    state: state(),
    asked: [],
    issued: [],
    claims: [],
    signIns: [],
    word: "make",
    seconds: 600,
    optionsDelay: 0,
    accountDelay: 0,
    stateDown: false,
    ...options.fake,
  };
  const headless = await isHeadless();
  const calls: HostCall[] = [];
  let app: App | undefined;
  const functions = fakeFunctions();
  // The word "gate" (headless only): the page's answer waits until the test gives it with `release`.
  let gate: ((answer: unknown) => void) | null = null;
  const release = (answer: unknown) => {
    gate?.(answer);
    gate = null;
  };
  const handlers = Object.fromEntries(
    Object.entries(functions).map(([name, call]) => [
      name,
      (data: unknown) => {
        calls.push({ name, data, requestsBefore: app?.requests().length ?? -1 });
        const challenge = (data as { options?: { challenge?: string } } | null)?.options?.challenge ?? "";
        if (name === "passkey.create" && challenge.startsWith("gate#")) return new Promise((resolve) => (gate = resolve));
        if (name === "passkey.cancel") release({ outcome: "aborted" });
        return call(data);
      },
    ]),
  );
  app = await open(options.entry ?? ENTRY, {
    platform: "web",
    width: options.width ?? 1440,
    height: options.height ?? 900,
    colorScheme: options.colorScheme ?? "light",
    clock: { time: START },
    host: headless && options.realHost !== true ? { handlers } : undefined,
    modules: options.announce ? ({ nsh: { ...HEADLESS_ONLY.nsh, announce: options.announce } } as never) : undefined,
    network: {
      [`GET ${SETUP_STATE_URL}`]: () => (fake.stateDown ? { error: "offline" } : { body: fake.state, headers: { "x-request-id": ID } }),
      [`POST ${ACCOUNT_OPTIONS_URL}`]: (request: StubRequest) => {
        const body = JSON.parse(request.body ?? "{}") as OptionsBody;
        fake.asked.push(body);
        return (fake.options ?? giveOptions)(body, fake);
      },
      [`POST ${ACCOUNT_URL}`]: (request: StubRequest) => {
        const credential = (JSON.parse(request.body ?? "{}") as { credential: Record<string, unknown> }).credential;
        fake.claims.push(credential);
        return (fake.account ?? claim)(credential, fake);
      },
      [`POST ${CLAIM_URL}`]: () => {
        fake.state = state();
        return { body: { ticket_expires_in_seconds: 1800 }, headers: { "x-request-id": ID, "set-cookie": TICKET_COOKIE } };
      },
      // What the screens after step 2 ask: the sign-in holds options from the moment it shows, and
      // the vault's page asks who is signed in (step F4).
      [`POST ${SIGN_IN_OPTIONS_URL}`]: () => ({
        body: { options: { challenge: "make#sign-in", rpId: "observatory.test" }, expires_in_seconds: 600 },
        headers: { "x-request-id": ID },
      }),
      [`POST ${SIGN_IN_URL}`]: (request: StubRequest) => {
        fake.signIns.push((JSON.parse(request.body ?? "{}") as { credential: Record<string, unknown> }).credential);
        fake.state = state({ claimed: true, claim_ticket: false, signed_in: true, organisation_name: COMPANY });
        return { body: { session_expires_in_seconds: 604800 }, headers: { "x-request-id": ID } };
      },
      [`GET ${ME_URL}`]: () =>
        fake.state.signed_in
          ? { body: { name: NAME, email: EMAIL, organisation_name: COMPANY, roles: ["org_admin"] }, headers: { "x-request-id": ID } }
          : refusal(401, "not_signed_in"),
    } as never,
  });
  await app.waitFor("id:screen-account");
  return { app, fake, calls, headless, release };
}

/** Waits on the test's own clock: no step of the app's, which would wait for it to be quiet. */
const realWait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

/** How long `whileHeld` waits at most for a step, on the test's own clock. */
const HELD_MS = 3000;

/**
 * Takes a step while the faked server holds an answer back, as a route does that gives a promise.
 *
 * A step of nsh/test ends once the app is quiet, and with an answer held back it may not end
 * until the answer comes. Which steps wait so differs: headless it is the step that sent the
 * request, in a browser others too. So the test goes on once `acted` says that the step did its
 * work (the step's end does not say so: the line beside the button takes its words a moment
 * after the press), or, without `acted`, once the step ended; in either case after `HELD_MS` at
 * the latest. The test awaits the step itself once the answer is given: a step that failed fails
 * the test there.
 */
async function whileHeld(step: Promise<unknown>, acted?: () => boolean): Promise<void> {
  let ended = false;
  const mark = () => {
    ended = true;
  };
  step.then(mark, mark);
  const done = acted ?? (() => ended);
  for (let waited = 0; waited < HELD_MS && !done(); waited += 20) await realWait(20);
}

async function fillIn(app: App, given: { name?: string; email?: string; organisation?: string } = {}) {
  await app.type("id:account-name", given.name ?? NAME);
  await app.type("id:account-email", given.email ?? EMAIL);
  await app.type("id:account-organisation", given.organisation ?? COMPANY);
}

/** Lets the typing settle, and waits until the server has given `count` sets of options. */
async function settled(app: App, fake: Fake, count = 1) {
  await app.wait(SETTLE_MS + 50);
  await app.waitUntil(() => fake.asked.length >= count);
  await app.wait(20);
}

/** Opens step 2, fills in the three fields, and waits for the options. */
async function readyStep2(options: Options = {}) {
  const opened = await openStep2(options);
  await fillIn(opened.app);
  await settled(opened.app, opened.fake);
  return opened;
}

const description = (app: App, id: string) => app.accessibility(`id:${id}`)?.description ?? "";

/** What step 1's note says, as a screen reader reads it: a command in it is shown apart, without its backticks. */
const noticeOf = (app: App) => (app.layout("id:setup-code-notice") === null ? "" : app.texts().join(" "));

/** Waits for step 1 with its note, and says whether the note is `sentence`, then the draft's line when `kept`. */
async function step1Says(app: App, sentence: string, kept: boolean): Promise<boolean> {
  await app.waitFor("id:screen-setup-code");
  await app.waitFor("id:setup-code-notice");
  await app.wait(20);
  const expected = plain(kept ? `${sentence} ${words.setupCode.draftKept}` : sentence);
  const said = noticeOf(app).replace(/\s+/g, " ");
  return said.includes(expected);
}

/** Whether the focus is on the screen's heading: Shift+Tab reaches the theme toggle before it. */
async function focusIsOnTheHeading(app: App): Promise<boolean> {
  await app.keyboard.press("shift+Tab");
  await app.keyboard.press("Enter");
  await app.wait(50);
  return app.storage().appearance === "dark";
}

const FIELD_IDS = ["account-name", "account-email", "account-organisation"] as const;

describe("the plan's check", () => {
  test("success: the passkey is made with the options the server holds, the account is created, and the vault's page opens with the company's name, its heading focused", async () => {
    const { app, fake } = await readyStep2();
    await app.press("id:create-passkey");
    await app.waitFor("id:screen-next-step");
    expect(fake.asked).toEqual([{ name: NAME, email: EMAIL, organisation_name: COMPANY }]);
    expect(fake.claims).toHaveLength(1);
    expect(fake.claims[0]!.challenge).toBe(fake.issued.at(-1));
    expect(fake.claims[0]!.call).toBe(1);
    expect(app.texts()).toContain(words.shell.settingUp(COMPANY));
    expect(app.texts()).toContain(words.screens.vault.title);
    expect(await focusIsOnTheHeading(app)).toBe(true);
  });

  test("a cancelled passkey: nothing is lost, the line says so, nothing goes to the server, and a press again makes it with the same options", async () => {
    const { app, fake } = await readyStep2({ fake: { word: "once" } });
    await app.press("id:create-passkey");
    await app.waitFor(`text:${words.account.cancelled}`);
    expect(fake.claims).toEqual([]);
    expect(app.shows("id:account-problem")).toBe(false);
    expect(FIELD_IDS.map((id) => app.value(`id:${id}`))).toEqual([NAME, EMAIL, COMPANY]);
    expect(app.accessibility("id:create-passkey")).toMatchObject({ name: words.account.send, busy: false });
    // The options were not used: the server still holds them, and no new ones are asked for.
    expect(fake.asked).toHaveLength(1);
    await app.press("id:create-passkey");
    await app.waitFor("id:screen-next-step");
    expect(fake.asked).toHaveLength(1);
    expect(fake.claims.map((credential) => [credential.challenge, credential.call])).toEqual([["once#1", 2]]);
  });

  test("a browser without passkeys, at the press: the problem says to open the address in another browser, and the button takes the focus", async () => {
    const { app, fake } = await readyStep2({ fake: { word: "unsupported" } });
    await app.press("id:create-passkey");
    await app.waitFor("id:account-problem");
    expect(app.texts()).toContain(words.account.passkey.unsupported);
    expect(fake.claims).toEqual([]);
    expect(app.accessibility("id:create-passkey")).toMatchObject({ name: words.account.send });
    for (const id of FIELD_IDS) expect(await focusIsIn(app, id)).toBe(false);
    // The browser has none: the app asks the server for no more options.
    await fillIn(app, { name: "!", email: "", organisation: "" });
    await settled(app, fake);
    expect(fake.asked).toHaveLength(1);
  });

  test("a browser without passkeys, or a page without its host: said at once, before anything is typed, and no options are asked for", async () => {
    // In a browser this entry has no page host; headless it has the script that ships, which
    // finds no browser (testing/no-host/NoHostApp.tsx).
    const { app, fake } = await openStep2({ entry: NO_HOST, realHost: true });
    await app.waitFor("id:account-problem");
    expect(app.texts()).toContain(words.account.passkey.unsupported);
    await fillIn(app);
    await app.wait(SETTLE_MS * 3);
    await app.press("id:create-passkey");
    await app.wait(50);
    expect(fake.asked).toEqual([]);
    expect(fake.claims).toEqual([]);
    expect(app.count(`text:${words.account.passkey.unsupported}`)).toBe(1);
  });
});

describe("the screen", () => {
  test("it has the heading, the line, a line that all three fields are needed, three labelled fields, one button, the line beside it and the note", async () => {
    const { app } = await openStep2();
    for (const text of [
      words.screens.account.title,
      words.screens.account.line,
      words.account.allNeeded,
      words.account.nameLabel,
      words.account.emailLabel,
      words.account.emailHint,
      words.account.organisationLabel,
      words.account.send,
      words.account.passkeyNote,
      words.account.emergencyNote,
    ]) {
      expect(app.texts()).toContain(text);
    }
    expect(app.accessibility("id:account-name")?.label).toBe(words.account.nameLabel);
    expect(app.accessibility("id:account-email")?.label).toBe(words.account.emailLabel);
    expect(app.accessibility("id:account-organisation")?.label).toBe(words.account.organisationLabel);
    expect(FIELD_IDS.map((id) => description(app, id))).toEqual(["", words.account.emailHint, ""]);
    expect(app.accessibility("id:create-passkey")).toMatchObject({ role: "button", name: words.account.send, busy: false });
    // One button on the form: the other is the bar's theme toggle.
    expect(app.count("role:button")).toBe(2);
    expect(app.shows("id:account-problem")).toBe(false);
  });

  test("each field takes as many characters as the server does, and no more: 200, 254 and 200", async () => {
    const { app } = await openStep2();
    for (const [id, most] of [
      ["account-name", 200],
      ["account-email", 254],
      ["account-organisation", 200],
    ] as const) {
      await app.type(`id:${id}`, "a".repeat(most + 5));
      expect([id, [...(app.value(`id:${id}`) ?? "")].length]).toEqual([id, most]);
    }
  });

  test("the fields and the button are at least 44 points high, at 390 and at 1440 points wide", async () => {
    for (const width of [390, 1440]) {
      const { app } = await openStep2({ width });
      for (const selector of [...FIELD_IDS.map((id) => `id:${id}`), "id:create-passkey"]) {
        const box = app.layout(selector)!;
        expect([width, selector, box.height >= 44, box.width >= 44]).toEqual([width, selector, true, true]);
      }
    }
  });

  test("the return key takes the name to the email, the email to the company's name, and the company's name presses the button", async () => {
    const { app, fake } = await openStep2();
    await app.type("id:account-name", `${NAME}\n`);
    expect(await focusIsIn(app, "account-email")).toBe(true);
    await app.type("id:account-email", `${EMAIL}\n`);
    expect(await focusIsIn(app, "account-organisation")).toBe(true);
    await app.type("id:account-organisation", COMPANY);
    await settled(app, fake);
    await app.type("id:account-organisation", "\n");
    await app.waitFor("id:screen-next-step");
  });
});

describe("the fields the app can judge itself", () => {
  test("a press with every field empty: each field says what it needs, and the first takes the focus; nothing is asked of the server", async () => {
    const { app, fake } = await openStep2();
    await app.press("id:create-passkey");
    await app.waitFor("id:account-name-error");
    expect(description(app, "account-name")).toBe(words.account.nameMissing);
    expect(description(app, "account-email")).toBe(`${words.account.emailMissing} ${words.account.emailHint}`);
    expect(description(app, "account-organisation")).toBe(words.account.organisationMissing);
    expect(await focusIsIn(app, "account-name")).toBe(true);
    expect(fake.asked).toEqual([]);
  });

  test("an email that is not one yet: only the email says so, and takes the focus", async () => {
    const { app, fake } = await openStep2();
    await fillIn(app, { email: "ada@northwind" });
    await app.wait(SETTLE_MS * 2);
    expect(fake.asked).toEqual([]);
    await app.press("id:create-passkey");
    await app.waitFor("id:account-email-error");
    expect(app.shows("id:account-name-error")).toBe(false);
    expect(app.shows("id:account-organisation-error")).toBe(false);
    expect(await focusIsIn(app, "account-email")).toBe(true);
  });

  test("a field's error goes once the field changes, and the options are asked for", async () => {
    const { app, fake } = await openStep2();
    await fillIn(app, { email: "ada" });
    await app.press("id:create-passkey");
    await app.waitFor("id:account-email-error");
    await app.type("id:account-email", "@northwind.example");
    expect(app.shows("id:account-email-error")).toBe(false);
    await settled(app, fake);
    expect(fake.asked.at(-1)!.email).toBe(EMAIL);
  });

  test("names with characters a person cannot see, and white space at the ends, go to the server as typed: the server judges them", async () => {
    const { app, fake } = await openStep2();
    const hidden = `${NAME}${String.fromCodePoint(0x200b)}`;
    const company = `  ${COMPANY}${String.fromCodePoint(0xfeff)}`;
    await fillIn(app, { name: hidden, organisation: company });
    await settled(app, fake);
    expect(fake.asked).toEqual([{ name: hidden, email: EMAIL, organisation_name: company }]);
  });
});

describe("the fields the server refuses", () => {
  const CASES: [string, string][] = [
    ["name_malformed", "account-name"],
    ["email_malformed", "account-email"],
    ["organisation_name_malformed", "account-organisation"],
  ];

  for (const [code, id] of CASES) {
    test(`${code}: the error stands with its field, which keeps its text; the press takes the focus there and makes no passkey`, async () => {
      const { app, fake } = await openStep2({ fake: { options: refuse(code) } });
      await fillIn(app);
      await settled(app, fake);
      await app.waitFor(`id:${id}-error`);
      const sentence = errorSentences[code as keyof typeof errorSentences];
      expect(description(app, id).startsWith(sentence)).toBe(true);
      // Shown while the person types, and told at the press: the focus stays where it was.
      expect(await focusIsIn(app, "account-organisation")).toBe(true);
      await app.press("id:create-passkey");
      await app.wait(50);
      expect(await focusIsIn(app, id)).toBe(true);
      expect(fake.claims).toEqual([]);
      expect(FIELD_IDS.map((field) => app.value(`id:${field}`))).toEqual([NAME, EMAIL, COMPANY]);
      // The same fields are not sent again: the server judged them.
      expect(fake.asked).toHaveLength(1);
    });
  }
});

describe("a refused field typed back to the refused text", () => {
  test("the error stands above the field again, and the press takes the focus there and sends nothing", async () => {
    const { app, fake } = await openStep2({ fake: { options: refuse("email_malformed") } });
    await fillIn(app);
    await settled(app, fake);
    await app.waitFor("id:account-email-error");
    // One more character and its undoing: the error goes with the change, and the text is the refused one again.
    await app.type("id:account-email", "x");
    await app.waitFor("id:account-email-error", { state: "gone" });
    await app.keyboard.press("Backspace");
    expect(app.value("id:account-email")).toBe(EMAIL);
    await app.press("id:create-passkey");
    await app.waitFor("id:account-email-error");
    expect(description(app, "account-email").startsWith(errorSentences.email_malformed)).toBe(true);
    expect(await focusIsIn(app, "account-email")).toBe(true);
    expect(app.accessibility("id:create-passkey")).toMatchObject({ name: words.account.send, busy: false });
    expect(app.texts()).not.toContain(words.account.preparing);
    expect(fake.asked).toHaveLength(1);
  });
});

describe("the options, fetched before the press", () => {
  test("asked for once the three fields pass the app's checks, once the typing settles: not for each key", async () => {
    const { app, fake } = await openStep2();
    await app.type("id:account-name", NAME);
    await app.type("id:account-email", "ada@north");
    await app.wait(SETTLE_MS * 2);
    expect(fake.asked).toEqual([]);
    await app.type("id:account-email", "wind.example");
    await app.type("id:account-organisation", COMPANY);
    await app.wait(SETTLE_MS / 2);
    expect(fake.asked).toEqual([]);
    await settled(app, fake);
    expect(fake.asked).toEqual([{ name: NAME, email: EMAIL, organisation_name: COMPANY }]);
  });

  test("leaving a field asks at once, without waiting for the typing to settle", async () => {
    const { app, fake } = await openStep2();
    await fillIn(app);
    await app.keyboard.press("Tab");
    await app.wait(30);
    expect(fake.asked).toHaveLength(1);
  });

  test("asked for again after a change, and the press then makes the passkey with the new options", async () => {
    const { app, fake } = await readyStep2();
    await app.type("id:account-organisation", " Ltd");
    await settled(app, fake, 2);
    expect(fake.asked.at(-1)!.organisation_name).toBe(`${COMPANY} Ltd`);
    await app.press("id:create-passkey");
    await app.waitFor("id:screen-next-step");
    expect(fake.claims.map((credential) => credential.challenge)).toEqual(["make#2"]);
    expect(app.texts()).toContain(words.shell.settingUp(`${COMPANY} Ltd`));
  });

  test("one request at a time: a change while one runs waits for its answer, and that answer, for fields that changed, is dropped", async () => {
    // The test gives each answer itself, when it says so. (Until 2026-12-02 the answers came after
    // a route's `delay` of 1000 ms. Headless that runs on the app's clock, which the test moves; in
    // a browser it is real time, and the typing below takes longer, so the first answer had come
    // and the second request was rightly out when the test looked.)
    const answers: (() => void)[] = [];
    const whenTold = (body: OptionsBody, given: Fake) => {
      // The server makes the options as it is asked: from then on it holds these, and no others.
      const answer = giveOptions(body, given);
      return new Promise((resolve) => answers.push(() => resolve(answer)));
    };
    const { app, fake } = await openStep2({ fake: { options: whenTold } });
    await fillIn(app);
    // The steps taken while an answer is held back. They are awaited once both answers are given:
    // from the first answer on the second request runs, and a step may wait for that one too.
    const steps: Promise<unknown>[] = [];
    const held = (step: Promise<unknown>, acted?: () => boolean) => {
      steps.push(step);
      return whileHeld(step, acted);
    };
    await held(app.wait(SETTLE_MS + 50), () => fake.asked.length === 1);
    expect(fake.asked).toHaveLength(1);
    await held(app.type("id:account-name", " King"), () => app.value("id:account-name") === `${NAME} King`);
    expect(app.value("id:account-name")).toBe(`${NAME} King`);
    // The typing settles on the app's clock, which this step moves at once.
    await held(app.wait(SETTLE_MS + 100));
    await realWait(100);
    // The first answer has not come: the second request waits for it.
    expect(fake.asked).toHaveLength(1);
    answers[0]!();
    await held(
      app.waitUntil(() => fake.asked.length === 2),
      () => fake.asked.length === 2,
    );
    expect(fake.asked).toHaveLength(2);
    expect(fake.asked[1]!.name).toBe(`${NAME} King`);
    // Between the two answers the app holds no options: a press asks and waits, and makes no passkey.
    await held(app.press("id:create-passkey"), () => app.texts().includes(words.account.preparing));
    expect(fake.claims).toEqual([]);
    expect(app.texts()).toContain(words.account.preparing);
    // The press sent no request of its own: it waits for the one that runs.
    expect(fake.asked).toHaveLength(2);
    answers[1]!();
    await Promise.all(steps);
    await app.waitFor(`text:${words.account.ready}`, { timeout: 5000 });
    await app.press("id:create-passkey");
    await app.waitFor("id:screen-next-step");
    expect(fake.claims.map((credential) => credential.challenge)).toEqual(["make#2"]);
  });

  test("a change and its undoing before the next request: the options held still fit, and are used", async () => {
    const { app, fake } = await readyStep2();
    await app.type("id:account-name", "x");
    await app.keyboard.press("Backspace");
    await app.press("id:create-passkey");
    await app.waitFor("id:screen-next-step");
    expect(fake.asked).toHaveLength(1);
  });

  test("a press before the options came: no passkey yet, the line says they are being got ready, then that it can be made; the next press makes it", async () => {
    const { app, fake } = await openStep2({ fake: { optionsDelay: 300 } });
    await fillIn(app);
    await app.press("id:create-passkey");
    expect(app.accessibility("id:create-passkey")).toMatchObject({ name: words.account.send, busy: true });
    expect(app.texts()).toContain(words.account.preparing);
    await app.waitFor(`text:${words.account.ready}`, { timeout: 5000 });
    expect(app.accessibility("id:create-passkey")).toMatchObject({ busy: false });
    expect(fake.claims).toEqual([]);
    expect(fake.asked).toHaveLength(1);
    await app.press("id:create-passkey");
    await app.waitFor("id:screen-next-step");
  });

  test("new options before the held ones come within 300 seconds of their end, and the press uses the new ones", async () => {
    const { app, fake } = await readyStep2();
    await app.clock!.runFor(299_000);
    expect(fake.asked).toHaveLength(1);
    await app.clock!.runFor(2000);
    await app.waitUntil(() => fake.asked.length === 2);
    await app.press("id:create-passkey");
    await app.waitFor("id:screen-next-step");
    expect(fake.claims.map((credential) => credential.challenge)).toEqual(["make#2"]);
  });

  test("after the computer slept, by the wall clock, the held options are not used: the press asks for new ones", async () => {
    const { app, fake } = await readyStep2();
    // The page's own clock stops while a computer sleeps; the wall clock goes on.
    app.clock!.setSystemTime(START + 400_000);
    await app.press("id:create-passkey");
    expect(fake.claims).toEqual([]);
    await app.waitFor(`text:${words.account.ready}`, { timeout: 5000 });
    expect(fake.asked).toHaveLength(2);
    await app.press("id:create-passkey");
    await app.waitFor("id:screen-next-step");
    expect(fake.claims.map((credential) => credential.challenge)).toEqual(["make#2"]);
  });

  test("options that come with 300 seconds or fewer cannot be used: step 1 says why, and keeps what was typed", async () => {
    const { app, fake } = await openStep2({ fake: { seconds: 300 } });
    await fillIn(app);
    await settled(app, fake);
    expect(await step1Says(app, words.account.ending, true)).toBe(true);
    expect(fake.claims).toEqual([]);
    // The code gives a new ticket, of 30 minutes.
    fake.seconds = 600;
    await app.type("id:setup-code", `${CODE}\n`);
    await app.waitFor("id:screen-account");
    expect(FIELD_IDS.map((id) => app.value(`id:${id}`))).toEqual([NAME, EMAIL, COMPANY]);
  });

  test("a server that cannot be reached, while the person types: the problem is shown, not told; Try again asks again", async () => {
    const { app, fake } = await openStep2({ fake: { options: inTurn(() => ({ error: "offline" }), giveOptions) } });
    await fillIn(app);
    await settled(app, fake);
    await app.waitFor("id:account-problem");
    expect(app.texts()).toContain(words.problems.unreachable);
    expect(await focusIsIn(app, "account-organisation")).toBe(true);
    expect(app.accessibility("id:create-passkey")).toMatchObject({ name: words.problems.retry });
    await app.press("id:create-passkey");
    await app.waitFor(`text:${words.account.ready}`, { timeout: 5000 });
    expect(app.shows("id:account-problem")).toBe(false);
    expect(fake.claims).toEqual([]);
    await app.press("id:create-passkey");
    await app.waitFor("id:screen-next-step");
  });
});

describe("the press", () => {
  test("(headless only) the press calls the page host script before anything else: no request between the press and the call, and the options as the server gave them", async () => {
    const { app, fake, calls, headless } = await readyStep2();
    if (!headless) return console.log("skipped with --target: only a headless run takes the handlers that record the calls");
    const before = app.requests().length;
    await app.press("id:create-passkey");
    await app.waitFor("id:screen-next-step");
    const creates = calls.filter((call) => call.name === "passkey.create");
    expect(creates).toHaveLength(1);
    expect(creates[0]!.requestsBefore).toBe(before);
    expect((creates[0]!.data as { options: { challenge: string } }).options.challenge).toBe(fake.issued[0]);
    expect(Object.keys(creates[0]!.data as object)).toEqual(["options"]);
    // The claim is the request that follows the call; the vault's page then asks who is signed in.
    await app.waitFor("id:signed-in-as");
    expect(app.requests().slice(before).map((request) => `${request.method} ${request.url}`)).toEqual([
      `POST ${ACCOUNT_URL}`,
      `GET ${SETUP_STATE_URL}`,
      `GET ${ME_URL}`,
    ]);
  });

  test("(headless only) while the browser makes the passkey: the fields are read-only, the button waits, the line says so, and another press does nothing", async () => {
    const { app, fake, calls, headless, release } = await readyStep2({ fake: { word: "gate" } });
    if (!headless) return console.log("skipped with --target: only a headless run takes handlers the test can hold open");
    // A step waits until the app is quiet, which it is not while the page host has not answered:
    // the press is not awaited until the test answers for the page.
    const first = app.press("id:create-passkey");
    await realWait(50);
    expect(app.accessibility("id:create-passkey")).toMatchObject({ name: words.account.waiting, busy: true });
    expect(app.texts()).toContain(words.account.makingPasskey);
    for (const id of FIELD_IDS) expect([id, app.enabled(`id:${id}`)]).toEqual([id, false]);
    const second = app.press("id:create-passkey");
    await realWait(50);
    release({ outcome: "cancelled" });
    await first;
    await second;
    // One call of the page, and no new options while the prompt was open: the server kept the ones in use.
    expect(calls.filter((call) => call.name === "passkey.create")).toHaveLength(1);
    expect(fake.asked).toHaveLength(1);
    expect(fake.claims).toEqual([]);
  });

  test("a double press: one passkey and one claim", async () => {
    const { app, fake } = await readyStep2({ fake: { accountDelay: 500 } });
    await app.press("id:create-passkey");
    await app.press("id:create-passkey");
    expect(app.accessibility("id:create-passkey")).toMatchObject({ name: words.account.creating, busy: true });
    expect(app.texts()).toContain(words.account.creatingAccount);
    await app.waitFor("id:screen-next-step");
    expect(fake.claims).toHaveLength(1);
    expect(fake.claims[0]!.call).toBe(1);
  });
});

describe("what the browser says instead of a passkey", () => {
  const CASES: [string, string, boolean][] = [
    ["exists", words.account.passkey.exists, true],
    ["unsuitable", words.account.passkey.unsuitable, true],
    ["failed", words.account.passkey.failed, true],
    ["security", words.account.passkey.security, false],
    ["junk", words.account.passkey.failed, true],
    ["throw", words.account.passkey.failed, true],
  ];

  for (const [word, sentence, retry] of CASES) {
    test(`${word}: the problem under the fields, the button ${retry ? "reads Try again" : "keeps its words, as trying again cannot help"}, takes the focus, and nothing goes to the server`, async () => {
      const { app, fake } = await readyStep2({ fake: { word } });
      await app.press("id:create-passkey");
      await app.waitFor("id:account-problem");
      expect(app.texts()).toContain(sentence);
      // The button's hint, the problem, is not in the test's accessibility tree: checked in Chrome.
      expect(app.accessibility("id:create-passkey")).toMatchObject({ name: retry ? words.problems.retry : words.account.send, busy: false });
      for (const id of FIELD_IDS) expect(await focusIsIn(app, id)).toBe(false);
      expect(fake.claims).toEqual([]);
      expect(fake.asked).toHaveLength(1);
    });
  }
});

describe("the server's answers to the claim", () => {
  // `busy` is any route's answer to a lock it could not get: its sentence says to press Try again, and so does the button.
  for (const code of ["passkey_expired", "passkey_refused", "passkey_not_discoverable", "passkey_busy", "busy"]) {
    test(`${code}: the problem with Try again, new options at once, and Try again makes the passkey with them`, async () => {
      const { app, fake } = await readyStep2({ fake: { account: inTurn(refuse(code), claim) } });
      await app.press("id:create-passkey");
      await app.waitFor("id:account-problem");
      expect(app.texts()).toContain(errorSentences[code as keyof typeof errorSentences]);
      expect(app.texts()).toContain(ID);
      await app.waitUntil(() => fake.asked.length === 2);
      expect(app.accessibility("id:create-passkey")).toMatchObject({ name: words.problems.retry, busy: false });
      await app.press("id:create-passkey");
      await app.waitFor("id:screen-next-step");
      expect(fake.claims.map((credential) => credential.challenge)).toEqual(["make#1", "make#2"]);
    });
  }

  for (const [kind, answer, sentence] of [
    ["no answer", () => ({ error: "offline" }), words.problems.unreachable],
    ["an answer that cannot be read", () => ({ status: 502, body: "<html>" }), words.problems.unreadable],
    ["not_ready", refuse("not_ready"), errorSentences.not_ready],
    ["internal", refuse("internal"), errorSentences.internal],
    ["timeout", refuse("timeout"), errorSentences.timeout],
  ] as const) {
    test(`${kind}: the problem with Try again, and new options at once`, async () => {
      const { app, fake } = await readyStep2({ fake: { account: answer } });
      await app.press("id:create-passkey");
      await app.waitFor("id:account-problem");
      expect(app.texts()).toContain(sentence);
      await app.waitUntil(() => fake.asked.length === 2);
      expect(app.accessibility("id:create-passkey")).toMatchObject({ name: words.problems.retry });
    });
  }

  test("no answer, but the claim went through: the new options say so (claimed_by_you), and the sign-in says the account exists and the passkey is its only way in", async () => {
    const { app, fake } = await readyStep2({
      fake: {
        account: () => ({ error: "offline" }),
        options: inTurn(giveOptions, (_body, given) => {
          given.state = state({ claimed: true, claim_ticket: false });
          return refusal(409, "claimed_by_you");
        }),
      },
    });
    await app.press("id:create-passkey");
    await app.waitFor("id:screen-sign-in");
    await app.waitFor(`text:${words.screens.signIn.createdNotSignedIn}`);
    expect(await focusIsOnTheHeading(app)).toBe(true);
    expect(fake.claims).toHaveLength(1);
  });

  for (const [code, retry] of [
    ["wrong_host", false],
    ["wrong_origin", false],
    ["bad_request", false],
    ["teapot", false],
  ] as const) {
    test(`${code}: its sentence, and the button keeps its words, as trying again cannot help`, async () => {
      const { app } = await readyStep2({ fake: { account: refuse(code) } });
      await app.press("id:create-passkey");
      await app.waitFor("id:account-problem");
      expect(app.texts()).toContain(code === "teapot" ? unknownErrorSentence : errorSentences[code]);
      expect(app.accessibility("id:create-passkey")).toMatchObject({ name: retry ? words.problems.retry : words.account.send });
    });
  }

  test("already_claimed: the sign-in, which says another page made the first account", async () => {
    const { app, fake } = await readyStep2({
      fake: {
        account: (_credential, given) => {
          given.state = state({ claimed: true, claim_ticket: false });
          return refusal(409, "already_claimed");
        },
      },
    });
    await app.press("id:create-passkey");
    await app.waitFor("id:screen-sign-in");
    await app.waitFor(`text:${words.screens.signIn.claimedFirst}`);
    expect(fake.claims).toHaveLength(1);
  });

  test("claimed_by_you: the sign-in, which says the account was created, and signs in with the passkey just made", async () => {
    const { app, fake } = await readyStep2({
      fake: {
        account: (_credential, given) => {
          given.state = state({ claimed: true, claim_ticket: false });
          return refusal(409, "claimed_by_you");
        },
      },
    });
    await app.press("id:create-passkey");
    await app.waitFor(`text:${words.screens.signIn.createdNotSignedIn}`);
    expect(words.screens.signIn.createdNotSignedIn).toContain("Sign in with the passkey you just made");
    // The sign-in under the note is built since step F4: the press signs the person in.
    await app.waitUntil(() => app.requests().some((request) => request.url === SIGN_IN_OPTIONS_URL));
    await app.wait(20);
    await app.press("id:sign-in");
    await app.waitFor("id:screen-next-step");
    expect(fake.signIns.map((credential) => credential.challenge)).toEqual(["make#sign-in"]);
    // The line comes with the server's answer: in a browser (`--target web`) a moment after the page.
    await app.waitFor("id:signed-in-as");
    expect(app.texts()).toContain(words.signedIn.as(NAME, EMAIL));
  });

  test("the account was made but the browser kept no session: the sign-in says the account exists", async () => {
    const { app, fake } = await readyStep2({
      fake: {
        account: (credential, given) => {
          claim(credential, given);
          given.state = state({ claimed: true, claim_ticket: false });
          return { body: { session_expires_in_seconds: 604800 } };
        },
      },
    });
    await app.press("id:create-passkey");
    await app.waitFor(`text:${words.screens.signIn.createdNotSignedIn}`);
    expect(fake.claims).toHaveLength(1);
  });
});

describe("back to step 1", () => {
  for (const [code, where] of [
    ["claim_ticket_expired", "the options"],
    ["setup_code_expired", "the options"],
    ["claim_ticket_expired", "the claim"],
    ["setup_code_expired", "the claim"],
  ] as const) {
    test(`${code}, answered to ${where}: step 1 says why, its heading takes the focus, and after the code step 2 has what was typed`, async () => {
      const fake: Partial<Fake> =
        where === "the options" ? { options: inTurn(refuse(code), giveOptions) } : { account: inTurn(refuse(code), claim) };
      const { app } = await openStep2({ fake });
      await fillIn(app);
      await app.wait(SETTLE_MS + 50);
      if (where === "the claim") await app.press("id:create-passkey");
      expect(await step1Says(app, errorSentences[code], true)).toBe(true);
      expect(await focusIsOnTheHeading(app)).toBe(true);
      await app.type("id:setup-code", `${CODE}\n`);
      await app.waitFor("id:screen-account");
      expect(FIELD_IDS.map((id) => app.value(`id:${id}`))).toEqual([NAME, EMAIL, COMPANY]);
    });
  }

  test("what was typed is kept 15 minutes at most: after them step 2 opens empty", async () => {
    const { app } = await openStep2({ fake: { options: inTurn(refuse("claim_ticket_expired"), giveOptions) } });
    await fillIn(app);
    await app.wait(SETTLE_MS + 50);
    await app.waitFor("id:screen-setup-code");
    await app.clock!.fastForward(DRAFT_KEPT_MS + 1000);
    await app.type("id:setup-code", `${CODE}\n`);
    await app.waitFor("id:screen-account");
    expect(FIELD_IDS.map((id) => app.value(`id:${id}`))).toEqual(["", "", ""]);
  });

  test("(headless only) the page comes back to step 1 by the server's word, after the ticket's 30 minutes: step 1 says why, and keeps what was typed", async () => {
    const { app, fake, headless } = await openStep2();
    if (!headless) return console.log("skipped with --target: only a headless run moves the page to the background");
    await fillIn(app, { organisation: "North" });
    fake.state = state({ claim_ticket: false });
    await app.setLifecycle("background");
    await app.setLifecycle("active");
    expect(await step1Says(app, errorSentences.claim_ticket_expired, true)).toBe(true);
    await app.type("id:setup-code", `${CODE}\n`);
    await app.waitFor("id:screen-account");
    expect(FIELD_IDS.map((id) => app.value(`id:${id}`))).toEqual([NAME, EMAIL, "North"]);
  });

  test("(headless only) a landing on the sign-in drops what was typed at once", async () => {
    const { app, fake, headless } = await openStep2({ fake: { options: inTurn(refuse("claim_ticket_expired"), giveOptions) } });
    if (!headless) return console.log("skipped with --target: only a headless run moves the page to the background");
    await fillIn(app);
    await app.wait(SETTLE_MS + 50);
    await app.waitFor("id:screen-setup-code");
    // Someone else claimed the install meanwhile: the page comes back on the sign-in.
    fake.state = state({ claimed: true, claim_ticket: false });
    await app.setLifecycle("background");
    await app.setLifecycle("active");
    await app.waitFor("id:screen-sign-in");
    // And were the install not claimed after all, step 2 would open empty.
    fake.state = state();
    await app.setLifecycle("background");
    await app.setLifecycle("active");
    await app.waitFor("id:screen-account");
    expect(FIELD_IDS.map((id) => app.value(`id:${id}`))).toEqual(["", "", ""]);
  });
});

describe("the page shown again", () => {
  const SKIPPED = "skipped with --target: only a headless run moves the page to the background";

  test("(headless only) the server cannot be reached as the page comes back, or as the computer wakes: step 2 stays as it is, with what was typed", async () => {
    const { app, fake, headless } = await readyStep2();
    if (!headless) return console.log(SKIPPED);
    const asks = () => app.requests().filter((request) => request.url === SETUP_STATE_URL).length;
    fake.stateDown = true;
    let before = asks();
    await app.setLifecycle("background");
    await app.setLifecycle("active");
    await app.waitUntil(() => asks() > before);
    await app.wait(100);
    expect(app.shows("id:screen-account")).toBe(true);
    expect(app.shows("id:screen-problem")).toBe(false);
    expect(FIELD_IDS.map((id) => app.value(`id:${id}`))).toEqual([NAME, EMAIL, COMPANY]);
    before = asks();
    await app.wake();
    await app.waitUntil(() => asks() > before);
    await app.wait(100);
    expect(app.shows("id:screen-account")).toBe(true);
    expect(FIELD_IDS.map((id) => app.value(`id:${id}`))).toEqual([NAME, EMAIL, COMPANY]);
    // The options held are still the server's: the press makes the passkey with them.
    fake.stateDown = false;
    await app.press("id:create-passkey");
    await app.waitFor("id:screen-next-step");
    expect(fake.claims.map((credential) => credential.challenge)).toEqual(["make#1"]);
  });

  test("(headless only) step 2 gives way to the problem screen: Try again opens it with what was typed", async () => {
    const { app, fake, headless } = await readyStep2();
    if (!headless) return console.log(SKIPPED);
    // An answer that does not fit together: signed in, with step 2 named as next.
    fake.state = state({ claimed: true, claim_ticket: false, signed_in: true, next_step: "account" });
    await app.setLifecycle("background");
    await app.setLifecycle("active");
    await app.waitFor("id:problem-first-steps-missing");
    fake.state = state();
    await app.press("id:retry");
    await app.waitFor("id:screen-account");
    expect(FIELD_IDS.map((id) => app.value(`id:${id}`))).toEqual([NAME, EMAIL, COMPANY]);
  });

  test("(headless only) step 2 gives way to the problem screen, and step 1 comes after it: step 1 says why, and that what was typed is kept", async () => {
    const { app, fake, headless } = await readyStep2();
    if (!headless) return console.log(SKIPPED);
    fake.state = state({ claimed: true, claim_ticket: false, signed_in: true, next_step: "account" });
    await app.setLifecycle("background");
    await app.setLifecycle("active");
    await app.waitFor("id:problem-first-steps-missing");
    fake.state = state({ claim_ticket: false });
    await app.press("id:retry");
    expect(await step1Says(app, errorSentences.claim_ticket_expired, true)).toBe(true);
    await app.type("id:setup-code", `${CODE}\n`);
    await app.waitFor("id:screen-account");
    expect(FIELD_IDS.map((id) => app.value(`id:${id}`))).toEqual([NAME, EMAIL, COMPANY]);
  });

  test("(headless only) step 1's note stays when the page is shown again: why the person is there, and that what they typed is kept", async () => {
    const { app, fake, headless } = await openStep2({ fake: { options: inTurn(refuse("setup_code_expired"), giveOptions) } });
    if (!headless) return console.log(SKIPPED);
    await fillIn(app);
    await app.wait(SETTLE_MS + 50);
    expect(await step1Says(app, errorSentences.setup_code_expired, true)).toBe(true);
    fake.state = state({ claim_ticket: false });
    const asks = () => app.requests().filter((request) => request.url === SETUP_STATE_URL).length;
    const before = asks();
    await app.setLifecycle("background");
    await app.setLifecycle("active");
    await app.waitUntil(() => asks() > before);
    await app.wait(50);
    expect(await step1Says(app, errorSentences.setup_code_expired, true)).toBe(true);
    await app.type("id:setup-code", `${CODE}\n`);
    await app.waitFor("id:screen-account");
    expect(FIELD_IDS.map((id) => app.value(`id:${id}`))).toEqual([NAME, EMAIL, COMPANY]);
  });

  test("(headless only) step 2 sends the person back to step 1 while the page is hidden: the note is there when they return", async () => {
    const { app, fake, headless } = await openStep2({ fake: { options: inTurn(refuse("claim_ticket_expired"), giveOptions) } });
    if (!headless) return console.log(SKIPPED);
    await fillIn(app);
    fake.state = state({ claim_ticket: false });
    await app.setLifecycle("background");
    // The typing settles, the options are asked for, and the server's answer sends the person back.
    await app.wait(SETTLE_MS + 50);
    await app.waitFor("id:screen-setup-code");
    const asks = () => app.requests().filter((request) => request.url === SETUP_STATE_URL).length;
    const before = asks();
    await app.setLifecycle("active");
    await app.waitUntil(() => asks() > before);
    await app.wait(50);
    expect(await step1Says(app, errorSentences.claim_ticket_expired, true)).toBe(true);
  });

  test("(headless only) the sign-in's note stays when the page is shown again: the account exists, and the passkey is its only way in", async () => {
    const { app, headless } = await readyStep2({
      fake: {
        account: (_credential, given) => {
          given.state = state({ claimed: true, claim_ticket: false });
          return refusal(409, "claimed_by_you");
        },
      },
    });
    if (!headless) return console.log(SKIPPED);
    await app.press("id:create-passkey");
    await app.waitFor(`text:${words.screens.signIn.createdNotSignedIn}`);
    const asks = () => app.requests().filter((request) => request.url === SETUP_STATE_URL).length;
    const before = asks();
    await app.setLifecycle("background");
    await app.setLifecycle("active");
    await app.waitUntil(() => asks() > before);
    await app.wait(50);
    expect(app.shows("id:screen-sign-in")).toBe(true);
    expect(app.texts()).toContain(words.screens.signIn.createdNotSignedIn);
  });
});

describe("what a screen reader hears", () => {
  async function withAnnouncements(fake: Partial<Fake>) {
    const said: string[] = [];
    const opened = await openStep2({ fake, announce: (sentence) => void said.push(sentence) }).catch((error: { code?: string }) => {
      if (error.code !== "ERR_NSH_TEST_UNSUPPORTED") throw error;
      return null;
    });
    return { opened, said: () => said.filter((sentence) => sentence !== ""), all: said };
  }

  test("(headless only) a problem after a click, with the focus in a field, is not announced: the focus moves to the button, which reads it", async () => {
    const { opened, said } = await withAnnouncements({ word: "failed" });
    if (opened === null) return console.log("skipped with --target: only a headless run takes a stand-in for announce");
    const { app, fake } = opened;
    await fillIn(app);
    await settled(app, fake);
    await app.press("id:create-passkey");
    await app.waitFor("id:account-problem");
    await app.wait(50);
    expect(said()).toEqual([]);
  });

  test("(headless only) a field's error after the return key in that field is announced once, as the focus is there already", async () => {
    const { opened, said } = await withAnnouncements({ options: refuse("organisation_name_malformed") });
    if (opened === null) return console.log("skipped with --target: only a headless run takes a stand-in for announce");
    const { app, fake } = opened;
    await fillIn(app);
    await settled(app, fake);
    await app.type("id:account-organisation", "\n");
    await app.wait(50);
    expect(said()).toEqual([plain(errorSentences.organisation_name_malformed)]);
  });

  test("(headless only) what was announced is emptied once the next screen opens", async () => {
    const { opened, all } = await withAnnouncements({ options: inTurn(refuse("organisation_name_malformed"), giveOptions) });
    if (opened === null) return console.log("skipped with --target: only a headless run takes a stand-in for announce");
    const { app, fake } = opened;
    await fillIn(app);
    await settled(app, fake);
    await app.type("id:account-organisation", "\n");
    await app.type("id:account-organisation", " Ltd");
    await settled(app, fake, 2);
    await app.type("id:account-organisation", "\n");
    await app.waitFor("id:screen-next-step");
    expect(all.at(-1)).toBe("");
  });
});

describe("the screen going away", () => {
  test("(headless only) mid-prompt, as the page comes back and the install is claimed elsewhere: the prompt stays open, nothing is asked, and the claim's answer says what comes next", async () => {
    const { app, fake, calls, headless, release } = await readyStep2({ fake: { word: "gate", account: refuse("already_claimed") } });
    if (!headless) return console.log("skipped with --target: only a headless run moves the page to the background");
    // No step resolves while the page host has not answered: none is awaited until the test
    // answers for the page.
    const asks = () => app.requests().filter((request) => request.url === SETUP_STATE_URL).length;
    const before = asks();
    const pressing = app.press("id:create-passkey");
    await realWait(50);
    fake.state = state({ claimed: true, claim_ticket: false });
    const hidden = app.setLifecycle("background");
    await realWait(20);
    const shown = app.setLifecycle("active");
    await realWait(50);
    expect(app.shows("id:screen-account")).toBe(true);
    expect(app.accessibility("id:create-passkey")).toMatchObject({ name: words.account.waiting, busy: true });
    expect(asks()).toBe(before);
    expect(calls.map((call) => call.name)).toEqual(["passkey.supported", "passkey.create"]);
    release({ outcome: "created", credential: { id: "fake-1", type: "public-key", challenge: fake.issued[0] } });
    await Promise.all([pressing, hidden, shown]);
    await app.waitFor("id:screen-sign-in");
    await app.waitFor(`text:${words.screens.signIn.claimedFirst}`);
    expect(fake.claims).toHaveLength(1);
    // The prompt was never closed by the app, and one passkey was asked of the page.
    expect(calls.map((call) => call.name).filter((name) => name !== "passkey.supported")).toEqual(["passkey.create"]);
  });

  test("(headless only) while the server creates the account, as the page comes back: the claim is not ended, and its answer says what comes next", async () => {
    const { app, fake, headless } = await readyStep2({
      fake: {
        // The server has made the account, and its answer, with the session, is still on its way:
        // asked now, it says the install is claimed and this browser is not signed in.
        account: (_credential, given) => {
          given.state = state({ claimed: true, claim_ticket: false });
          return { body: { session_expires_in_seconds: 604800 }, headers: { "x-request-id": ID }, delay: 400 };
        },
      },
    });
    if (!headless) return console.log("skipped with --target: only a headless run moves the page to the background");
    const asks = () => app.requests().filter((request) => request.url === SETUP_STATE_URL).length;
    const before = asks();
    await app.press("id:create-passkey");
    expect(app.accessibility("id:create-passkey")).toMatchObject({ name: words.account.creating, busy: true });
    await app.setLifecycle("background");
    await app.setLifecycle("active");
    await app.wait(50);
    expect(app.shows("id:screen-account")).toBe(true);
    expect(asks()).toBe(before);
    // The claim's answer came: step 2 asks where setup stands, and the sign-in says the account exists.
    await app.waitFor(`text:${words.screens.signIn.createdNotSignedIn}`);
    expect(fake.claims).toHaveLength(1);
  });

  test("(headless only) while the options are asked for: their answer changes nothing once the screen is gone", async () => {
    const { app, fake, headless } = await openStep2({ fake: { optionsDelay: 500 } });
    if (!headless) return console.log("skipped with --target: only a headless run moves the page to the background");
    await fillIn(app);
    await app.wait(SETTLE_MS + 50);
    fake.state = state({ claimed: true, claim_ticket: false });
    await app.setLifecycle("background");
    await app.setLifecycle("active");
    await app.waitFor("id:screen-sign-in");
    await app.wait(800);
    expect(app.shows("id:screen-sign-in")).toBe(true);
    expect(fake.asked).toHaveLength(1);
  });
});

describe("what is kept", () => {
  test("nothing of the three fields or the passkey stays: not in the page's storage, an address or its texts", async () => {
    const { app, fake } = await readyStep2();
    await app.press("id:create-passkey");
    await app.waitFor("id:screen-next-step");
    expect(Object.keys(app.storage()).filter((key) => key !== "appearance")).toEqual([]);
    for (const value of Object.values(app.storage())) for (const typed of [NAME, EMAIL, "fake-1"]) expect(value.includes(typed)).toBe(false);
    for (const request of app.requests()) {
      for (const typed of [NAME, EMAIL, COMPANY, encodeURIComponent(EMAIL), "fake-1"]) expect(request.url.includes(typed)).toBe(false);
    }
    // The company's name is in the bar, as the server says for a signed-in browser, and the name
    // and the email in the line that says who is signed in, as the server says; the rest is nowhere.
    await app.waitFor("id:signed-in-as");
    const signedInAs = words.signedIn.as(NAME, EMAIL);
    expect(app.texts()).toContain(signedInAs);
    for (const text of app.texts().filter((shown) => shown !== signedInAs)) for (const typed of [NAME, EMAIL]) expect(text.includes(typed)).toBe(false);
    // The fields went with the request for options, and the passkey with the claim, each once.
    expect(app.requests().filter((request) => request.body?.includes(EMAIL))).toHaveLength(1);
    expect(app.requests().filter((request) => request.body?.includes("fake-1"))).toHaveLength(1);
    expect(fake.claims).toHaveLength(1);
  });
});

describe("at 390 points wide", () => {
  /** A page tall enough that no text is below the fold, which the layout reports as clipped by the scroll view. */
  const TALL = 2400;
  const LONG_COMPANY = "Northwind Freight and Logistics of the Eastern Seaboard, ".repeat(4).slice(0, 199) + "X";
  const PROBLEMS = [
    errorSentences.passkey_refused,
    errorSentences.passkey_not_discoverable,
    errorSentences.passkey_expired,
    errorSentences.passkey_busy,
    errorSentences.not_ready,
    errorSentences.internal,
    errorSentences.wrong_origin,
    errorSentences.wrong_host,
  ];
  const LONGEST_PROBLEM = PROBLEMS.reduce((longest, sentence) => (sentence.length > longest.length ? sentence : longest));
  const FIELD_ERRORS = [errorSentences.name_malformed, errorSentences.email_malformed, errorSentences.organisation_name_malformed];
  const LONGEST_FIELD = FIELD_ERRORS.reduce((longest, sentence) => (sentence.length > longest.length ? sentence : longest));

  async function fits(app: App) {
    const texts = [...new Set(app.texts())];
    let measured = 0;
    for (const text of texts) {
      const box = app.layout(`text:${text} >> nth=0`);
      if (box === null) continue;
      measured += 1;
      expect([text, box.x >= 0, box.x + box.width <= 390, box.clipped]).toEqual([text, true, true, false]);
    }
    expect(measured).toBe(texts.length);
    for (const selector of [...FIELD_IDS.map((id) => `id:${id}`), "id:create-passkey"]) {
      if (!app.shows(selector)) continue;
      const box = app.layout(selector)!;
      expect([selector, box.x >= 0, box.x + box.width <= 390]).toEqual([selector, true, true]);
    }
  }

  test("the longest problem is the one the next case shows", () => {
    expect(LONGEST_PROBLEM).toBe(errorSentences.passkey_not_discoverable);
    expect(LONGEST_FIELD).toBe(errorSentences.organisation_name_malformed);
  });

  for (const scheme of ["light", "dark"] as const) {
    test(`in the ${scheme} theme, with a 200-character company name and the longest problem, nothing runs past the edge`, async () => {
      const { app } = await openStep2({ width: 390, height: TALL, colorScheme: scheme, fake: { account: refuse("passkey_not_discoverable") } });
      await fillIn(app, { organisation: LONG_COMPANY });
      await app.wait(SETTLE_MS + 100);
      await app.press("id:create-passkey");
      await app.waitFor("id:account-problem");
      await fits(app);
    });
  }

  test("the longest error of a field, and the errors of all three, fit", async () => {
    const { app, fake } = await openStep2({ width: 390, height: TALL, fake: { options: refuse("organisation_name_malformed") } });
    await app.press("id:create-passkey");
    await app.waitFor("id:account-name-error");
    await fits(app);
    await fillIn(app, { organisation: LONG_COMPANY });
    await settled(app, fake);
    await app.waitFor("id:account-organisation-error");
    await fits(app);
  });

  test("the vault's page fits with a 200-character company name in the bar", async () => {
    const { app, fake } = await openStep2({ width: 390, height: TALL });
    await fillIn(app, { organisation: LONG_COMPANY });
    await settled(app, fake);
    await app.press("id:create-passkey");
    await app.waitFor("id:screen-next-step");
    expect(app.texts()).toContain(words.shell.settingUp(LONG_COMPANY));
    await fits(app);
  });
});
