// Every sentence that a person reads in the app, in one file, so that it stays in plain words.
//
// The server answers with error codes and never with a sentence: this file owns the sentences.
// The words follow PRODUCT.md: short sentences, everyday words, the fixed terms (setup, org admin,
// passkey) and no others. Screens are in English (decision O17 of the spec).
//
// One word for one thing:
// - "Observatory" is the product's name, and nothing else.
// - "the server" is where Observatory runs: where the install ran, where its log is.
// - "this page" is the app in the browser.
// - "id" is the request's id, which the server's log names each request by.
// - "Try again" is the button; a sentence that names it says "press Try again".
//
// Every sentence of a failure names what to do about it (the plan: "Every failure names its fix
// in plain words"). wording.test.ts holds the sentences to these rules.
//
// To add an error code: the server's error type gives it to app/api/generated/ErrorCode.ts. Then
// `nsh check app` fails here until `errorSentences` has one line for it, and `nsh test app` fails
// until that line is a plain sentence that names its fix.

import type { ErrorCode } from "./api/generated/ErrorCode";

/** The product's name. It is a name, not a sentence, and is never translated. */
export const PRODUCT = "Observatory";

/** What to do when this page and the server are of different versions. */
const RELOAD = "Reload the page, which loads the version the server has.";

/** The one sentence for an answer that did not come in time, from the server or not at all. */
const TOO_SLOW = "The server did not answer in time. Wait a minute, then press Try again.";

/**
 * What went wrong, for each error code the server answers with, and what to do about it. Every
 * code has its line: the type check fails when one is missing.
 */
export const errorSentences = {
  not_found: `This page asked for something the server does not have. ${RELOAD}`,
  method_not_allowed: `The server does not take this kind of request from this page. ${RELOAD}`,
  bad_request: `The server could not use what this page sent. ${RELOAD}`,
  not_ready:
    "The server is starting or stopping, or its database is not ready. Wait a minute, then press Try again. If it happens again, search the server's log for the id below.",
  timeout: TOO_SLOW,
  internal:
    "Something went wrong on the server. Press Try again. If it happens again, search the server's log for the id below.",
  // The codes of step 1 of setup. The person types the setup code there, so these name the code
  // and do not name the button of the form, which step F2 builds.
  setup_code_malformed:
    "A setup code has 8 letters and digits. A hyphen, spaces and small letters are fine. Check the code, then type it again.",
  setup_code_wrong:
    "This setup code is wrong. Check it and type it again: only the newest code works. After 30 wrong tries, the server cancels the code.",
  setup_code_expired:
    "The server has no setup code that works now. None was made, it is older than 24 hours, or it was cancelled. Run observatory setup-code on the server to make a new one, or ask whoever runs the server.",
  already_claimed:
    "The first org admin's account exists already. Sign in instead. If you lost your passkey, run observatory reset-admin on the server.",
  busy: "The server is busy checking other setup codes, and did not check yours. Wait a moment, then send your code again.",
  wrong_host:
    "This page was opened at another address than the server's. Open the address the server was set up with, then go on there.",
  wrong_origin:
    "The server refused this request because it came from another site. Type the server's address into your browser, then do it again there.",
} as const satisfies Record<ErrorCode, string>;

/** The sentence for a code that this version of the app does not know. */
export const unknownErrorSentence = `The server answered with a problem that this page does not know. ${RELOAD}`;

/** The sentence for an error code, or the safe sentence when the code is unknown. */
export function sentenceForError(code: string): string {
  return Object.hasOwn(errorSentences, code) ? errorSentences[code as ErrorCode] : unknownErrorSentence;
}

export const words = {
  product: PRODUCT,

  /** The browser tab's title for a screen. */
  pageTitle: (screen: string) => `${screen} · ${PRODUCT}`,

  /** The bar at the top of every setup screen. */
  shell: {
    /**
     * The bar names the company only for a browser that is signed in (Q's decision of 2026-11-29).
     * Before step 2 has saved the name, and for every browser that is not signed in, it says
     * "Setting up Observatory" (accepted choice 12).
     */
    settingUp: (organisation: string | null) => `Setting up ${organisation ?? PRODUCT}`,
    /** A toggle button: it reads the same in both themes, and says whether it is on. */
    darkTheme: "Dark theme",
    saved: "Saved after every step. You can stop and come back.",
  },

  /** While the app asks the server where setup stands. */
  loading: "Finding where setup stands…",

  /** The places setup can open at. Steps 1 and 2 and the vault use the prototype's words. */
  screens: {
    setupCode: {
      title: "Enter your setup code",
      line: "Step 1 of 10. The install printed it on the server. It works once, within 24 hours.",
    },
    account: {
      title: "Create your account",
      line: "Step 2 of 10. You become the first org admin. Later this is the emergency account.",
    },
    signIn: {
      title: "Sign in to go on with setup",
      line: "Setup is saved on the server. Sign in with your passkey to go on where you stopped.",
    },
    vault: {
      title: "Next: where Observatory keeps keys and passwords",
      line: "Step 3 of 10. Setup goes on with the vault.",
    },
    /** A step that this page has no words for: a newer server knows it. */
    later: {
      title: "Setup goes on",
      line: "Your account is ready. Setup goes on with the next step.",
    },
    /** Said on a screen whose form a later step of the plan builds. */
    notBuilt: "This part is not built yet.",
  },

  /** What a screen shows when its request to the server did not succeed. */
  problems: {
    /** The heading when the app cannot learn where setup stands. */
    setupStateTitle: "This page cannot show where setup stands",
    unreachable:
      "This page cannot reach the server. Check that the server is running and that this device can reach it. Then press Try again.",
    timeout: TOO_SLOW,
    unreadable:
      "The server's answer could not be read. Something between this device and the server may have changed it. Press Try again. If it happens again, ask whoever looks after your network.",
    /** Said above the id, which stands on a line of its own so it can be copied whole. */
    searchLog: "Search the server's log for this id:",
    noRequestId: "The answer came without an id. Note the time now, and look in the server's log at that time.",
    /** A signed-in browser whose first steps the server says are not done: an answer that cannot happen. */
    firstStepsMissing:
      "The server says you are signed in, but has no record that steps 1 and 2 of setup are done. Setup cannot go on from here. Ask whoever runs the server to search its log for the id below. Then press Try again.",
    retry: "Try again",
    /** The button while it asks the server again. */
    retrying: "Trying again…",
    /** Said when the server gave the same problem again. */
    same: "Tried again. The answer was the same.",
  },

  /** The macOS app in phase 2: it cannot sign in yet, so setup happens in the browser. */
  desktop: {
    title: "Set up Observatory in your browser",
    line: "This release of the desktop app cannot sign in yet. Open the server's address in a web browser to set up Observatory.",
  },
} as const;
