// The sign-in, the reset and the sign-out, against a faked server and a stand-in for the page host
// script: the plan's check of step F4, "tests for each path". The passkey alone; the recovery code
// (asked for, wrong, right); the reset code (malformed, wrong, expired, right, then the sign-in);
// a cancelled prompt; a browser without passkeys; the sign-out; and the stuck states that a
// review found in step 2's screen, each of which must not exist here.
//
// The stand-in (app/testing/fakePasskeys.js) does what the options' challenge says: the faked
// server below puts "make", "cancelled", "gate", ... there. See AccountScreen.test.tsx for how a
// browser run and a headless run each get it, and for what "(headless only)" means.
//
// A prompt that never answers ends after `PROMPT_LIMIT_MS`: signInFlow.test.ts and
// resetFlow.test.ts prove that, with a limit the test shortens; a screen test cannot hold a prompt
// open for 330 seconds.

import { describe, expect, open, test, type App, type StubRequest } from "nsh/test";
import { codeReading } from "../api/claim";
import type { SetupState } from "../api/setupState";
import { fakeFunctions } from "../testing/fakePasskeys.js";
import { HEADLESS_ONLY } from "../testing/headless";
import { ME_URL, RESET_OPTIONS_URL, RESET_URL, SETUP_STATE_URL, SIGN_IN_OPTIONS_URL, SIGN_IN_URL, SIGN_OUT_URL } from "../testing/origin";
import { plain } from "../ui/Sentence";
import { errorSentences, words } from "../wording";

const ENTRY = "../testing/WebApp.tsx";
const NO_HOST = "../testing/no-host/NoHostApp.tsx";
const ID = "0b9f6c1e-5d0a-4f43-9d0c-2f3f6f0d7c11";
/** Sample data: no person or company of these names is meant. */
const NAME = "Ada Byron";
const EMAIL = "ada@northwind.example";
const COMPANY = "Northwind Freight";
/** A code of the recovery kit, and the reset code, as the faked server takes them. */
const RECOVERY = "ABCD-1234-EFGH-5678";
const RESET = "K7QM-4XPA";
/** When the tests' clock starts. */
const START = Date.parse("2026-12-01T09:00:00Z");

function state(given: Partial<SetupState> = {}): SetupState {
  return { claimed: true, claim_ticket: false, signed_in: false, organisation_name: null, next_step: null, ...given };
}

const SIGNED_IN = state({ signed_in: true, organisation_name: COMPANY });

interface SignInBody {
  readonly credential: Record<string, unknown>;
  readonly recovery_code?: string;
}

interface ResetBody {
  readonly code: string;
  readonly credential: Record<string, unknown>;
}

/** The faked server of the sign-in, the reset and the sign-out. */
interface Fake {
  state: SetupState;
  /** The stand-in's word for the next options of a sign-in, and of a reset (fakePasskeys.js). */
  word: string;
  resetWord: string;
  seconds: number;
  /** The bodies of the requests for a sign-in's options, and the challenges given: the last is the one the browser's cookie holds. */
  readonly optionsAsked: string[];
  readonly issued: string[];
  /** The bodies of the sign-ins, in order. */
  readonly signIns: SignInBody[];
  /** While single sign-on works, the account needs a recovery code too. */
  codeNeeded: boolean;
  /** The codes of the reset's checks, the challenges given, and the bodies of the resets. */
  readonly resetChecks: string[];
  readonly resetIssued: string[];
  readonly resets: ResetBody[];
  signOuts: number;
  signInDelay: number;
  /** The server cannot be reached when asked where setup stands. */
  stateDown: boolean;
  options?: (fake: Fake) => unknown;
  signIn?: (body: SignInBody, fake: Fake) => unknown;
  resetOptions?: (code: string, fake: Fake) => unknown;
  reset?: (body: ResetBody, fake: Fake) => unknown;
  signOut?: (fake: Fake) => unknown;
  me?: (fake: Fake) => unknown;
}

const HEADERS = { "x-request-id": ID };
const refusal = (status: number, code: string) => ({ status, body: { error: { code, request_id: ID } }, headers: HEADERS });

/** Answers `answers[0]` to the first request, `answers[1]` to the second, and the last to every later one. */
function inTurn<A extends unknown[]>(...answers: ((...given: A) => unknown)[]): (...given: A) => unknown {
  let calls = 0;
  return (...given) => answers[Math.min(calls++, answers.length - 1)]!(...given);
}

function giveOptions(fake: Fake) {
  const challenge = `${fake.word}#${fake.optionsAsked.length}`;
  fake.issued.push(challenge);
  return {
    body: { options: { challenge, timeout: 300000, rpId: "observatory.test", allowCredentials: [], userVerification: "required" }, expires_in_seconds: fake.seconds },
    headers: HEADERS,
  };
}

/** The sign-in, as the server does it: only for the options the cookie holds, once; with the recovery code when the rule asks for it. */
function signIn(body: SignInBody, fake: Fake) {
  if (body.credential.challenge !== fake.issued.at(-1)) return refusal(410, "sign_in_expired");
  // The passkey passed: these options are used up, whatever comes of the code.
  fake.issued.push("used");
  if (fake.codeNeeded && body.recovery_code === undefined) return refusal(401, "recovery_code_required");
  if (fake.codeNeeded && body.recovery_code !== RECOVERY) return refusal(403, "recovery_code_wrong");
  fake.state = SIGNED_IN;
  return { body: { session_expires_in_seconds: 604800 }, headers: HEADERS, delay: fake.signInDelay };
}

/** The check of a reset code: 8 symbols of the code's alphabet, and the right ones. */
function checkReset(code: string, fake: Fake) {
  const reading = codeReading(code);
  if (!/^[0-9A-HJKMNP-TV-Z]{8}$/.test(reading)) return refusal(422, "reset_code_malformed");
  if (reading !== codeReading(RESET)) return refusal(403, "reset_code_wrong");
  const challenge = `${fake.resetWord}#r${fake.resetIssued.length + 1}`;
  fake.resetIssued.push(challenge);
  return {
    body: { options: { challenge, rp: { id: "observatory.test", name: "Observatory" }, user: { id: "dXNlcg", name: "x", displayName: "x" } }, expires_in_seconds: fake.seconds },
    headers: HEADERS,
  };
}

/** The reset: for the passkey made with the options the server holds. Nobody is signed in by it. */
function reset(body: ResetBody, fake: Fake) {
  if (body.credential.challenge !== fake.resetIssued.at(-1)) return refusal(410, "passkey_expired");
  fake.resetIssued.push("used");
  return { body: {}, headers: HEADERS };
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

async function openApp(options: Options = {}) {
  const fake: Fake = {
    state: state(),
    word: "make",
    resetWord: "make",
    seconds: 600,
    optionsAsked: [],
    issued: [],
    signIns: [],
    codeNeeded: false,
    resetChecks: [],
    resetIssued: [],
    resets: [],
    signOuts: 0,
    signInDelay: 0,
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
        if ((name === "passkey.get" || name === "passkey.create") && challenge.startsWith("gate#")) return new Promise((resolve) => (gate = resolve));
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
      [`GET ${SETUP_STATE_URL}`]: () => (fake.stateDown ? { error: "offline" } : { body: fake.state, headers: HEADERS }),
      [`POST ${SIGN_IN_OPTIONS_URL}`]: (request: StubRequest) => {
        fake.optionsAsked.push(request.body ?? "");
        return (fake.options ?? giveOptions)(fake);
      },
      [`POST ${SIGN_IN_URL}`]: (request: StubRequest) => {
        const body = JSON.parse(request.body ?? "{}") as SignInBody;
        fake.signIns.push(body);
        return (fake.signIn ?? signIn)(body, fake);
      },
      [`GET ${ME_URL}`]: () =>
        fake.me?.(fake) ??
        (fake.state.signed_in
          ? { body: { name: NAME, email: EMAIL, organisation_name: COMPANY, roles: ["org_admin"] }, headers: HEADERS }
          : refusal(401, "not_signed_in")),
      [`POST ${SIGN_OUT_URL}`]: () => {
        fake.signOuts += 1;
        if (fake.signOut) return fake.signOut(fake);
        fake.state = state();
        return { status: 204, headers: HEADERS };
      },
      [`POST ${RESET_OPTIONS_URL}`]: (request: StubRequest) => {
        const code = (JSON.parse(request.body ?? "{}") as { code: string }).code;
        fake.resetChecks.push(code);
        return (fake.resetOptions ?? checkReset)(code, fake);
      },
      [`POST ${RESET_URL}`]: (request: StubRequest) => {
        const body = JSON.parse(request.body ?? "{}") as ResetBody;
        fake.resets.push(body);
        return (fake.reset ?? reset)(body, fake);
      },
    } as never,
  });
  return { app, fake, calls, headless, release };
}

