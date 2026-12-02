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
  // The sentence names no command: the sign-in it leads to offers the reset, and names `observatory reset-admin` there (step F4).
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
  // `claimed_by_you` says to sign in with the passkey just made, since step F4 built the sign-in.
  // Was "… Keep the passkey you just made: the account has no other. Reload the page to see where
  // setup stands." until then, when the app had no sign-in screen.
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
    "Your account was created, but this page did not get the server's answer, so you are not signed in. Reload the page, then sign in with the passkey you just made.",
  // The codes of the sign-in (step D2 of the plan, crates/observatory-server/src/sign_in.rs). Step F4
  // built its screen (setup/SignInScreen.tsx): one button, Sign in (`words.signIn.send`), which
  // asks the browser for a passkey. The first three are problems, whose button reads Try again, and
  // trying again can help each: the page asks for new options first. `sign_in_refused` is every
  // failure of the passkey, so its sentence may not say which: the server never tells whether a
  // passkey or an account exists. `recovery_code_required` and `recovery_code_wrong` come only
  // while single sign-on works, which phase 2 never turns on: the screen then shows a field for a
  // code of the recovery kit, with the sentence as the field's error, so each names the form's
  // button. Since step D3 the server takes the code with the passkey's answer
  // (crates/observatory-server/src/recovery.rs). One sentence stands for every code that does not
  // pass, wrong, used or unreadable: the server never tells which. Was "… This version of
  // the server cannot take one yet. Ask whoever runs the server to update it." until step F4.
  // `not_signed_in` answers a page that acts for a person without a session: it leads to the
  // sign-in, as that screen's note.
  sign_in_expired:
    "The server no longer takes this page's sign-in request. It was used, it ran out after 10 minutes, another tab replaced it, or the server restarted. Press Try again.",
  sign_in_refused:
    "The server could not sign you in with that passkey. Press Try again, and choose the passkey you made for this install. If it happens again, ask the person who set up this install.",
  sign_in_busy: "The server is busy with other sign-ins, and did not sign you in. Wait a moment, then press Try again.",
  recovery_code_required:
    "While single sign-on works, this account needs a code from its recovery kit as well as the passkey. Type one of the codes, then press Sign in.",
  recovery_code_wrong:
    "The server did not take this recovery code. It may be mistyped, or used already: each code works once. Check it against the recovery kit, or type another code, then press Sign in.",
  not_signed_in:
    "This page is not signed in, or its sign-in ended after 12 hours without use or 7 days in all. Sign in again.",
  // The codes of the reset of the first org admin (step D4 of the plan): a reset code, which
  // `observatory reset-admin` prints on the server, makes a new passkey in place of the lost one.
  // The three are errors of the reset's field (setup/ResetScreen.tsx, step F4). `reset_code_malformed`
  // and `reset_code_wrong` name its button, Check the code (`words.reset.check`);
  // `reset_code_expired` names the command that makes a new code. None says Try again. A code is
  // cancelled after 30 wrong tries (crates/observatory-server/src/reset.rs).
  // The passkey's own failures in a reset are the four codes of step 2's passkey.
  reset_code_malformed:
    "That is not a reset code. Check what you typed or pasted against the code printed on the server, then press Check the code.",
  reset_code_wrong: "This reset code is wrong. Check it against the newest code printed on the server, then press Check the code.",
  reset_code_expired:
    "This reset code no longer works. It is older than 24 hours, or it was used, replaced or cancelled. Run `observatory reset-admin` on the server for a new code, then type it here.",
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
       * session. Was "… Keep the passkey you just made: it is the account's only way in." until
       * step F4 built the sign-in under it.
       */
      createdNotSignedIn:
        "Your account was created, but this browser is not signed in. Sign in with the passkey you just made: it is the account's only way in.",
      /** Said after a reset: nobody is signed in by it, and the old passkey is gone. */
      resetDone:
        "Your new passkey is saved. It is now the account's only way in: the old passkey no longer works. Sign in with the new passkey.",
      /** Said after the person signed out. */
      signedOut: "You are signed out.",
    },
    /** The reset of the first org admin's passkey, which the sign-in leads to (setup/ResetScreen.tsx). */
    reset: {
      title: "Create a new passkey with a reset code",
      line: "Use this when the first org admin's passkey is lost. The new passkey takes the place of the old one.",
    },
    /**
     * The page of a signed-in person in phase 2 (step F5): steps 1 and 2 are done, and no server of
     * this version has step 3. The line names no date. Was "Next: where Observatory keeps keys and
     * passwords" and "… Setup goes on with the vault." until step F5: setup does not go on in this
     * version, so the title says what is done and the line what waits. `words.after` has the rest.
     */
    vault: {
      title: "The first two steps of setup are done",
      line: `${stepOf("vault")} The next step, the vault, comes with a later version of Observatory.`,
    },
    /** A step that this page has no words for: a newer server knows it. */
    later: {
      title: "Setup goes on",
      line: "Your account is ready. Setup goes on with the next step.",
      /**
       * In the card: the server names a step that this page has no screen for, so the page is older
       * than the server. Was "This part is not built yet." (`notBuilt`) until step F5.
       */
      noScreen: `This page has no screen for the next step of setup. ${RELOAD}`,
    },
  },

  /**
   * What the vault's page says under its heading (setup/screens.tsx, step F5): the three steps,
   * each with what is true of it now, and what the person can do until a later version brings
   * step 3. Each step's sentence starts with where the step stands, in words: the mark beside it
   * only adds a picture. Nothing here names a date or promises what is not built.
   */
  after: {
    /** The list's name, for a screen reader. */
    stepsLabel: "Where setup stands",
    setupCode: { name: "Setup code", text: "Done. The server accepted your setup code. No code is needed now." },
    account: { name: "Your account", text: "Done. Your account is saved, and your device keeps its passkey." },
    vault: {
      name: "Vault",
      text: "Not in this version. The vault is where Observatory keeps keys and passwords.",
    },
    /** Under the list: nothing is lost, and how to come back. */
    untilThen:
      "Nothing is lost, and you can close this page. To come back, open the server's address in your browser and sign in with your passkey.",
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
    /**
     * Beside the button, with the prototype's promise ("No password. Your device's fingerprint,
     * face or PIN signs you in."), which is true since step F4 built the sign-in. Was "… and your
     * fingerprint, face or PIN unlocks it." until then.
     */
    passkeyNote: "No password: your device keeps the passkey, and your fingerprint, face or PIN signs you in.",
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

  /**
   * The sign-in, which step F4 builds (setup/SignInScreen.tsx): one button, and a field for a code
   * of the recovery kit once the server asks for one. The sentences for the server's answers are
   * in `errorSentences`.
   */
  signIn: {
    /** The button. After a problem that trying again can help it reads `words.problems.retry`. */
    send: "Sign in",
    /** Beside the button: what the press does. */
    note: "Your browser asks for the passkey you made for this install.",
    /** The button while the browser asks for the passkey, and while the server signs the person in. */
    waiting: "Waiting…",
    sending: "Signing in…",
    /** The line under the button, which a screen reader reads by itself. */
    preparing: "Getting the sign-in ready…",
    ready: "The sign-in is ready now. Press Sign in.",
    askingPasskey: "Waiting for your browser to give the passkey…",
    signingIn: "Signing you in…",
    /** The browser's prompt was closed or ran out of time. Not a problem: the person chose so. */
    cancelled: "You are not signed in: the prompt was closed or ran out of time. Press Sign in when you are ready.",
    /** The browser gave no answer at all within `PROMPT_LIMIT_MS`: the app closed the prompt. */
    noAnswer: "You are not signed in: your browser gave no answer for more than 5 minutes. Press Sign in to start again.",
    /** The server signed the person in, and then said this browser is not signed in: the browser refused the session's cookie. */
    notKept:
      "The server signed you in, but this browser did not keep the sign-in. Check that this browser allows cookies for this address, then press Sign in.",
    /** The field that the screen shows once the server answers `recovery_code_required`. */
    codeLabel: "Recovery code",
    /** A recovery code is 16 symbols, shown as `XXXX-XXXX-XXXX-XXXX` (step D3). */
    codeHint:
      "It has 16 letters and digits, such as ABCD-1234-EFGH-5678, and works once. Your browser asks for the passkey again when you press Sign in.",
    /** The field is empty, or holds more than the server takes: nothing is sent, and no passkey is asked for. */
    codeMissing: "Type a code from the recovery kit, then press Sign in.",
    codeTooLong: "That is not a recovery code: it is too long. Check what you typed or pasted, then press Sign in.",
    /** What the browser said instead of the passkey's answer (app/web/host.js). */
    passkey: {
      unsupported:
        "This browser cannot use passkeys here. Open the server's address in a recent Chrome or Safari, on the device that keeps your passkey.",
      security:
        "This browser refused to use a passkey at this address. Open the address the server was set up with, and sign in there.",
      failed:
        "This browser could not give the passkey. Press Try again. If it happens again, use another browser on the device that keeps your passkey.",
    },
    /** Under the form: the way in for a person whose passkey is lost, and the button that opens it. */
    lost: "Is the passkey lost? Run `observatory reset-admin` on the server for a reset code.",
    haveResetCode: "I have a reset code",
  },

  /**
   * The reset (setup/ResetScreen.tsx): one field for the reset code and one button, which checks
   * the code and then makes the new passkey. The sentences for the server's answers about the code
   * are in `errorSentences`.
   */
  reset: {
    /** Above the field: where a reset code comes from, and how long it works. */
    where: "Run `observatory reset-admin` on the server for a reset code. The code works once, within 24 hours.",
    label: "Reset code",
    hint: "Small letters, spaces and the hyphen are fine.",
    /** The button while no checked code is held, and once one is. After a problem that trying again can help it reads `words.problems.retry`. */
    check: "Check the code",
    create: "Create a passkey",
    /** The button while the server checks the code, the browser makes the passkey, and the server saves it. */
    checking: "Checking…",
    waiting: "Waiting…",
    saving: "Saving…",
    /** The line under the button, which a screen reader reads by itself. */
    checkingCode: "Checking the reset code…",
    accepted: "The reset code is right. Press Create a passkey to make the new passkey.",
    preparing: "Getting the passkey ready…",
    ready: "The new passkey can be made now. Press Create a passkey.",
    makingPasskey: "Waiting for your browser to make the new passkey…",
    savingPasskey: "Saving the new passkey…",
    /** The checked code waited more than 5 minutes for the press: the button reads Check the code again. */
    stale: "The check of the reset code is more than 5 minutes old. Press Check the code to check it again.",
    /** The field is empty, or holds only spaces: nothing is sent. */
    empty: "Type the reset code that the server printed, then press Check the code.",
    cancelled: "No passkey was made: the prompt was closed or ran out of time. Press Create a passkey when you are ready.",
    noAnswer: "No passkey was made: your browser gave no answer for more than 5 minutes. Press Create a passkey to start again.",
    /** The options came with 300 seconds or fewer: the code ends too soon for the browser's prompt. */
    ending:
      "This reset code ends in less than 5 minutes: too soon to make a passkey. Run `observatory reset-admin` on the server for a new code, then type it here.",
    /**
     * A reset was sent and its answer never reached the page, and the code no longer works since:
     * the server most likely saved the new passkey. The sentence names the way back to the sign-in
     * (`back`), and the command only for when the new passkey does not sign in.
     */
    maybeSaved:
      "The new passkey may be saved, although this page got no answer that says so. Press Back to sign-in, and sign in with the new passkey. If that does not work, run `observatory reset-admin` on the server for a new code.",
    /** The button that leads back to the sign-in. */
    back: "Back to sign-in",
  },

  /** What the page of a signed-in person says of them, and the sign-out (setup/SignedIn.tsx). */
  signedIn: {
    as: (name: string, email: string) => `Signed in as ${name}, ${email}.`,
    signOut: "Sign out",
    signingOut: "Signing out…",
    /** The server ended the session, and then said this browser is signed in still: answers that do not fit together. */
    still: "The server still takes this browser as signed in. Press Try again.",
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

  /**
   * The macOS app in phase 2: it cannot sign in yet, so setup happens in the browser. The app does
   * not know the server's address in this phase, so the notice says where a person finds it, and
   * shows none. Until step F5 the notice was one line: "This release of the desktop app cannot sign
   * in yet. Open the server's address in a web browser to set up Observatory." ("version" is the
   * one word since then, as on the vault's page.)
   */
  desktop: {
    title: "Set up Observatory in your browser",
    line: "This version of the desktop app cannot sign in yet.",
    open: "Open the server's address in a web browser, and set up Observatory there.",
    where: "The install printed the address on the server. If you do not have it, ask whoever runs the server.",
  },
} as const;
