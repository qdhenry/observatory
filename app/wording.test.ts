// The wording file: a sentence for every error code the server has, plain words that name their
// fix, and one word for one thing.

import { describe, expect, test } from "nsh/test";
import type { ErrorCode } from "./api/generated/ErrorCode";
import { errorCodes } from "./api/generated/errorCodes";
import { SETUP_STEPS } from "./api/setupState";
import { errorSentences, sentenceForError, stepOf, unknownErrorSentence, words } from "./wording";

// `nsh check app` also fails when a code of the generated type has no sentence: `errorSentences`
// is checked against `Record<ErrorCode, string>`. These two lines fail it when a sentence is left
// for a code the server no longer has.
type Stale = Exclude<keyof typeof errorSentences, ErrorCode>;
const noStaleSentence: [Stale] extends [never] ? true : false = true;

/** Words a person setting up Observatory should not have to read. */
const JARGON = /\b(api|http|endpoint|status code|error code|json|exception|null|undefined|stack|payload|request id)\b/i;

/** Other words for a thing that has its one word (see the top of wording.ts). */
const OTHER_WORDS = /\b(Observatory server|the backend|the system|reply|retry|identifier|reference)\b/i;

/**
 * The first words of a sentence that tells the person what to do. "Keep" since step F3: the one
 * thing to do once an account exists that this browser is not signed in to is to keep its passkey.
 */
const ACTION = /^(Press|Reload|Wait|Check|Open|Ask|Note|Search|Sign in|Run|Type|Keep)\b/;

function sentences(text: string): string[] {
  return text.split(/(?<=\.)\s+/);
}

/** Every sentence of a failure: the error codes, the unknown code, and the problems of a request. */
const FAILURES: [string, string][] = [
  ...Object.entries(errorSentences),
  ["an unknown code", unknownErrorSentence],
  ["unreachable", words.problems.unreachable],
  ["timeout", words.problems.timeout],
  ["unreadable", words.problems.unreadable],
  ["no request id", words.problems.noRequestId],
  ["first steps missing", words.problems.firstStepsMissing],
  ["an empty setup code", words.setupCode.empty],
  ["a setup code with a U", words.setupCode.hasU],
  ["a wrong setup code sent again unchanged", words.setupCode.unchanged],
  ["a claim ticket the browser did not keep", words.setupCode.notKept],
  ["a setup code sent to an install claimed already", words.screens.signIn.claimedAlready],
  ["step 2 without a name", words.account.nameMissing],
  ["step 2 without a work email", words.account.emailMissing],
  ["step 2 without the company's name", words.account.organisationMissing],
  ["a prompt closed or run out of time", words.account.cancelled],
  ["a prompt the browser never answered", words.account.noAnswer],
  ["a browser that cannot make passkeys here", words.account.passkey.unsupported],
  ["a device that holds the passkey already", words.account.passkey.exists],
  ["a passkey refused at this address", words.account.passkey.security],
  ["a device that cannot keep the passkey", words.account.passkey.unsuitable],
  ["a passkey the browser could not make", words.account.passkey.failed],
  ["options that end too soon", words.account.ending],
  ["step 2 found the install claimed by another page", words.screens.signIn.claimedFirst],
  ["an account made that this browser is not signed in to", words.screens.signIn.createdNotSignedIn],
];

describe("error codes", () => {
  test("every code of the server's error type has a sentence of its own", () => {
    expect(errorCodes.length).toBeGreaterThan(0);
    expect(noStaleSentence).toBe(true);
    for (const code of errorCodes) {
      expect(Object.hasOwn(errorSentences, code)).toBe(true);
      expect(sentenceForError(code)).toBe(errorSentences[code]);
      expect(sentenceForError(code)).not.toBe(unknownErrorSentence);
    }
    expect(Object.keys(errorSentences).sort()).toEqual([...errorCodes].sort());
  });

  test("a code the app does not know gets the safe sentence, also one named like a property of every object", () => {
    for (const code of ["teapot", "", "toString", "constructor", "__proto__", "hasOwnProperty"]) {
      expect(sentenceForError(code)).toBe(unknownErrorSentence);
    }
  });
});

describe("failures", () => {
  test("every failure names its fix: one of its sentences says what to do", () => {
    for (const [name, text] of FAILURES) {
      expect([name, sentences(text).some((sentence) => ACTION.test(sentence))]).toEqual([name, true]);
    }
  });

  test("one thing has one word: the server is the server, the request's id is its id", () => {
    for (const [name, text] of FAILURES) {
      expect([name, OTHER_WORDS.test(text)]).toEqual([name, false]);
      // "Observatory" is the product's name only: a failure is the server's or this page's.
      expect([name, /Observatory/.test(text)]).toEqual([name, false]);
    }
    // The server's timeout and an answer that never came are one thing, and read the same.
    expect(words.problems.timeout).toBe(errorSentences.timeout);
  });

  test("each failure is plain: whole sentences, short, without jargon, and no two read the same", () => {
    for (const [name, text] of FAILURES) {
      expect([name, /^[A-Z].*\.$/.test(text)]).toEqual([name, true]);
      expect([name, JARGON.test(text)]).toEqual([name, false]);
      for (const sentence of sentences(text)) expect([name, sentence.split(" ").length <= 20]).toEqual([name, true]);
    }
    const distinct = FAILURES.filter(([name]) => name !== "timeout").map(([, text]) => text);
    expect(new Set(distinct).size).toBe(distinct.length);
  });
});