/** Opens the sign-in, and waits until it holds its options. */
async function openSignIn(options: Options = {}) {
  const opened = await openApp(options);
  await opened.app.waitFor("id:screen-sign-in");
  await held(opened.app, opened.fake);
  return opened;
}

/** Waits until the server has answered `count` requests for a sign-in's options. */
async function held(app: App, fake: Fake, count = 1) {
  await app.waitUntil(() => fake.optionsAsked.length >= count);
  await app.wait(20);
}

/** Opens the reset from the sign-in. */
async function openReset(options: Options = {}) {
  const opened = await openSignIn(options);
  await opened.app.press("id:have-reset-code");
  await opened.app.waitFor("id:screen-reset");
  return opened;
}

/** Opens the reset, types the code and has the server take it. */
async function checkedReset(options: Options = {}) {
  const opened = await openReset(options);
  await opened.app.type("id:reset-code", RESET);
  await opened.app.press("id:reset-send");
  await opened.app.waitFor(`text:${words.reset.accepted}`);
  return opened;
}

/** Opens the sign-in of an account that needs a recovery code, and presses once: the field is there. */
async function askedForACode(options: Options = {}) {
  const opened = await openSignIn({ ...options, fake: { codeNeeded: true, ...options.fake } });
  await opened.app.press("id:sign-in");
  await opened.app.waitFor("id:recovery-code");
  await held(opened.app, opened.fake, 2);
  return opened;
}

/** Opens the page of a signed-in person. */
async function openSignedIn(options: Options = {}) {
  const opened = await openApp({ ...options, fake: { state: SIGNED_IN, ...options.fake } });
  await opened.app.waitFor("id:screen-next-step");
  return opened;
}

/** Waits on the test's own clock: no step of the app's, which would wait for it to be quiet. */
const realWait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

const description = (app: App, id: string) => app.accessibility(`id:${id}`)?.description ?? "";

/** What the sign-in's note says, as a screen reader reads it. */
const noteIs = (app: App, sentence: string) => app.layout("id:sign-in-notice") !== null && app.texts().join(" ").replace(/\s+/g, " ").includes(plain(sentence));

/** Whether the keyboard focus is in the field: a key typed now goes into it. The key is taken out again. */
async function focusIsIn(app: App, id: string): Promise<boolean> {
  const before = app.value(`id:${id}`) ?? "";
  await app.keyboard.press("x");
  const after = app.value(`id:${id}`) ?? "";
  if (after === before) return false;
  await app.keyboard.press("Backspace");
  return true;
}

/** Whether the focus is on the screen's heading: Shift+Tab reaches the theme toggle before it. */
async function focusIsOnTheHeading(app: App): Promise<boolean> {
  await app.keyboard.press("shift+Tab");
  await app.keyboard.press("Enter");
  await app.wait(50);
  return app.storage().appearance === "dark";
}

const asks = (app: App) => app.requests().filter((request) => request.url === SETUP_STATE_URL).length;

/** The page goes to the background and comes back, and the app's ask of where setup stands is answered. */
async function comeBack(app: App) {
  const before = asks(app);
  await app.setLifecycle("background");
  await app.setLifecycle("active");
  await app.waitUntil(() => asks(app) > before);
  await app.wait(100);
}

const SKIPPED = "skipped with --target: only a headless run moves the page to the background, holds a prompt open, or records the page's calls";

describe("the passkey alone", () => {
  test("the screen holds options from the moment it shows: one request with the body {}, before any press", async () => {
    const { app, fake } = await openSignIn();
    expect(fake.optionsAsked).toEqual(["{}"]);
    expect(fake.signIns).toEqual([]);
    expect(app.texts()).toContain(words.screens.signIn.title);
    expect(app.texts()).toContain(words.screens.signIn.line);
    expect(app.texts()).toContain(words.signIn.note);
    expect(app.accessibility("id:sign-in")).toMatchObject({ name: words.signIn.send, busy: false });
    expect(app.shows("id:recovery-code")).toBe(false);
    expect(app.shows("id:sign-in-problem")).toBe(false);
  });

  test("the press signs in with the options the server holds, and the app lands where the server says: the vault's page, its heading focused, with who is signed in", async () => {
    const { app, fake } = await openSignIn();
    await app.press("id:sign-in");
    await app.waitFor("id:screen-next-step");
    expect(fake.signIns).toHaveLength(1);
    expect(Object.keys(fake.signIns[0]!)).toEqual(["credential"]);
    expect(fake.signIns[0]!.credential.challenge).toBe("make#1");
    expect(app.texts()).toContain(words.shell.settingUp(COMPANY));
    expect(app.texts()).toContain(words.screens.vault.title);
    await app.waitFor("id:signed-in-as");
    expect(app.texts()).toContain(words.signedIn.as(NAME, EMAIL));
    expect(await focusIsOnTheHeading(app)).toBe(true);
  });

  test("(headless only) the press calls the page host script before anything else: no request between the press and the call, and the options as the server gave them", async () => {
    const { app, fake, calls, headless } = await openSignIn();
    if (!headless) return console.log(SKIPPED);
    const before = app.requests().length;
    await app.press("id:sign-in");
    await app.waitFor("id:signed-in-as");
    const gets = calls.filter((call) => call.name === "passkey.get");
    expect(gets).toHaveLength(1);
    expect(gets[0]!.requestsBefore).toBe(before);
    expect((gets[0]!.data as { options: { challenge: string } }).options.challenge).toBe(fake.issued[0]);
    expect(Object.keys(gets[0]!.data as object)).toEqual(["options"]);
    // A sign-in makes no passkey.
    expect(calls.filter((call) => call.name === "passkey.create")).toEqual([]);
    expect(app.requests().slice(before).map((request) => `${request.method} ${request.url}`)).toEqual([
      `POST ${SIGN_IN_URL}`,
      `GET ${SETUP_STATE_URL}`,
      `GET ${ME_URL}`,
    ]);
  });

  test("a double press: one passkey asked for, and one sign-in", async () => {
    const { app, fake } = await openSignIn({ fake: { signInDelay: 300 } });
    await Promise.all([app.press("id:sign-in"), app.press("id:sign-in")]);
    await app.waitFor("id:screen-next-step");
    expect(fake.signIns).toHaveLength(1);
  });

  test("(headless only) while the browser asks for the passkey: the button waits, the line says so, another press does nothing, and the reset cannot be opened", async () => {
    const { app, fake, calls, headless, release } = await openSignIn({ fake: { word: "gate" } });
    if (!headless) return console.log(SKIPPED);
    const first = app.press("id:sign-in");
    await realWait(50);
    expect(app.accessibility("id:sign-in")).toMatchObject({ name: words.signIn.waiting, busy: true });
    expect(app.texts()).toContain(words.signIn.askingPasskey);
    const second = app.press("id:sign-in");
    const third = app.press("id:have-reset-code");
    await realWait(50);
    expect(app.shows("id:screen-reset")).toBe(false);
    release({ outcome: "cancelled" });
    await Promise.all([first, second, third]);
    expect(calls.filter((call) => call.name === "passkey.get")).toHaveLength(1);
    expect(fake.signIns).toEqual([]);
    expect(app.shows("id:screen-sign-in")).toBe(true);
  });

  for (const code of ["sign_in_refused", "sign_in_busy", "sign_in_expired"] as const) {
    test(`${code}: its sentence above the button, which reads Try again and takes the focus; new options are asked for, and Try again signs in`, async () => {
      const status = { sign_in_refused: 403, sign_in_busy: 503, sign_in_expired: 410 }[code];
      const { app, fake } = await openSignIn({ fake: { signIn: inTurn<[SignInBody, Fake]>(() => refusal(status, code), signIn) } });
      await app.press("id:sign-in");
      await app.waitFor("id:sign-in-problem");
      expect(app.texts()).toContain(errorSentences[code]);
      expect(app.texts()).toContain(ID);
      expect(app.accessibility("id:sign-in")).toMatchObject({ name: words.problems.retry, busy: false });
      // A problem clears the line under the button.
      expect(app.texts()).not.toContain(words.signIn.signingIn);
      expect(app.texts()).not.toContain(words.signIn.askingPasskey);
      await held(app, fake, 2);
      // The focus is on the button, once the views of the answer's turn are on screen: the return key presses it.
      await app.wait(100);
      await app.keyboard.press("Enter");
      await app.waitFor("id:screen-next-step");
      expect(fake.signIns.map((body) => body.credential.challenge)).toEqual(["make#1", "make#2"]);
    });
  }

  test("the sentence of sign_in_refused never says what failed", () => {
    expect(errorSentences.sign_in_refused).not.toMatch(/\b(unknown|deleted|exists?|not found|no such|signature|counter|account)\b/i);
  });

  test("another tab asked for options, so this page's are replaced: the sign-in answers sign_in_expired, and the page asks again", async () => {
    const { app, fake } = await openSignIn();
    // The other tab's options took the cookie's place.
    fake.issued.push("make#other-tab");
    await app.press("id:sign-in");
    await app.waitFor(`text:${errorSentences.sign_in_expired}`);
    await held(app, fake, 2);
    await app.press("id:sign-in");
    await app.waitFor("id:screen-next-step");
  });

  test("new options before the held ones come within 300 seconds of their end, and the press uses the new ones", async () => {
    const { app, fake } = await openSignIn({ fake: { seconds: 302 } });
    await app.wait(2500);
    await held(app, fake, 2);
    await app.press("id:sign-in");
    await app.waitFor("id:screen-next-step");
    expect(fake.signIns[0]!.credential.challenge).toBe("make#2");
  });

  test("a server that cannot be reached as the screen shows: the problem says so, Try again asks for options, and says when the sign-in is ready", async () => {
    const { app, fake } = await openApp({ fake: { options: inTurn<[Fake]>(() => ({ error: "offline" }), giveOptions) } });
    await app.waitFor("id:sign-in-problem");
    expect(app.texts()).toContain(words.problems.unreachable);
    expect(app.accessibility("id:sign-in")).toMatchObject({ name: words.problems.retry });
    await app.press("id:sign-in");
    await app.waitFor(`text:${words.signIn.ready}`);
    expect(app.shows("id:sign-in-problem")).toBe(false);
    expect(app.accessibility("id:sign-in")).toMatchObject({ name: words.signIn.send, busy: false });
    expect(fake.signIns).toEqual([]);
    await app.press("id:sign-in");
    await app.waitFor("id:screen-next-step");
  });

  test("the server signed the person in, but the browser kept no session: the form says to allow cookies, and the button is not left busy", async () => {
    const { app } = await openSignIn({ fake: { signIn: () => ({ body: { session_expires_in_seconds: 604800 }, headers: HEADERS }) } });
    await app.press("id:sign-in");
    await app.waitFor("id:sign-in-problem");
    expect(app.texts()).toContain(words.signIn.notKept);
    expect(app.accessibility("id:sign-in")).toMatchObject({ name: words.signIn.send, busy: false });
  });
});

