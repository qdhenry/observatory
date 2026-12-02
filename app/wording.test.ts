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
 * The first words of a sentence that tells the person what to do. "Keep" was among them from step
 * F3 to step F4: until the app had its sign-in, the one thing to do once an account existed that
 * the browser was not signed in to was to keep its passkey. Now such a sentence says to sign in.
 */
const ACTION = /^(Press|Reload|Wait|Check|Open|Ask|Note|Search|Sign in|Run|Type)\b/;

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
  // Step F4: the sign-in, the reset and the sign-out. The sentences of their codes are in `errorSentences`.
  ["a sign-in whose prompt was closed or ran out of time", words.signIn.cancelled],
  ["a sign-in whose prompt the browser never answered", words.signIn.noAnswer],
  ["a sign-in that the browser did not keep", words.signIn.notKept],
  ["a sign-in without its recovery code", words.signIn.codeMissing],
  ["a recovery code that is too long", words.signIn.codeTooLong],
  ["a browser that cannot use passkeys here", words.signIn.passkey.unsupported],
  ["a passkey refused at this address, at the sign-in", words.signIn.passkey.security],
  ["a passkey the browser could not give", words.signIn.passkey.failed],
  ["an empty reset code", words.reset.empty],
  ["a reset whose prompt was closed or ran out of time", words.reset.cancelled],
  ["a reset whose prompt the browser never answered", words.reset.noAnswer],
  ["a reset code that ends too soon", words.reset.ending],
  ["a reset code checked more than 5 minutes ago", words.reset.stale],
  ["a reset whose answer was lost, and whose code no longer works since", words.reset.maybeSaved],
  ["a sign-out after which the server says the browser is signed in", words.signedIn.still],
  // Step F5: a step that this page has no screen for.
  ["a next step that this page has no screen for", words.screens.later.noScreen],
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
      words.desktop.open,
      words.desktop.where,
      words.after.setupCode.text,
      words.after.account.text,
      words.after.vault.text,
      words.after.untilThen,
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
      words.screens.signIn.resetDone,
      words.screens.signIn.signedOut,
      words.signIn.note,
      words.signIn.ready,
      words.signIn.codeHint,
      words.signIn.lost,
      words.reset.where,
      words.reset.hint,
      words.reset.accepted,
      words.reset.ready,
      words.signedIn.as("Ada Byron", "ada@northwind.example"),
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
      words.signIn.send,
      words.signIn.codeLabel,
      words.reset.label,
      words.reset.check,
      words.reset.create,
      words.signedIn.signOut,
      words.after.setupCode.name,
      words.after.account.name,
      words.after.vault.name,
      words.after.stepsLabel,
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
      words.signIn.waiting,
      words.signIn.sending,
      words.signIn.preparing,
      words.signIn.askingPasskey,
      words.signIn.signingIn,
      words.reset.checking,
      words.reset.waiting,
      words.reset.saving,
      words.reset.checkingCode,
      words.reset.preparing,
      words.reset.makingPasskey,
      words.reset.savingPasskey,
      words.signedIn.signingOut,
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

  test("the sentences of step 2 name its button, or Try again where trying again can help, and an answer that was lost says to sign in", () => {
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
    // The account exists and the app has its sign-in since step F4: the sentence for an answer
    // that was lost says to sign in with the passkey just made. Until F4 it promised no sign-in.
    expect(errorSentences.claimed_by_you).toContain("Reload the page, then sign in with the passkey you just made.");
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
    // Since step F4 the sign-in has a field for the recovery code, whose error this sentence is: it
    // says what to type, and names the form's button.
    expect(errorSentences.recovery_code_required).toContain(`Type one of the codes, then press ${words.signIn.send}.`);
    // One code stands for every failure of the passkey: its sentence names none of them.
    expect(errorSentences.sign_in_refused).not.toMatch(/\b(unknown|deleted|exists?|not found|no such|signature|counter)\b/i);
    // Options last 10 minutes (`LIFETIME` in crates/observatory-server/src/passkey.rs), a session
    // 12 hours without use and 7 days in all (crates/observatory-server/src/session.rs).
    expect(errorSentences.sign_in_expired).toContain("10 minutes");
    expect(errorSentences.not_signed_in).toContain("12 hours without use or 7 days in all");
    expect(errorSentences.not_signed_in).toContain("Sign in again.");
  });

  test("step 2's own words: a missing field names the button, a problem of the browser Try again where it can help, and the notes say how the passkey signs in", () => {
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
    // The account exists, and the app has its sign-in since step F4: the sign-in's note says to
    // sign in with the passkey just made, and the line beside step 2's button has the prototype's
    // promise again. Until F4 both promised no sign-in.
    expect(words.screens.signIn.createdNotSignedIn).toContain("Sign in with the passkey you just made");
    expect(words.account.passkeyNote).toContain("signs you in");
    // What step 1 says once step 2 sent the person back: the time matches the app's (SetupApp.tsx).
    expect(words.setupCode.draftKept).toContain("15 minutes");
    expect(words.account.ending).toContain("less than 5 minutes");
  });

  test("the words of the sign-in, the reset and the sign-out: an error of a field names its form's button, a problem Try again only where it can help", () => {
    const pressRetry = new RegExp(`\\b[Pp]ress ${words.problems.retry}\\b`);
    // The sign-in's field: each error names the button, Sign in, and none Try again.
    for (const sentence of [
      errorSentences.recovery_code_required,
      errorSentences.recovery_code_wrong,
      words.signIn.codeMissing,
      words.signIn.codeTooLong,
    ]) {
      expect([sentence, sentence.includes(`then press ${words.signIn.send}.`)]).toEqual([sentence, true]);
      expect([sentence, sentence.includes(words.problems.retry)]).toEqual([sentence, false]);
    }
    // A recovery code that the server did not take: the sentence never says which of wrong, used or unreadable it was.
    expect(errorSentences.recovery_code_wrong).toContain("It may be mistyped, or used already");
    // The reset's field: the button reads Check the code under each error, or the sentence names the command.
    for (const sentence of [errorSentences.reset_code_malformed, errorSentences.reset_code_wrong, words.reset.empty]) {
      expect([sentence, sentence.includes(`then press ${words.reset.check}.`)]).toEqual([sentence, true]);
    }
    for (const sentence of [errorSentences.reset_code_expired, words.reset.ending, words.signIn.lost, words.reset.where]) {
      expect([sentence, sentence.includes("Run `observatory reset-admin` on the server")]).toEqual([sentence, true]);
    }
    for (const sentence of [...[errorSentences.reset_code_malformed, errorSentences.reset_code_wrong, errorSentences.reset_code_expired].filter((text) => text.startsWith("Th") && text.includes("reset code")), words.reset.ending, words.reset.empty]) {
      expect([sentence, sentence.includes(words.problems.retry)]).toEqual([sentence, false]);
    }
    // Problems whose button reads Try again, because trying again can help.
    for (const sentence of [words.signIn.passkey.failed, words.signedIn.still]) {
      expect([sentence, pressRetry.test(sentence)]).toEqual([sentence, true]);
    }
    // Trying again cannot help a browser without passkeys, a wrong address, or cookies that are refused.
    for (const sentence of [words.signIn.passkey.unsupported, words.signIn.passkey.security, words.signIn.notKept]) {
      expect([sentence, sentence.includes(words.problems.retry)]).toEqual([sentence, false]);
    }
    // A closed prompt is no problem: the button keeps its words, and the sentence names them.
    for (const sentence of [words.signIn.cancelled, words.signIn.noAnswer, words.signIn.ready]) {
      expect([sentence, sentence.includes(`Press ${words.signIn.send}`)]).toEqual([sentence, true]);
    }
    for (const sentence of [words.reset.cancelled, words.reset.noAnswer, words.reset.accepted, words.reset.ready]) {
      expect([sentence, sentence.includes(`Press ${words.reset.create}`)]).toEqual([sentence, true]);
    }
    // Once the check is too old, the button reads Check the code again, and the line says so.
    expect(words.reset.stale).toContain(`Press ${words.reset.check}`);
    expect(words.reset.stale).toContain("5 minutes");
    // A reset whose answer was lost may be saved: the sentence says so, names the way back to the
    // sign-in first, and the command only for when the new passkey does not sign in. It names
    // neither the form's button nor Try again: neither can help.
    expect(words.reset.maybeSaved).toContain("The new passkey may be saved");
    expect(words.reset.maybeSaved).toContain(`Press ${words.reset.back}, and sign in with the new passkey.`);
    expect(words.reset.maybeSaved.indexOf(words.reset.back)).toBeLessThan(words.reset.maybeSaved.indexOf("`observatory reset-admin`"));
    expect(words.reset.maybeSaved).toContain("If that does not work, run `observatory reset-admin` on the server for a new code.");
    for (const button of [words.problems.retry, words.reset.check, words.reset.create]) expect(words.reset.maybeSaved).not.toContain(button);
    // After a reset nobody is signed in: the note says that the new passkey is the only way in, and to sign in with it.
    expect(words.screens.signIn.resetDone).toContain("the account's only way in");
    expect(words.screens.signIn.resetDone).toContain("Sign in with the new passkey.");
    // A recovery code is 16 symbols in four groups: the field's hint shows the form.
    expect(words.signIn.codeHint).toContain("16 letters and digits, such as ABCD-1234-EFGH-5678");
    // The macOS app still cannot sign in (phase 3): its notice stays.
    expect(words.desktop.line).toContain("cannot sign in yet");
  });

  test("a command to type stands between backticks, which come in pairs, and nowhere else", () => {
    const all = [
      ...Object.values(errorSentences),
      ...FAILURES.map(([, text]) => text),
      words.screens.setupCode.line,
      words.setupCode.hint,
      words.account.emergencyNote,
      words.account.passkeyNote,
      ...Object.values(words.screens.signIn),
      ...Object.values(words.screens.reset),
      ...Object.values(words.signIn).flatMap((text) => (typeof text === "string" ? [text] : Object.values(text))),
      ...Object.values(words.reset),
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

describe("what comes after step 2 (step F5)", () => {
  /** Every sentence of the vault's page and of the desktop notice. */
  const after = [
    words.screens.vault.title,
    words.screens.vault.line,
    words.after.setupCode.text,
    words.after.account.text,
    words.after.vault.text,
    words.after.untilThen,
  ];
  const desktop = [words.desktop.title, words.desktop.line, words.desktop.open, words.desktop.where];

  test("the vault's page says that two steps are done, that the vault is not in this version, and how to come back", () => {
    expect(words.screens.vault.title).toBe("The first two steps of setup are done");
    expect(words.screens.vault.line).toContain("the vault, comes with a later version of Observatory.");
    // Each step's sentence starts with where the step stands, in words: the mark only adds a picture.
    expect(words.after.setupCode.text.startsWith("Done. ")).toBe(true);
    expect(words.after.account.text.startsWith("Done. ")).toBe(true);
    expect(words.after.vault.text.startsWith("Not in this version. ")).toBe(true);
    expect(words.after.vault.text).toContain("where Observatory keeps keys and passwords");
    expect(words.after.account.text).toContain("passkey");
    expect(words.after.untilThen).toContain("Nothing is lost");
    expect(words.after.untilThen).toContain("open the server's address in your browser and sign in with your passkey.");
  });

  test("neither page promises what is not built, names a date, or says that something is not built yet", () => {
    for (const text of [...after, ...desktop, words.screens.later.line, words.screens.later.noScreen]) {
      // No date and no time: no year, no month, no "soon", no "next week".
      const dated = /\b(20\d\d|soon|shortly|next (week|month|year|release)|coming|weeks?|months?|quarter|will)\b/i;
      expect([text, dated.test(text)]).toEqual([text, false]);
      expect([text, /not built/i.test(text)]).toEqual([text, false]);
      expect([text, JARGON.test(text)]).toEqual([text, false]);
    }
    // The vault's page does not say that setup goes on: in this version it does not.
    for (const text of after) expect([text, /goes on/.test(text)]).toEqual([text, false]);
  });

  test("the desktop notice says that the app cannot sign in, points to a web browser, and names no address of its own", () => {
    expect(words.desktop.title).toBe("Set up Observatory in your browser");
    expect(words.desktop.line).toContain("cannot sign in yet");
    expect(words.desktop.open).toContain("Open the server's address in a web browser");
    // The app does not know the address in phase 2: no sentence holds one, and one says where to find it.
    for (const text of desktop) expect([text, /https?:|localhost|\.example|\d+\.\d+/.test(text)]).toEqual([text, false]);
    expect(words.desktop.where).toContain("The install printed the address on the server.");
    expect(words.desktop.where).toContain("ask whoever runs the server");
    // One word for one thing: "version", as the vault's page says it.
    for (const text of [...after, ...desktop]) expect([text, /\brelease\b/i.test(text)]).toEqual([text, false]);
  });

  test("a step that this page has no screen for says to reload, and names no button", () => {
    expect(words.screens.later.noScreen).toContain("Reload the page");
    expect(words.screens.later.noScreen).not.toContain(words.problems.retry);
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
