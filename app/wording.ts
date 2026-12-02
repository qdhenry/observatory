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
import { SETUP_STEPS, type SetupStep } from "./api/setupState";

/** The product's name. It is a name, not a sentence, and is never translated. */
export const PRODUCT = "Observatory";

/**
 * Where a step stands among setup's steps: "Step 1 of 10.". Both numbers come from the app's one
 * list of steps, so they cannot drift from it. Setup has ten steps by Q's decision of 2026-11-28
 * (PRODUCT.md); a server of phase 2 has the first two.
 */
export function stepOf(step: SetupStep): string {
  return `Step ${SETUP_STEPS.indexOf(step) + 1} of ${SETUP_STEPS.length}.`;
}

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
  // The codes of step 1 of setup, whose form has one field and one button (app/setup/
  // SetupCodeScreen.tsx). The first three are about the code in the field, and name its button,
  // Continue. `busy` is not about the code: the form shows it as a problem, whose button reads
  // Try again. `already_claimed` leads to the sign-in, which says why (`words.screens.signIn`).
  // A command to type stands between backticks, and is shown in the monospaced font (ui/Sentence.tsx).
  setup_code_malformed:
    "That is not a setup code. A setup code has 8 letters and digits, such as ABCD-1234. Check what you typed or pasted, then press Continue.",
  setup_code_wrong:
    "This setup code is wrong. Check it against the newest code printed on the server, then press Continue.",
  setup_code_expired:
    "No setup code works now. There is none, or the last one is older than 24 hours or was cancelled after 30 wrong tries. Run `observatory setup-code` on the server for a new one, or ask whoever runs the server. Then type the new code here.",
  // Until step D4 the server cannot reset the first org admin's passkey, so the sentence names no command.
  already_claimed:
    "The first org admin's account exists already, so a setup code is no longer needed. Sign in if that account is yours. If it is not, or its passkey is lost, ask the person who set up this install.",
  // `busy` comes at step 1, while other setup codes are checked, and can come at any later step
  // that waits for the same lock: the sentence fits each. Was "The server is busy checking other
  // setup codes, and did not check yours. …" until step F3, where it named the wrong thing.
  busy: "The server is busy with other requests, and did not finish yours. Wait a moment, then press Try again.",
  wrong_host:
    "This page was opened at another address than the server's. Open the address the server was set up with, then go on there.",
  wrong_origin:
    "The server refused this request because it came from another site. Type the server's address into your browser, then do it again there.",
  // The codes of step 2 of setup, the account and its passkey (step D1 of the plan). Step F3 builds
  // its form: three fields and one button, Create a passkey (`words.account.send`), which makes the
  // passkey and creates the account. The three codes of the fields are each about one field, and
  // name that button. The four codes of the passkey are not about a field: the form shows each as
  // a problem, whose button reads Try again, as step 1's does, and trying again can help each.
  // Step 2's button reads Try again under every sentence that says to press Try again, and under
  // no other (`namesRetry` in setup/accountFlow.ts): `busy` there too, which any route can answer.
  // `claim_ticket_expired` belongs with step 1's field, which takes the setup code again: a ticket
  // lasts 30 minutes after the code was accepted (crates/observatory-server/src/setup/ticket.rs).
  // A passkey request waits 10 minutes at most (`LIFETIME` in crates/observatory-server/src/passkey.rs).
  // `claimed_by_you` promises no sign-in yet. The server signs a person in since step D2, but the
  // app's sign-in screen is step F4, and until then that screen says that it is not built. F4
  // changes this sentence to say: sign in with the passkey you just made.
  claim_ticket_expired:
    "This browser holds no proof that the setup code was accepted in the last 30 minutes. Type the setup code again.",
  name_malformed:
    "Your name cannot be used: it needs 1 to 200 characters, on one line. Pasted text can hide characters that a name may not have. Type your name by hand, then press Create a passkey.",
  email_malformed:
    "Your work email cannot be used: it needs the form name@example.com, with no spaces. Check what you typed or pasted, then press Create a passkey.",
  organisation_name_malformed:
    "The company's name cannot be used: it needs 1 to 200 characters, on one line. Pasted text can hide characters that a name may not have. Type the company's name by hand, then press Create a passkey.",
  // Step 2 asks for a new passkey request as soon as the server says this, and uses a request only
  // while more than 5 of its 10 minutes are left, so the server lost it: it restarted, or newer
  // requests replaced it. Was "… It was used up, it ran out after 10 minutes, or the server
  // restarted. Press Try again, and this page asks for a new one." until step F3.
  passkey_expired:
    "The server no longer holds this page's passkey request, as after a restart. This page has asked for a new one. Press Try again.",
  passkey_refused:
    "The passkey that this browser made did not pass the server's checks. Press Try again. If it happens again, choose another device for the passkey, such as your phone, or use another browser.",
  passkey_not_discoverable:
    "This browser made a passkey that cannot be found without a typed name, so it cannot sign you in. Press Try again, and choose a device that can keep the passkey, such as your phone, or use another browser.",
  passkey_busy:
    "The server is busy with other tries to create the account, and did not create yours. Wait a moment, then press Try again.",
  claimed_by_you:
    "Your account was created, but this page did not get the server's answer, so you are not signed in. Keep the passkey you just made: the account has no other. Reload the page to see where setup stands.",
  // The codes of the sign-in (step D2 of the plan, crates/observatory-server/src/sign_in.rs). Step F4
  // builds its screen: one button, which asks the browser for a passkey. The first three are
  // problems, whose button reads Try again, and trying again can help each: the page asks for new
  // options first. `sign_in_refused` is every failure of the passkey, so its sentence may not say
  // which: the server never tells whether a passkey or an account exists. `recovery_code_required`
  // and `recovery_code_wrong` come only while single sign-on works, which phase 2 never turns on.
  // Since step D3 the server takes a recovery code with the passkey's answer
  // (crates/observatory-server/src/recovery.rs): the person types a code, and signs in again with
  // the passkey, because a sign-in request works once for a passkey that passes. One sentence stands
  // for every code that does not pass, wrong or used: the server never tells which. Was "… This
  // version of the server cannot take one yet. Ask whoever runs the server to update it." for
  // `recovery_code_required` until step D3. `not_signed_in` answers a page that acts for a person
  // without a session: it leads to the sign-in.
  sign_in_expired:
    "The server no longer takes this page's sign-in request. It was used, it ran out after 10 minutes, another tab replaced it, or the server restarted. Press Try again.",
  sign_in_refused:
    "The server could not sign you in with that passkey. Press Try again, and choose the passkey you made for this install. If it happens again, ask the person who set up this install.",
  sign_in_busy: "The server is busy with other sign-ins, and did not sign you in. Wait a moment, then press Try again.",
  recovery_code_required:
    "While single sign-on works, this account needs one of its recovery codes as well as the passkey. Type one of the codes of the recovery kit, then sign in again with the passkey.",
  recovery_code_wrong:
    "The server did not take that recovery code. It may be mistyped, or it was used before: each code works once. Type another code of the recovery kit, then sign in again with the passkey.",
  not_signed_in:
    "This page is not signed in, or its sign-in ended after 12 hours without use or 7 days in all. Sign in again.",
  // The codes of the reset of the first org admin (step D4 of the plan): a reset code, which
  // `observatory reset-admin` prints on the server, makes a new passkey in place of the lost one.
  // The three are about the code that was typed. They name no button: step F4 builds the form.
  // The passkey's own failures in a reset are the four codes of step 2's passkey.
  reset_code_malformed:
    "That is not a reset code. A reset code has 8 letters and digits, such as ABCD-1234. Check what you typed or pasted.",
  reset_code_wrong:
    "This reset code is wrong. Check it against the newest code that `observatory reset-admin` printed on the server.",
  reset_code_expired:
    "No reset code works now. There is none, or the last one was used, is older than 24 hours, or had 30 wrong tries. Run `observatory reset-admin` on the server for a new code, or ask whoever runs the server. Then type the new code here.",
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
      line: `${stepOf("setup_code")} The install printed it on the server. It works for 24 hours, until the first account is made.`,
    },
    account: {
      title: "Create your account",
      line: `${stepOf("account")} You become the first org admin. Later this is the emergency account.`,
    },
    signIn: {
      title: "Sign in to go on with setup",
      line: "Setup is saved on the server. Sign in with your passkey to go on where you stopped.",
      /** Said when a setup code was sent to an install that is claimed already: the app came here instead. */
      claimedAlready:
        "The setup code is no longer needed: the first org admin's account exists already. Sign in if that account is yours. If it is not, or its passkey is lost, ask the person who set up this install.",
      /** Said when step 2 heard `already_claimed`: another page made the first account before this one. */
      claimedFirst:
        "The first org admin's account was created from another page before this one, so yours was not made. Sign in if that account is yours. If it is not, ask the person who set up this install.",
      /**
       * Said when step 2 made the account, but this browser is not signed in: the server answered
       * `claimed_by_you` (the answer to the claim was lost), or the browser did not keep the
       * session. The server signs a person in since step D2, but until step F4 builds the app's
       * sign-in the screen below it says that it is not built, so this promises no sign-in.
       */
      createdNotSignedIn:
        "Your account was created, but this browser is not signed in. Keep the passkey you just made: it is the account's only way in.",
    },
    vault: {
      title: "Next: where Observatory keeps keys and passwords",
      line: `${stepOf("vault")} Setup goes on with the vault.`,
    },
    /** A step that this page has no words for: a newer server knows it. */
    later: {
      title: "Setup goes on",
      line: "Your account is ready. Setup goes on with the next step.",
    },
    /** Said on a screen whose form a later step of the plan builds. */
    notBuilt: "This part is not built yet.",
  },

  /**
   * The form of step 1: one field and one button. The sentences for the server's answers about
   * the code are in `errorSentences`; these are the form's own.
   */
  setupCode: {
    /** The field's label, shown above it and read as its name. */
    label: "Setup code",
    /** Under the label: what the code looks like, and what does not matter. */
    hint: "It has 8 letters and digits, such as ABCD-1234. Small letters, spaces and the hyphen are fine.",
    /** The button. After a problem that is not about the code it reads `words.problems.retry`. */
    send: "Continue",
    /** The button while the server checks the code. */
    sending: "Checking…",
    /** The line beside the button while the server checks the code, which a screen reader reads. */
    checking: "Checking the setup code…",
    /** The field is empty, or holds only spaces: nothing is sent. */
    empty: "Type the setup code that the install printed on the server, then press Continue.",
    /**
     * The server said `setup_code_malformed`, and what was sent has a U: the one letter that no
     * code has and that the server reads as no other symbol (it reads O as 0, I and L as 1).
     */
    hasU: "That is not a setup code: no setup code has the letter U. Check what you typed or pasted, then press Continue.",
    /** The server called this code wrong, and it reads the same since: it is not sent again, so no try is spent. */
    unchanged:
      "This is the code that was wrong a moment ago, so it was not sent again. Check it against the newest code on the server, then change it.",
    /**
     * The server gave this browser a claim ticket, and then said it holds none: the browser refused
     * its cookie. The field was emptied when the server took the code, so the code is typed again.
     */
    notKept:
      "The server accepted the code, but this browser did not keep the proof of it. Check that this browser allows cookies for this address, then type the code again and press Continue.",
    /**
     * Added to the note of step 1 when step 2 sent the person back with fields typed: the app
     * keeps them in the page's memory for this long, and fills them in again at step 2.
     */
    draftKept: "What you typed at step 2 stays on this page for 15 minutes.",
  },

  /**
   * The form of step 2, which step F3 builds: the person's name, the work email, the company's
   * name, and one button. The sentences for the server's answers are in `errorSentences`.
   */
  account: {
    /** Above the fields: NSH has no "required" state, so the form says it in words. */
    allNeeded: "All three fields are needed.",
    nameLabel: "Your name",
    emailLabel: "Work email",
    /** Under the email's label: the browser shows the passkey under this address. */
    emailHint: "Your passkey is saved under this address.",
    organisationLabel: "Company name",
    /**
     * The button, as step 2 of the prototype names it (docs/prototype/Setup.dc.html): it makes the
     * passkey and creates the account. After a problem that trying again can help it reads
     * `words.problems.retry`.
     */
    send: "Create a passkey",
    /** Beside the button, as the prototype has it, without its promise of a sign-in, whose screen step F4 builds. */
    passkeyNote: "No password: your device keeps the passkey, and your fingerprint, face or PIN unlocks it.",
    /** The prototype's boxed note at the end of the form. */
    emergencyNote:
      "Once single sign-on works, use this account only when sign-in breaks. It then needs this passkey and a code from the recovery kit. Each use is flagged in the audit log.",
    /** The button while the browser makes the passkey, and while the server creates the account. */
    waiting: "Waiting…",
    creating: "Creating…",
    /** The line beside the button, which a screen reader reads by itself. */
    preparing: "Getting the passkey ready…",
    ready: "The passkey can be made now. Press Create a passkey.",
    makingPasskey: "Waiting for your browser to make the passkey…",
    creatingAccount: "Creating your account…",
    /** The browser's prompt was closed or ran out of time (`NotAllowedError`). Not a problem: the person chose so. */
    cancelled:
      "No passkey was made: the prompt was closed or ran out of time. Nothing is lost. Press Create a passkey when you are ready.",
    /**
     * The browser gave no answer at all, 30 seconds past the 300 that the prompt may take
     * (`PROMPT_LIMIT_MS` in setup/accountFlow.ts): the app closed the prompt, and takes the fields back.
     */
    noAnswer:
      "No passkey was made: your browser gave no answer for more than 5 minutes. Nothing is lost. Press Create a passkey to start again.",
    /** A field the app can tell is not filled in, after the press. Each names the button. */
    nameMissing: "Type your name, then press Create a passkey.",
    emailMissing: "Type your work email, such as name@example.com, then press Create a passkey.",
    organisationMissing: "Type the company's name, then press Create a passkey.",
    /** What the browser said instead of a passkey (app/web/host.js). */
    passkey: {
      unsupported:
        "This browser cannot make passkeys here. Open the server's address in a recent Chrome or Safari, on this device or another.",
      exists:
        "The device you chose says it holds this passkey already. Press Try again, and choose another device, such as your phone.",
      security:
        "This browser refused to make a passkey at this address. Open the address the server was set up with, and create the passkey there.",
      unsuitable:
        "The device you chose cannot keep this kind of passkey. Press Try again, and choose another device, such as your phone.",
      failed: "This browser could not make the passkey. Press Try again. If it happens again, use another browser or device.",
    },
    /**
     * Step 1's note when the options came with 300 seconds or fewer: the claim ticket, or its setup
     * code, ends too soon for the browser's prompt (`NEW_OPTIONS_BEFORE_SECONDS`).
     */
    ending:
      "The proof that the setup code was accepted ends in less than 5 minutes: too soon to make a passkey. Type the setup code again. If this comes back, run `observatory setup-code` on the server for a new code.",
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