describe("a cancelled prompt, and a browser without passkeys", () => {
  test("a cancelled prompt: the line says so, nothing goes to the server, and a press again signs in with the same options", async () => {
    const { app, fake } = await openSignIn({ fake: { word: "once" } });
    await app.press("id:sign-in");
    await app.waitFor(`text:${words.signIn.cancelled}`);
    expect(fake.signIns).toEqual([]);
    expect(app.shows("id:sign-in-problem")).toBe(false);
    expect(app.accessibility("id:sign-in")).toMatchObject({ name: words.signIn.send, busy: false });
    await app.press("id:sign-in");
    await app.waitFor("id:screen-next-step");
    expect(fake.optionsAsked).toHaveLength(1);
    expect(fake.signIns.map((body) => body.credential.challenge)).toEqual(["once#1"]);
  });

  test("a browser without passkeys, at the press: the problem says to open the address in another browser, and the button keeps its words", async () => {
    const { app, fake } = await openSignIn({ fake: { word: "unsupported" } });
    await app.press("id:sign-in");
    await app.waitFor("id:sign-in-problem");
    expect(app.texts()).toContain(words.signIn.passkey.unsupported);
    expect(app.accessibility("id:sign-in")).toMatchObject({ name: words.signIn.send, busy: false });
    expect(fake.signIns).toEqual([]);
    await app.press("id:sign-in");
    await app.wait(50);
    expect(fake.optionsAsked).toHaveLength(1);
    expect(app.count(`text:${words.signIn.passkey.unsupported}`)).toBe(1);
  });

  test("a browser without passkeys, or a page without its host: said at once, and the press asks nothing of the server", async () => {
    // In a browser this entry has no page host; headless it has the script that ships, which
    // finds no browser (testing/no-host/NoHostApp.tsx).
    const { app, fake } = await openApp({ entry: NO_HOST, realHost: true });
    await app.waitFor("id:sign-in-problem");
    expect(app.texts()).toContain(words.signIn.passkey.unsupported);
    await app.press("id:sign-in");
    await app.wait(50);
    expect(fake.signIns).toEqual([]);
    // A browser that cannot use passkeys asks the server for no options either.
    expect(fake.optionsAsked).toEqual([]);
    expect(app.count(`text:${words.signIn.passkey.unsupported}`)).toBe(1);
  });

  test("a browser without passkeys, or a page without its host, at the reset: said at once, in the words of a new passkey, and no code is sent", async () => {
    // A test of its own, with no press before the one that opens the reset. Under `--target web`
    // a press of nsh/test on a second button did nothing once the focus had been moved to the
    // first by the app; a real pointer does not behave so (tried in Chromium, step F4).
    const { app, fake } = await openApp({ entry: NO_HOST, realHost: true });
    await app.waitFor("id:sign-in-problem");
    await app.press("id:have-reset-code");
    await app.waitFor("id:screen-reset");
    await app.waitFor("id:reset-problem");
    expect(app.texts()).toContain(words.account.passkey.unsupported);
    await app.type("id:reset-code", RESET);
    await app.press("id:reset-send");
    await app.wait(50);
    expect(fake.resetChecks).toEqual([]);
  });

  test("what else the browser says instead of the passkey: its sentence, and Try again where it can help", async () => {
    for (const [word, sentence, label] of [
      ["security", words.signIn.passkey.security, words.signIn.send],
      ["failed", words.signIn.passkey.failed, words.problems.retry],
      ["junk", words.signIn.passkey.failed, words.problems.retry],
      ["throw", words.signIn.passkey.failed, words.problems.retry],
    ] as const) {
      const { app, fake } = await openSignIn({ fake: { word } });
      await app.press("id:sign-in");
      await app.waitFor("id:sign-in-problem");
      expect([word, app.texts().includes(sentence)]).toEqual([word, true]);
      expect([word, app.accessibility("id:sign-in")?.name]).toEqual([word, label]);
      expect(fake.signIns).toEqual([]);
    }
  });
});