describe("the other words", () => {
  test("the bar names Observatory until the company's name is known", () => {
    expect(words.shell.settingUp(null)).toBe("Setting up Observatory");
    expect(words.shell.settingUp("Example Co.")).toBe("Setting up Example Co.");
  });

  test("every line a person reads on the screens is plain", () => {
    const lines = [
      words.desktop.line,
      words.shell.saved,
      words.problems.searchLog,
      words.problems.same,
      words.setupCode.hint,
      words.setupCode.draftKept,
      words.account.allNeeded,
      words.account.emailHint,
      words.account.passkeyNote,
      words.account.emergencyNote,
      words.account.ready,
      ...Object.values(words.screens).flatMap((entry) => (typeof entry === "string" ? [entry] : [entry.line])),
    ];
    for (const text of lines) {
      expect([text, /^[A-Z].*[.:]$/.test(text)]).toEqual([text, true]);
      expect([text, JARGON.test(text)]).toEqual([text, false]);
      for (const sentence of sentences(text)) expect([text, sentence.split(" ").length <= 20]).toEqual([text, true]);
    }
  });

  test("the words of the setup code's form are short and plain, and what it says while it waits ends in an ellipsis", () => {
    for (const label of [
      words.setupCode.label,
      words.setupCode.send,
      words.account.send,
      words.account.nameLabel,
      words.account.emailLabel,
      words.account.organisationLabel,
      words.problems.retry,
    ]) {
      expect([label, /^[A-Z][a-z]+( [a-z]+){0,2}$/.test(label)]).toEqual([label, true]);
    }
    for (const waiting of [
      words.setupCode.sending,
      words.setupCode.checking,
      words.loading,
      words.account.waiting,
      words.account.creating,
      words.account.preparing,
      words.account.makingPasskey,
      words.account.creatingAccount,
    ]) {
      expect([waiting, /^[A-Z][^.]*…$/.test(waiting)]).toEqual([waiting, true]);
    }
    // The sentences about the code name the form's button, Continue; a problem's names Try again.
    for (const sentence of [errorSentences.setup_code_malformed, errorSentences.setup_code_wrong, words.setupCode.empty]) {
      expect(sentence).toContain(`press ${words.setupCode.send}`);
    }
    expect(errorSentences.busy).toContain(`press ${words.problems.retry}`);
    // The field is empty after a code the server took, so this problem asks for the code again.
    expect(words.setupCode.notKept).toContain(`type the code again and press ${words.setupCode.send}`);
  });

  test("the sentences of step 2 name its button, or Try again where trying again can help, and promise no sign-in", () => {
    const fields = [errorSentences.name_malformed, errorSentences.email_malformed, errorSentences.organisation_name_malformed];
    const passkey = [
      errorSentences.passkey_expired,
      errorSentences.passkey_refused,
      errorSentences.passkey_not_discoverable,
      errorSentences.passkey_busy,
    ];
    // A code of a field names the form's button, after the fix in that field.
    for (const sentence of fields) expect(sentence).toContain(`press ${words.account.send}.`);
    // A code of the passkey is a problem, whose button reads Try again.
    const pressRetry = new RegExp(`\\b[Pp]ress ${words.problems.retry}\\b`);
    for (const sentence of passkey) expect([sentence, pressRetry.test(sentence)]).toEqual([sentence, true]);
    // Trying again cannot help a field, a ticket that is gone or an account that was made.
    for (const sentence of [...fields, errorSentences.claim_ticket_expired, errorSentences.claimed_by_you]) {
      expect([sentence, sentence.includes(words.problems.retry)]).toEqual([sentence, false]);
    }
    // A claim ticket lasts 30 minutes from the setup code, which is typed again after them.
    expect(errorSentences.claim_ticket_expired).toContain("in the last 30 minutes");
    expect(errorSentences.claim_ticket_expired).toContain("Type the setup code again.");
    // The server signs a person in since step D2, but the app's sign-in screen is step F4, which
    // is not built: the sentence for an answer that was lost promises no sign-in until then.
    expect(errorSentences.claimed_by_you).not.toMatch(/\bsign in\b/i);
    expect(errorSentences.claimed_by_you).toContain("Reload the page");
  });

  test("the sentences of the sign-in name Try again where trying again can help, and never say whether a passkey exists", () => {
    const pressRetry = new RegExp(`\\b[Pp]ress ${words.problems.retry}\\b`);
    // The page asks for new options before it tries again, so trying again can help each of these.
    for (const sentence of [errorSentences.sign_in_expired, errorSentences.sign_in_refused, errorSentences.sign_in_busy]) {
      expect([sentence, pressRetry.test(sentence)]).toEqual([sentence, true]);
    }
    // A second press cannot give a recovery code, nor a session that ended.
    for (const sentence of [errorSentences.recovery_code_required, errorSentences.not_signed_in]) {
      expect([sentence, sentence.includes(words.problems.retry)]).toEqual([sentence, false]);
    }
    // One code stands for every failure of the passkey: its sentence names none of them.
    expect(errorSentences.sign_in_refused).not.toMatch(/\b(unknown|deleted|exists?|not found|no such|signature|counter)\b/i);
    // Options last 10 minutes (`LIFETIME` in crates/observatory-server/src/passkey.rs), a session
    // 12 hours without use and 7 days in all (crates/observatory-server/src/session.rs).
    expect(errorSentences.sign_in_expired).toContain("10 minutes");
    expect(errorSentences.not_signed_in).toContain("12 hours without use or 7 days in all");
    expect(errorSentences.not_signed_in).toContain("Sign in again.");
  });

  test("step 2's own words: a missing field names the button, a problem of the browser Try again where it can help, and nothing promises a sign-in", () => {
    for (const sentence of [words.account.nameMissing, words.account.emailMissing, words.account.organisationMissing]) {
      expect(sentence).toContain(`then press ${words.account.send}.`);
    }
    const pressRetry = new RegExp(`\\bPress ${words.problems.retry}\\b`);
    for (const sentence of [words.account.passkey.exists, words.account.passkey.unsuitable, words.account.passkey.failed]) {
      expect([sentence, pressRetry.test(sentence)]).toEqual([sentence, true]);
    }
    // Trying again cannot help a browser without passkeys, a wrong address, or a ticket that ends.
    for (const sentence of [words.account.passkey.unsupported, words.account.passkey.security, words.account.ending]) {
      expect([sentence, sentence.includes(words.problems.retry)]).toEqual([sentence, false]);
    }
    // A closed prompt is no problem: the button keeps its words, and the sentence names them.
    expect(words.account.cancelled).toContain(`Press ${words.account.send}`);
    // The same for a prompt the browser never answered: the app closed it, and the form is as it was.
    expect(words.account.noAnswer).toContain(`Press ${words.account.send}`);
    expect(words.account.noAnswer).toContain("No passkey was made");
    expect(words.account.noAnswer).not.toContain(words.problems.retry);
    // The account exists, but the app's sign-in is step F4: the note says to keep the passkey, and promises no sign-in.
    for (const sentence of [words.screens.signIn.createdNotSignedIn, words.account.passkeyNote]) {
      expect([sentence, /\bsigns? (you )?in\b/i.test(sentence)]).toEqual([sentence, false]);
    }
    expect(words.screens.signIn.createdNotSignedIn).toContain("Keep the passkey you just made");
    // What step 1 says once step 2 sent the person back: the time matches the app's (SetupApp.tsx).
    expect(words.setupCode.draftKept).toContain("15 minutes");
    expect(words.account.ending).toContain("less than 5 minutes");
  });

  test("a command to type stands between backticks, which come in pairs, and nowhere else", () => {
    const all = [
      ...Object.values(errorSentences),
      ...FAILURES.map(([, text]) => text),
      words.screens.setupCode.line,
      words.setupCode.hint,
      words.account.emergencyNote,
      words.account.passkeyNote,
    ];
    for (const text of all) expect([text, (text.match(/`/g) ?? []).length % 2]).toEqual([text, 0]);
    for (const text of all.filter((sentence) => sentence.includes("`"))) {
      for (const command of text.match(/`[^`]*`/g) ?? []) expect(command).toMatch(/^`observatory [a-z-]+`$/);
    }
  });

  test("step 1's line is true for a person sent back to it: the code works until the first account is made, within 24 hours", () => {
    expect(words.screens.setupCode.line).toContain("24 hours, until the first account is made");
    expect(words.screens.setupCode.line).not.toContain("works once");
  });
});

describe("where a step stands", () => {
  test("the number of a step and of all steps come from the app's one list of setup's ten steps", () => {
    expect(SETUP_STEPS).toHaveLength(10);
    expect(stepOf("setup_code")).toBe("Step 1 of 10.");
    expect(stepOf("account")).toBe("Step 2 of 10.");
    expect(stepOf("vault")).toBe("Step 3 of 10.");
    expect(stepOf("first_system")).toBe("Step 10 of 10.");
    expect(words.screens.setupCode.line.startsWith(stepOf("setup_code"))).toBe(true);
    expect(words.screens.account.line.startsWith(stepOf("account"))).toBe(true);
    expect(words.screens.vault.line.startsWith(stepOf("vault"))).toBe(true);
  });
});
