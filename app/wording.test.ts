// The wording file: a sentence for every error code the server has, plain words that name their
// fix, and one word for one thing.

import { describe, expect, test } from "nsh/test";
import type { ErrorCode } from "./api/generated/ErrorCode";
import { errorCodes } from "./api/generated/errorCodes";
import { errorSentences, sentenceForError, unknownErrorSentence, words } from "./wording";

// `nsh check app` also fails when a code of the generated type has no sentence: `errorSentences`
// is checked against `Record<ErrorCode, string>`. These two lines fail it when a sentence is left
// for a code the server no longer has.
type Stale = Exclude<keyof typeof errorSentences, ErrorCode>;
const noStaleSentence: [Stale] extends [never] ? true : false = true;

/** Words a person setting up Observatory should not have to read. */
const JARGON = /\b(api|http|endpoint|status code|error code|json|exception|null|undefined|stack|payload|request id)\b/i;

/** Other words for a thing that has its one word (see the top of wording.ts). */
const OTHER_WORDS = /\b(Observatory server|the backend|the system|reply|retry|identifier|reference)\b/i;

/** The first words of a sentence that tells the person what to do. */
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
      ...Object.values(words.screens).flatMap((entry) => (typeof entry === "string" ? [entry] : [entry.line])),
    ];
    for (const text of lines) {
      expect([text, /^[A-Z].*[.:]$/.test(text)]).toEqual([text, true]);
      expect([text, JARGON.test(text)]).toEqual([text, false]);
      for (const sentence of sentences(text)) expect([text, sentence.split(" ").length <= 20]).toEqual([text, true]);
    }
  });
});