describe("the recovery code", () => {
  test("asked for: one field appears, labelled, with why as its error and a hint, and takes the focus; the page gets new options", async () => {
    const { app, fake } = await askedForACode();
    expect(fake.signIns).toHaveLength(1);
    expect(Object.keys(fake.signIns[0]!)).toEqual(["credential"]);
    expect(app.texts()).toContain(words.signIn.codeLabel);
    expect(app.texts()).toContain(errorSentences.recovery_code_required);
    expect(app.accessibility("id:recovery-code")).toMatchObject({ name: words.signIn.codeLabel });
    expect(description(app, "recovery-code")).toBe(`${errorSentences.recovery_code_required} ${words.signIn.codeHint}`);
    expect(app.shows("id:sign-in-problem")).toBe(false);
    expect(app.accessibility("id:sign-in")).toMatchObject({ name: words.signIn.send, busy: false });
    expect(fake.optionsAsked).toHaveLength(2);
    expect(await focusIsIn(app, "recovery-code")).toBe(true);
  });

  test("right: the next press sends the passkey's answer together with the code, as typed, and signs in", async () => {
    const { app, fake } = await askedForACode();
    await app.type("id:recovery-code", RECOVERY);
    expect(app.shows("id:recovery-code-error")).toBe(false);
    await app.press("id:sign-in");
    await app.waitFor("id:screen-next-step");
    expect(fake.signIns).toHaveLength(2);
    expect(Object.keys(fake.signIns[1]!).sort()).toEqual(["credential", "recovery_code"]);
    expect(fake.signIns[1]!.recovery_code).toBe(RECOVERY);
    // The passkey's answer is a new one, for the new options.
    expect(fake.signIns[1]!.credential.challenge).toBe("make#2");
  });

  test("wrong: the field's error, and the focus in the field; typed back to the same text, the press shows the error again and sends nothing", async () => {
    const { app, fake } = await askedForACode();
    await app.type("id:recovery-code", "ABCD-1234-EFGH-5679");
    await app.press("id:sign-in");
    await app.waitFor(`text:${errorSentences.recovery_code_wrong}`);
    expect(description(app, "recovery-code")).toBe(`${errorSentences.recovery_code_wrong} ${words.signIn.codeHint}`);
    expect(app.shows("id:sign-in-problem")).toBe(false);
    expect(app.value("id:recovery-code")).toBe("ABCD-1234-EFGH-5679");
    expect(await focusIsIn(app, "recovery-code")).toBe(true);
    await held(app, fake, 3);
    // A change takes the error away; the refused text again shows nothing until the press.
    await app.clear("id:recovery-code");
    expect(app.shows("id:recovery-code-error")).toBe(false);
    await app.type("id:recovery-code", "ABCD-1234-EFGH-5679");
    expect(app.value("id:recovery-code")).toBe("ABCD-1234-EFGH-5679");
    expect(app.shows("id:recovery-code-error")).toBe(false);
    await app.press("id:sign-in");
    await app.waitFor("id:recovery-code-error");
    expect(app.texts()).toContain(errorSentences.recovery_code_wrong);
    expect(fake.signIns).toHaveLength(2);
    // The right code signs in.
    await app.clear("id:recovery-code");
    await app.type("id:recovery-code", RECOVERY);
    await app.press("id:sign-in");
    await app.waitFor("id:screen-next-step");
    expect(fake.signIns.map((body) => body.recovery_code)).toEqual([undefined, "ABCD-1234-EFGH-5679", RECOVERY]);
  });

  test("a press with the field empty: the field says to type a code, takes the focus, and nothing is sent", async () => {
    const { app, fake } = await askedForACode();
    await app.press("id:sign-in");
    await app.waitFor(`text:${words.signIn.codeMissing}`);
    expect(fake.signIns).toHaveLength(1);
    expect(await focusIsIn(app, "recovery-code")).toBe(true);
    await app.keyboard.press("x");
    expect(app.shows("id:recovery-code-error")).toBe(false);
  });

  test("the return key in the field sends, as the button does", async () => {
    const { app } = await askedForACode();
    await app.type("id:recovery-code", `${RECOVERY}\n`);
    await app.waitFor("id:screen-next-step");
  });
});

describe("the reset code", () => {
  test("\"I have a reset code\" opens the reset in the sign-in's place, its heading focused: where a code comes from, one labelled field, one button, and the way back", async () => {
    const { app } = await openReset();
    expect(app.shows("id:screen-sign-in")).toBe(false);
    expect(app.texts()).toContain(words.screens.reset.title);
    expect(app.texts()).toContain(words.screens.reset.line);
    expect(app.texts().join(" ")).toContain("observatory reset-admin");
    expect(app.accessibility("id:reset-code")).toMatchObject({ name: words.reset.label });
    expect(description(app, "reset-code")).toBe(words.reset.hint);
    expect(app.accessibility("id:reset-send")).toMatchObject({ name: words.reset.check, busy: false });
    expect(await focusIsOnTheHeading(app)).toBe(true);
    await app.press("id:reset-back");
    await app.waitFor("id:screen-sign-in");
  });

  for (const [code, typed] of [
    ["reset_code_malformed", "K7QM-4XP"],
    ["reset_code_wrong", "K7QM-4XPB"],
    ["reset_code_expired", RESET],
  ] as const) {
    test(`${code}: the field's error, the focus in the field, and the button still reads Check the code; typed back the same, the press shows it again and sends nothing`, async () => {
      const { app, fake } = await openReset({ fake: code === "reset_code_expired" ? { resetOptions: () => refusal(410, code) } : {} });
      await app.type("id:reset-code", typed);
      await app.press("id:reset-send");
      await app.waitFor("id:reset-code-error");
      expect(app.texts().join(" ").replace(/\s+/g, " ")).toContain(plain(errorSentences[code]));
      expect(description(app, "reset-code")).toBe(`${plain(errorSentences[code])} ${words.reset.hint}`);
      expect(app.shows("id:reset-problem")).toBe(false);
      expect(app.accessibility("id:reset-send")).toMatchObject({ name: words.reset.check, busy: false });
      expect(app.value("id:reset-code")).toBe(typed);
      expect(await focusIsIn(app, "reset-code")).toBe(true);
      // A change takes the error away; a text that reads the same brings it back at the press, and nothing is sent.
      await app.clear("id:reset-code");
      expect(app.shows("id:reset-code-error")).toBe(false);
      await app.type("id:reset-code", typed.toLowerCase());
      expect(app.shows("id:reset-code-error")).toBe(false);
      await app.press("id:reset-send");
      await app.waitFor("id:reset-code-error");
      expect(app.texts().join(" ").replace(/\s+/g, " ")).toContain(plain(errorSentences[code]));
      expect(fake.resetChecks).toEqual([typed]);
    });
  }

  test("right: the code is checked, the button then makes the new passkey at the press, the server saves it, and the sign-in says the new passkey is the only way in", async () => {
    const { app, fake } = await checkedReset();
    expect(fake.resetChecks).toEqual([RESET]);
    expect(app.accessibility("id:reset-send")).toMatchObject({ name: words.reset.create, busy: false });
    expect(fake.resets).toEqual([]);
    await app.press("id:reset-send");
    await app.waitFor("id:screen-sign-in");
    expect(fake.resets).toHaveLength(1);
    expect(Object.keys(fake.resets[0]!).sort()).toEqual(["code", "credential"]);
    expect(fake.resets[0]!.code).toBe(RESET);
    expect(fake.resets[0]!.credential.challenge).toBe("make#r1");
    // Nobody is signed in by a reset: the sign-in is back, with its note, and the heading focused.
    await app.waitFor("id:sign-in-notice");
    await app.wait(20);
    expect(noteIs(app, words.screens.signIn.resetDone)).toBe(true);
    expect(app.shows("id:screen-next-step")).toBe(false);
    expect(await focusIsOnTheHeading(app)).toBe(true);
  });

  test("then the sign-in: the new passkey signs in, and the note stayed until the next screen opened", async () => {
    const { app, fake } = await checkedReset();
    await app.press("id:reset-send");
    await app.waitFor("id:screen-sign-in");
    await held(app, fake, 2);
    expect(noteIs(app, words.screens.signIn.resetDone)).toBe(true);
    await app.press("id:sign-in");
    await app.waitFor("id:screen-next-step");
    expect(fake.signIns).toHaveLength(1);
    expect(app.texts()).not.toContain(words.screens.signIn.resetDone);
  });

  test("(headless only) the press of Create a passkey calls the page host script before anything else, with the options of the check", async () => {
    const { app, fake, calls, headless } = await checkedReset();
    if (!headless) return console.log(SKIPPED);
    const before = app.requests().length;
    await app.press("id:reset-send");
    await app.waitFor("id:screen-sign-in");
    const creates = calls.filter((call) => call.name === "passkey.create");
    expect(creates).toHaveLength(1);
    expect(creates[0]!.requestsBefore).toBe(before);
    expect((creates[0]!.data as { options: { challenge: string } }).options.challenge).toBe(fake.resetIssued[0]);
    expect(app.requests()[before]).toMatchObject({ method: "POST", url: RESET_URL });
  });

  test("the code goes as a setup code does: small letters and spaces are taken, and what cannot be seen is dropped", async () => {
    const { app, fake } = await openReset();
    await app.type("id:reset-code", " k7qm 4xpa ");
    await app.press("id:reset-send");
    await app.waitFor(`text:${words.reset.accepted}`);
    expect(fake.resetChecks).toEqual(["k7qm4xpa"]);
  });

  test("an empty field: the field says to type the code, takes the focus, and nothing is sent", async () => {
    const { app, fake } = await openReset();
    await app.press("id:reset-send");
    await app.waitFor(`text:${words.reset.empty}`);
    expect(await focusIsIn(app, "reset-code")).toBe(true);
    expect(fake.resetChecks).toEqual([]);
  });

  test("a change of the checked code: the button reads Check the code again, and the line that named Create a passkey goes", async () => {
    const { app, fake } = await checkedReset();
    await app.type("id:reset-code", "B");
    expect(app.accessibility("id:reset-send")).toMatchObject({ name: words.reset.check });
    expect(app.texts()).not.toContain(words.reset.accepted);
    await app.press("id:reset-send");
    await app.waitFor("id:reset-code-error");
    expect(fake.resets).toEqual([]);
  });

  test("a cancelled prompt: the line says so, nothing is sent, and the next press makes the passkey with the same options", async () => {
    const { app, fake } = await checkedReset({ fake: { resetWord: "once" } });
    await app.press("id:reset-send");
    await app.waitFor(`text:${words.reset.cancelled}`);
    expect(fake.resets).toEqual([]);
    expect(app.accessibility("id:reset-send")).toMatchObject({ name: words.reset.create, busy: false });
    await app.press("id:reset-send");
    await app.waitFor("id:screen-sign-in");
    expect(fake.resetChecks).toHaveLength(1);
  });

  test("the code expired between the check and the passkey: the field's error names the command, and the button checks again", async () => {
    const { app } = await checkedReset({ fake: { reset: () => refusal(410, "reset_code_expired") } });
    await app.press("id:reset-send");
    await app.waitFor("id:reset-code-error");
    expect(app.texts().join(" ")).toContain("observatory reset-admin");
    expect(app.accessibility("id:reset-send")).toMatchObject({ name: words.reset.check, busy: false });
    expect(await focusIsIn(app, "reset-code")).toBe(true);
  });

  test("the reset was saved, but its answer was lost: the screen says the new passkey may be saved, the focus is on the way back to the sign-in, and the field has no error", async () => {
    const { app, fake } = await checkedReset({ fake: { reset: (body, given) => (reset(body, given), { error: "offline" }) } });
    // The server saved the reset, so its code is used: the page's next check of it says so.
    fake.resetOptions = () => refusal(410, "reset_code_expired");
    await app.press("id:reset-send");
    await app.waitFor("id:reset-problem");
    await app.waitUntil(() => fake.resetChecks.length === 2);
    await app.wait(50);
    expect(fake.resets).toHaveLength(1);
    expect(app.texts().join(" ").replace(/\s+/g, " ")).toContain(plain(words.reset.maybeSaved));
    expect(app.shows("id:reset-problem")).toBe(true);
    expect(app.shows("id:reset-code-error")).toBe(false);
    expect(app.texts().join(" ")).not.toContain("This reset code no longer works");
    // The sentence names the way back, so it is that button's hint (which is not in the test's
    // accessibility tree), and the form's button keeps its words.
    expect(app.accessibility("id:reset-back")).toMatchObject({ name: words.reset.back });
    expect(app.accessibility("id:reset-send")).toMatchObject({ name: words.reset.check, busy: false });
    // The focus is on the way back: the return key leads to the sign-in, where the new passkey signs in.
    await app.keyboard.press("Enter");
    await app.waitFor("id:screen-sign-in");
    await held(app, fake, 2);
    await app.press("id:sign-in");
    await app.waitFor("id:screen-next-step");
  });

  for (const code of ["passkey_refused", "passkey_expired", "passkey_not_discoverable", "passkey_busy"] as const) {
    test(`${code}: a problem whose button reads Try again; the page checks the code again by itself, and Try again makes the passkey`, async () => {
      const status = { passkey_refused: 403, passkey_expired: 410, passkey_not_discoverable: 422, passkey_busy: 503 }[code];
      const { app, fake } = await checkedReset({ fake: { reset: inTurn<[ResetBody, Fake]>(() => refusal(status, code), reset) } });
      await app.press("id:reset-send");
      await app.waitFor("id:screen-reset");
    await app.waitFor("id:reset-problem");
      expect(app.texts()).toContain(errorSentences[code]);
      expect(app.accessibility("id:reset-send")).toMatchObject({ name: words.problems.retry, busy: false });
      expect(app.texts()).not.toContain(words.reset.savingPasskey);
      await app.waitUntil(() => fake.resetChecks.length === 2);
      await app.wait(20);
      await app.press("id:reset-send");
      await app.waitFor("id:screen-sign-in");
      expect(fake.resets.map((body) => body.credential.challenge)).toEqual(["make#r1", "make#r2"]);
    });
  }

  test("the reset code stays in the page's memory only: not in its storage or an address, and the field is empty when the reset opens again", async () => {
    const { app, fake } = await checkedReset();
    await app.press("id:reset-send");
    await app.waitFor("id:screen-sign-in");
    expect(Object.keys(app.storage()).filter((key) => key !== "appearance")).toEqual([]);
    for (const request of app.requests()) expect(request.url.includes("K7QM")).toBe(false);
    for (const text of app.texts()) expect(text.includes("K7QM")).toBe(false);
    // It went in the bodies of its two requests, and nowhere else.
    expect(app.requests().filter((request) => request.body?.includes(RESET)).map((request) => request.url)).toEqual([RESET_OPTIONS_URL, RESET_URL]);
    await app.press("id:have-reset-code");
    await app.waitFor("id:screen-reset");
    expect(app.value("id:reset-code")).toBe("");
    expect(fake.resets).toHaveLength(1);
  });

  test("back to the sign-in with a code typed: the page lets go of it", async () => {
    const { app } = await openReset();
    await app.type("id:reset-code", RESET);
    await app.press("id:reset-back");
    await app.waitFor("id:screen-sign-in");
    await app.press("id:have-reset-code");
    await app.waitFor("id:screen-reset");
    expect(app.value("id:reset-code")).toBe("");
  });
});

describe("the sign-out", () => {
  test("the page of a signed-in person says who is signed in, and has the button Sign out", async () => {
    const { app } = await openSignedIn();
    await app.waitFor("id:signed-in-as");
    expect(app.texts()).toContain(words.signedIn.as(NAME, EMAIL));
    expect(app.accessibility("id:sign-out")).toMatchObject({ name: words.signedIn.signOut, busy: false });
    expect(app.requests().filter((request) => request.url === ME_URL)).toHaveLength(1);
  });

  test("Sign out ends the session with the body {}, and the sign-in opens, its heading focused, with the note that says so", async () => {
    const { app, fake } = await openSignedIn();
    await app.press("id:sign-out");
    await app.waitFor("id:screen-sign-in");
    expect(fake.signOuts).toBe(1);
    expect(app.requests().find((request) => request.url === SIGN_OUT_URL)).toMatchObject({ method: "POST", body: "{}" });
    await app.waitFor("id:sign-in-notice");
    await app.wait(20);
    expect(noteIs(app, words.screens.signIn.signedOut)).toBe(true);
    expect(app.texts()).toContain(words.shell.settingUp(null));
    expect(await focusIsOnTheHeading(app)).toBe(true);
  });

  test("and in again: the sign-in that follows a sign-out signs in", async () => {
    const { app, fake } = await openSignedIn();
    await app.press("id:sign-out");
    await app.waitFor("id:screen-sign-in");
    await held(app, fake);
    await app.press("id:sign-in");
    await app.waitFor("id:signed-in-as");
    expect(app.texts()).not.toContain(words.screens.signIn.signedOut);
  });

  test("a sign-out that fails: the problem above the button, which reads Try again; trying again signs out", async () => {
    const { app, fake } = await openSignedIn({
      fake: {
        signOut: inTurn<[Fake]>(
          () => ({ error: "offline" }),
          (given: Fake) => {
            given.state = state();
            return { status: 204, headers: HEADERS };
          },
        ),
      },
    });
    await app.press("id:sign-out");
    await app.waitFor("id:sign-out-problem");
    expect(app.texts()).toContain(words.problems.unreachable);
    expect(app.accessibility("id:sign-out")).toMatchObject({ name: words.problems.retry, busy: false });
    expect(app.texts()).not.toContain(words.signedIn.signingOut);
    expect(app.shows("id:screen-next-step")).toBe(true);
    // The focus is on the button: the return key presses it.
    await app.keyboard.press("Enter");
    await app.waitFor("id:screen-sign-in");
    expect(fake.signOuts).toBe(2);
  });

  test("a session that ended already (not_signed_in), at the sign-out or as the page asks who is signed in: the sign-in, which says why", async () => {
    const atSignOut = await openSignedIn({
      fake: {
        signOut: (given) => {
          given.state = state();
          return refusal(401, "not_signed_in");
        },
      },
    });
    await atSignOut.app.press("id:sign-out");
    await atSignOut.app.waitFor("id:screen-sign-in");

    const atMe = await openApp({
      fake: {
        state: SIGNED_IN,
        me: (given) => {
          given.state = state();
          return refusal(401, "not_signed_in");
        },
      },
    });
    await atMe.app.waitFor("id:screen-sign-in");
    await atMe.app.waitFor("id:sign-in-notice");
    await atMe.app.wait(20);
    expect(noteIs(atMe.app, errorSentences.not_signed_in)).toBe(true);
  });

  test("who is signed in cannot be learned: the page shows no line for it, and the sign-out still works", async () => {
    const { app } = await openSignedIn({ fake: { me: () => ({ error: "offline" }) } });
    await app.wait(100);
    expect(app.shows("id:signed-in-as")).toBe(false);
    expect(app.shows("id:sign-out-problem")).toBe(false);
    await app.press("id:sign-out");
    await app.waitFor("id:screen-sign-in");
  });

  test("the server ended the session, yet says the browser is signed in: the page says so, and the button is not left busy", async () => {
    const { app } = await openSignedIn({ fake: { signOut: () => ({ status: 204, headers: HEADERS }) } });
    await app.press("id:sign-out");
    await app.waitFor("id:sign-out-problem");
    expect(app.texts()).toContain(words.signedIn.still);
    expect(app.accessibility("id:sign-out")).toMatchObject({ name: words.problems.retry, busy: false });
  });
});

describe("the page shown again", () => {
  test("(headless only) the server cannot be reached as the page comes back, or as the computer wakes: the sign-in stays, with its note and the recovery code typed", async () => {
    const { app, fake, headless } = await askedForACode();
    if (!headless) return console.log(SKIPPED);
    await app.type("id:recovery-code", RECOVERY);
    fake.stateDown = true;
    await comeBack(app);
    expect(app.shows("id:screen-sign-in")).toBe(true);
    expect(app.shows("id:screen-problem")).toBe(false);
    expect(app.value("id:recovery-code")).toBe(RECOVERY);
    const before = asks(app);
    await app.wake();
    await app.waitUntil(() => asks(app) > before);
    await app.wait(100);
    expect(app.value("id:recovery-code")).toBe(RECOVERY);
    // The options held are still the server's: the press signs in with them.
    fake.stateDown = false;
    await app.press("id:sign-in");
    await app.waitFor("id:screen-next-step");
    expect(fake.optionsAsked).toHaveLength(2);
  });

  test("(headless only) where setup stands cannot be learned as the page comes back: the reset stays, with the code typed, and has checked the code again by itself", async () => {
    const { app, fake, headless } = await checkedReset();
    if (!headless) return console.log(SKIPPED);
    fake.stateDown = true;
    await comeBack(app);
    expect(app.shows("id:screen-reset")).toBe(true);
    expect(app.value("id:reset-code")).toBe(RESET);
    // The reset's own check passed: the button makes the passkey again, and the line says so.
    expect(fake.resetChecks).toEqual([RESET, RESET]);
    expect(app.accessibility("id:reset-send")).toMatchObject({ name: words.reset.create, busy: false });
    expect(app.texts()).toContain(words.reset.ready);
    // The page comes back with the server there, and the answer is the sign-in still: the reset stays.
    fake.stateDown = false;
    await comeBack(app);
    expect(app.shows("id:screen-reset")).toBe(true);
    expect(app.value("id:reset-code")).toBe(RESET);
    await app.press("id:reset-send");
    await app.waitFor("id:screen-sign-in");
    // Each time the page was shown again the code was checked, and the passkey is made with the newest options.
    expect(fake.resetChecks).toHaveLength(3);
    expect(fake.resets.map((body) => body.credential.challenge)).toEqual(["make#r3"]);
  });

  test("(headless only) another tab reset the account while this page was away: back, the page checks the code before the button may make a passkey, the field says the code no longer works, and nothing is made", async () => {
    const { app, fake, calls, headless } = await checkedReset();
    if (!headless) return console.log(SKIPPED);
    expect(app.accessibility("id:reset-send")).toMatchObject({ name: words.reset.create });
    // The other tab's reset used the code up.
    fake.resetOptions = () => refusal(410, "reset_code_expired");
    await comeBack(app);
    await app.waitFor("id:reset-code-error");
    expect(fake.resetChecks).toEqual([RESET, RESET]);
    expect(app.texts().join(" ").replace(/\s+/g, " ")).toContain(plain(errorSentences.reset_code_expired));
    expect(app.accessibility("id:reset-send")).toMatchObject({ name: words.reset.check, busy: false });
    expect(app.texts()).not.toContain(words.reset.accepted);
    await app.press("id:reset-send");
    await app.wait(50);
    // No second passkey took the saved one's place on the device, and nothing went to the server.
    expect(calls.filter((call) => call.name === "passkey.create")).toEqual([]);
    expect(fake.resets).toEqual([]);
    expect(fake.resetChecks).toHaveLength(2);
  });

  test("(headless only) the page comes back and the code is checked: until the answer, the button reads Check the code, and a press makes no passkey", async () => {
    const { app, fake, calls, headless } = await checkedReset();
    if (!headless) return console.log(SKIPPED);
    // The check that the page makes as it comes back gets no answer for a while.
    fake.resetOptions = (code, given) => ({ ...(checkReset(code, given) as object), delay: 400 });
    const hidden = app.setLifecycle("background");
    await realWait(20);
    const shown = app.setLifecycle("active");
    await realWait(100);
    expect(fake.resetChecks).toHaveLength(2);
    expect(app.accessibility("id:reset-send")).toMatchObject({ name: words.reset.check });
    const pressing = app.press("id:reset-send");
    await realWait(50);
    expect(calls.filter((call) => call.name === "passkey.create")).toEqual([]);
    expect(app.accessibility("id:reset-send")).toMatchObject({ name: words.reset.check, busy: true });
    await Promise.all([hidden, shown, pressing]);
    await app.waitFor(`text:${words.reset.ready}`);
    expect(app.accessibility("id:reset-send")).toMatchObject({ name: words.reset.create, busy: false });
    expect(calls.filter((call) => call.name === "passkey.create")).toEqual([]);
  });

  test("(headless only) the notes stay until another screen opens: after a sign-out, and after a reset, also when the page is shown again", async () => {
    const signedOut = await openSignedIn();
    if (!signedOut.headless) return console.log(SKIPPED);
    await signedOut.app.press("id:sign-out");
    await signedOut.app.waitFor("id:sign-in-notice");
    await comeBack(signedOut.app);
    await comeBack(signedOut.app);
    expect(noteIs(signedOut.app, words.screens.signIn.signedOut)).toBe(true);
    // A problem of the sign-in does not take the note away either.
    signedOut.fake.signIn = () => refusal(403, "sign_in_refused");
    await signedOut.app.press("id:sign-in");
    await signedOut.app.waitFor("id:sign-in-problem");
    expect(noteIs(signedOut.app, words.screens.signIn.signedOut)).toBe(true);

    const afterReset = await checkedReset();
    await afterReset.app.press("id:reset-send");
    await afterReset.app.waitFor("id:sign-in-notice");
    await comeBack(afterReset.app);
    expect(noteIs(afterReset.app, words.screens.signIn.resetDone)).toBe(true);
    // The reset and back: the note of the reset that was done is still the sign-in's.
    await afterReset.app.press("id:have-reset-code");
    await afterReset.app.waitFor("id:screen-reset");
    await afterReset.app.press("id:reset-back");
    await afterReset.app.waitFor("id:sign-in-notice");
    await afterReset.app.wait(20);
    expect(noteIs(afterReset.app, words.screens.signIn.resetDone)).toBe(true);
  });

  test("(headless only) the page comes back during the sign-in's prompt, and another tab signed in meanwhile: the prompt stays open, nothing is asked, and the sign-in's own answer says what comes next", async () => {
    const { app, fake, calls, headless, release } = await openSignIn({ fake: { word: "gate" } });
    if (!headless) return console.log(SKIPPED);
    const before = asks(app);
    const pressing = app.press("id:sign-in");
    await realWait(50);
    fake.state = SIGNED_IN;
    const hidden = app.setLifecycle("background");
    await realWait(20);
    const shown = app.setLifecycle("active");
    await realWait(50);
    expect(app.shows("id:screen-sign-in")).toBe(true);
    expect(app.accessibility("id:sign-in")).toMatchObject({ name: words.signIn.waiting, busy: true });
    expect(asks(app)).toBe(before);
    expect(calls.filter((call) => call.name === "passkey.cancel")).toEqual([]);
    release({ outcome: "signed", credential: { id: "fake-1", type: "public-key", challenge: fake.issued[0] } });
    await Promise.all([pressing, hidden, shown]);
    await app.waitFor("id:screen-next-step");
    expect(fake.signIns).toHaveLength(1);
    expect(calls.filter((call) => call.name === "passkey.cancel")).toEqual([]);
  });

  test("(headless only) the page comes back while the server signs the person in: the request is not ended, and its answer says what comes next", async () => {
    const { app, fake, headless } = await openSignIn({ fake: { signInDelay: 300 } });
    if (!headless) return console.log(SKIPPED);
    const before = asks(app);
    const pressing = app.press("id:sign-in");
    await realWait(50);
    const hidden = app.setLifecycle("background");
    await realWait(20);
    const shown = app.setLifecycle("active");
    await realWait(50);
    expect(app.shows("id:screen-sign-in")).toBe(true);
    expect(asks(app)).toBe(before);
    await Promise.all([pressing, hidden, shown]);
    await app.waitFor("id:screen-next-step");
    expect(fake.signIns).toHaveLength(1);
  });

  test("(headless only) the page comes back during the reset's prompt, and the answer would lead elsewhere: the reset stays, the prompt stays open, and the new passkey is saved", async () => {
    const { app, fake, calls, headless, release } = await checkedReset({ fake: { resetWord: "gate" } });
    if (!headless) return console.log(SKIPPED);
    const before = asks(app);
    const pressing = app.press("id:reset-send");
    await realWait(50);
    expect(app.accessibility("id:reset-send")).toMatchObject({ name: words.reset.waiting, busy: true });
    expect(app.enabled("id:reset-code")).toBe(false);
    fake.state = SIGNED_IN;
    const hidden = app.setLifecycle("background");
    await realWait(20);
    const shown = app.setLifecycle("active");
    const back = app.press("id:reset-back");
    await realWait(50);
    expect(app.shows("id:screen-reset")).toBe(true);
    expect(asks(app)).toBe(before);
    fake.state = state();
    release({ outcome: "created", credential: { id: "fake-1", type: "public-key", challenge: fake.resetIssued[0] } });
    await Promise.all([pressing, hidden, shown, back]);
    await app.waitFor("id:screen-sign-in");
    expect(fake.resets).toHaveLength(1);
    expect(calls.filter((call) => call.name === "passkey.cancel")).toEqual([]);
  });

  test("(headless only) once the prompt is closed the sign-in is held no longer: the page comes back to a signed-in answer, and the vault's page opens", async () => {
    const { app, fake, calls, headless, release } = await openSignIn({ fake: { word: "gate" } });
    if (!headless) return console.log(SKIPPED);
    const pressing = app.press("id:sign-in");
    await realWait(50);
    release({ outcome: "cancelled" });
    await pressing;
    // Not busy any more: the page comes back to a signed-in answer, and the sign-in gives way.
    fake.state = SIGNED_IN;
    await comeBack(app);
    await app.waitFor("id:screen-next-step");
    expect(calls.filter((call) => call.name === "passkey.cancel")).toEqual([]);
  });
});

describe("what a screen reader hears", () => {
  async function withAnnouncements(fake: Partial<Fake>) {
    const said: string[] = [];
    const opened = await openApp({ fake, announce: (sentence) => void said.push(sentence) }).catch((error: { code?: string }) => {
      if (error.code !== "ERR_NSH_TEST_UNSUPPORTED") throw error;
      return null;
    });
    return { opened, said: () => said.filter((sentence) => sentence !== ""), all: said };
  }
  const NO_ANNOUNCE = "skipped with --target: only a headless run takes a stand-in for announce";

  test("(headless only) a problem after a click is not announced: the focus moves to the button, whose hint it is", async () => {
    const { opened, said } = await withAnnouncements({ signIn: () => refusal(403, "sign_in_refused") });
    if (opened === null) return console.log(NO_ANNOUNCE);
    const { app, fake } = opened;
    await app.waitFor("id:screen-sign-in");
    await held(app, fake);
    await app.press("id:sign-in");
    await app.waitFor("id:sign-in-problem");
    await app.wait(50);
    expect(said()).toEqual([]);
  });

  test("(headless only) a problem after the return key on the button is announced once, as the focus is there already", async () => {
    const { opened, said } = await withAnnouncements({ signIn: () => refusal(403, "sign_in_refused") });
    if (opened === null) return console.log(NO_ANNOUNCE);
    const { app, fake } = opened;
    await app.waitFor("id:screen-sign-in");
    await held(app, fake);
    await app.press("id:sign-in");
    await app.waitFor("id:sign-in-problem");
    await held(app, fake, 2);
    await app.keyboard.press("Enter");
    await app.waitUntil(() => fake.signIns.length === 2);
    await app.wait(50);
    expect(said()).toEqual([errorSentences.sign_in_refused]);
  });

  test("(headless only) the recovery code's error after the return key in the field is announced once; what was announced is emptied once the next screen opens", async () => {
    const { opened, said, all } = await withAnnouncements({ codeNeeded: true });
    if (opened === null) return console.log(NO_ANNOUNCE);
    const { app, fake } = opened;
    await app.waitFor("id:screen-sign-in");
    await held(app, fake);
    await app.press("id:sign-in");
    await app.waitFor("id:recovery-code");
    await held(app, fake, 2);
    // The field took the focus as it appeared: that move read its error, and nothing was announced.
    expect(said()).toEqual([]);
    await app.type("id:recovery-code", "ABCD-1234-EFGH-5679\n");
    await app.waitFor("id:recovery-code-error");
    await app.wait(50);
    expect(said()).toEqual([errorSentences.recovery_code_wrong]);
    await held(app, fake, 3);
    await app.clear("id:recovery-code");
    await app.type("id:recovery-code", `${RECOVERY}\n`);
    await app.waitFor("id:screen-next-step");
    expect(all.at(-1)).toBe("");
  });

  test("(headless only) the reset code's error after the return key in the field is announced once, without the command's backticks", async () => {
    const { opened, said } = await withAnnouncements({ resetOptions: () => refusal(410, "reset_code_expired") });
    if (opened === null) return console.log(NO_ANNOUNCE);
    const { app } = opened;
    await app.waitFor("id:screen-sign-in");
    await app.press("id:have-reset-code");
    await app.waitFor("id:screen-reset");
    await app.type("id:reset-code", `${RESET}\n`);
    await app.waitFor("id:reset-code-error");
    await app.wait(50);
    expect(said()).toEqual([plain(errorSentences.reset_code_expired)]);
  });
});

describe("how it looks", () => {
  /** A page tall enough that no text is below the fold, which the layout reports as clipped by the scroll view. */
  const TALL = 2400;
  const LONG_NAME = "Ada Byron King of Lovelace and Ockham, ".repeat(6).slice(0, 199) + "X";
  const LONG_EMAIL = `${"ada.byron.king.of.lovelace".repeat(8)}@${"northwind-freight".repeat(2)}.example`;

  async function fits(app: App, width: number, controls: string[]) {
    const texts = [...new Set(app.texts())];
    let measured = 0;
    for (const text of texts) {
      const box = app.layout(`text:${text} >> nth=0`);
      if (box === null) continue;
      measured += 1;
      expect([text, box.x >= 0, box.x + box.width <= width, box.clipped]).toEqual([text, true, true, false]);
    }
    expect(measured).toBe(texts.length);
    for (const selector of controls) {
      const box = app.layout(selector)!;
      expect([selector, box.x >= 0, box.x + box.width <= width]).toEqual([selector, true, true]);
      // WCAG 2.2, 2.5.8 and the app's own rule: a target of 44 points.
      expect([selector, box.height >= 44, box.width >= 44]).toEqual([selector, true, true]);
    }
  }

  for (const width of [390, 1440]) {
    for (const scheme of ["light", "dark"] as const) {
      test(`the sign-in at ${width} points wide, in the ${scheme} theme, with its note, the recovery code's field and its error: nothing runs past the edge, and each control is 44 points`, async () => {
        const { app, fake } = await openApp({ width, height: TALL, colorScheme: scheme, fake: { state: SIGNED_IN, codeNeeded: true } });
        await app.waitFor("id:screen-next-step");
        await app.press("id:sign-out");
        await app.waitFor("id:screen-sign-in");
        await held(app, fake);
        await app.press("id:sign-in");
        await app.waitFor("id:recovery-code");
        await app.type("id:recovery-code", "ABCD-1234-EFGH-5679");
        await app.press("id:sign-in");
        await app.waitFor(`text:${errorSentences.recovery_code_wrong}`);
        await fits(app, width, ["id:recovery-code", "id:sign-in", "id:have-reset-code", "id:theme"]);
      });

      test(`the sign-in at ${width} points wide, in the ${scheme} theme, with the longest problem of the sign-in`, async () => {
        const { app } = await openSignIn({ width, height: TALL, colorScheme: scheme, fake: { signIn: () => refusal(403, "sign_in_refused") } });
        await app.press("id:sign-in");
        await app.waitFor("id:sign-in-problem");
        await fits(app, width, ["id:sign-in", "id:have-reset-code"]);
      });

      test(`the reset at ${width} points wide, in the ${scheme} theme, with the longest error of its field`, async () => {
        const { app } = await openReset({ width, height: TALL, colorScheme: scheme, fake: { resetOptions: () => refusal(410, "reset_code_expired") } });
        await app.type("id:reset-code", RESET);
        await app.press("id:reset-send");
        await app.waitFor("id:reset-code-error");
        await fits(app, width, ["id:reset-code", "id:reset-send", "id:reset-back"]);
      });

      test(`the reset at ${width} points wide, in the ${scheme} theme, with a checked code and the longest problem of the passkey`, async () => {
        const { app } = await checkedReset({ width, height: TALL, colorScheme: scheme, fake: { reset: () => refusal(422, "passkey_not_discoverable") } });
        await fits(app, width, ["id:reset-code", "id:reset-send", "id:reset-back"]);
        await app.press("id:reset-send");
        await app.waitFor("id:screen-reset");
    await app.waitFor("id:reset-problem");
        await fits(app, width, ["id:reset-code", "id:reset-send", "id:reset-back"]);
      });

      test(`the reset at ${width} points wide, in the ${scheme} theme, with the problem of a reset that may be saved, the longest of the reset`, async () => {
        const { app, fake } = await checkedReset({ width, height: TALL, colorScheme: scheme, fake: { reset: () => ({ error: "offline" }) } });
        fake.resetOptions = () => refusal(410, "reset_code_expired");
        await app.press("id:reset-send");
        await app.waitFor("id:reset-problem");
        await app.waitUntil(() => fake.resetChecks.length === 2);
        await app.wait(50);
        expect(app.texts().join(" ").replace(/\s+/g, " ")).toContain(plain(words.reset.maybeSaved));
        await fits(app, width, ["id:reset-code", "id:reset-send", "id:reset-back"]);
      });

      test(`the page of a signed-in person at ${width} points wide, in the ${scheme} theme, with a name and an email of the longest kind, and a problem of the sign-out`, async () => {
        const { app } = await openSignedIn({
          width,
          height: TALL,
          colorScheme: scheme,
          fake: {
            me: () => ({ body: { name: LONG_NAME, email: LONG_EMAIL, organisation_name: COMPANY, roles: ["org_admin"] }, headers: HEADERS }),
            signOut: () => refusal(500, "internal"),
          },
        });
        await app.waitFor("id:signed-in-as");
        await app.press("id:sign-out");
        await app.waitFor("id:sign-out-problem");
        expect(app.texts()).toContain(words.signedIn.as(LONG_NAME, LONG_EMAIL));
        await fits(app, width, ["id:sign-out"]);
      });

      test(`the vault's page at ${width} points wide, in the ${scheme} theme (step F5): three steps in order, two done and one that waits, how to come back, then Sign out and who is signed in`, async () => {
        const { app } = await openSignedIn({ width, height: TALL, colorScheme: scheme });
        await app.waitFor("id:signed-in-as");
        const { setupCode, account, vault } = words.after;
        // Everything the page says, in the order a person reads it. It says nothing of a part that is not built.
        const texts = app.texts();
        const read = [
          words.screens.vault.title,
          words.screens.vault.line,
          setupCode.name,
          setupCode.text,
          account.name,
          account.text,
          vault.name,
          vault.text,
          words.after.untilThen,
          words.signedIn.signOut,
          words.signedIn.as(NAME, EMAIL),
        ];
        expect(texts.filter((text) => read.includes(text))).toEqual(read);
        expect(texts.some((text) => /not built/i.test(text))).toBe(false);
        // The rows stand one under the other, each with its mark at its left: a tick for the two done, a dash for the vault.
        const rows = ["id:step-setup-code", "id:step-account", "id:step-vault"].map((row) => app.layout(row)!);
        expect(rows[0]!.y + rows[0]!.height).toBeLessThanOrEqual(rows[1]!.y);
        expect(rows[1]!.y + rows[1]!.height).toBeLessThanOrEqual(rows[2]!.y);
        expect(app.shows("id:step-setup-code >> id:mark-done")).toBe(true);
        expect(app.shows("id:step-account >> id:mark-done")).toBe(true);
        expect(app.shows("id:step-vault >> id:mark-later")).toBe(true);
        expect(app.shows("id:step-vault >> id:mark-done")).toBe(false);
        // The list is as wide as a form's card at most, and the lines under it are no wider.
        const list = app.layout("id:steps-so-far")!;
        expect(list.width).toBeLessThanOrEqual(560);
        expect(app.layout("id:until-then")!.width).toBeLessThanOrEqual(560);
        expect(app.layout("id:screen-line")!.width).toBeLessThanOrEqual(720);
        // Sign out comes after what the page says, and "Signed in as" after the button, so the button never moves.
        const button = app.layout("id:sign-out")!;
        const who = app.layout("id:signed-in-as")!;
        expect(button.y).toBeGreaterThan(app.layout("id:until-then")!.y);
        expect(who.y > button.y || who.x >= button.x + button.width).toBe(true);
        await fits(app, width, ["id:sign-out", "id:theme"]);
      });

      test(`a step that this page has no screen for, at ${width} points wide, in the ${scheme} theme: the page says to reload, and keeps Sign out`, async () => {
        const { app } = await openApp({ width, height: TALL, colorScheme: scheme, fake: { state: state({ signed_in: true, organisation_name: COMPANY, next_step: "model_choice" }) } });
        await app.waitFor("id:signed-in-as");
        expect(app.texts()).toContain(words.screens.later.title);
        expect(app.texts()).toContain(words.screens.later.noScreen);
        expect(app.shows("id:steps-so-far")).toBe(false);
        await fits(app, width, ["id:sign-out"]);
      });

      test(`a note at ${width} points wide, in the ${scheme} theme, is no wider than the card under it, and starts at the card's left edge`, async () => {
        const { app } = await openSignedIn({ width, height: TALL, colorScheme: scheme });
        await app.press("id:sign-out");
        await app.waitFor("id:sign-in-notice");
        await app.waitFor(`text:${words.screens.signIn.signedOut}`);
        const note = app.layout("id:sign-in-notice")!;
        expect(note.width).toBeLessThanOrEqual(560);
        expect(note.x).toBe(app.layout("id:screen-line")!.x);
      });

      test(`the sign-in's card at ${width} points wide, in the ${scheme} theme, stands as far under its button as over it: an empty line takes no room`, async () => {
        const { app } = await openSignIn({ width, height: TALL, colorScheme: scheme });
        const button = app.layout("id:sign-in")!;
        const line = app.layout("id:screen-line")!;
        const lost = app.layout("id:sign-in-lost")!;
        const over = button.y - (line.y + line.height);
        // Under the button at 390 points stands the line that says what the press does, which wraps there.
        const note = app.layout(`text:${words.signIn.note}`)!;
        const under = lost.y - Math.max(button.y + button.height, note.y + note.height);
        expect(under).toBe(over);
      });
    }
  }

  test("the longest sentences of the sign-in and the reset are the ones these cases show", () => {
    const problems = [errorSentences.sign_in_expired, errorSentences.sign_in_refused, errorSentences.sign_in_busy];
    expect(problems.reduce((longest, sentence) => (sentence.length > longest.length ? sentence : longest))).toBe(errorSentences.sign_in_refused);
    const codes = [errorSentences.reset_code_malformed, errorSentences.reset_code_wrong, errorSentences.reset_code_expired, words.reset.empty];
    expect(codes.reduce((longest, sentence) => (sentence.length > longest.length ? sentence : longest))).toBe(errorSentences.reset_code_expired);
  });
});
