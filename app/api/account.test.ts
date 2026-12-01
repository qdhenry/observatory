// The calls of step 2 (account.ts): its readers, and the app's light checks of the three fields,
// which must never refuse what the server takes.

import { describe, expect, test } from "nsh/test";
import { lightCheck, readAccountAnswer, readAccountOptions, trimmed, type Draft } from "./account";

const cp = (...points: number[]) => String.fromCodePoint(...points);

/** The characters the server drops at the ends of a field (`is_white_space` in account.rs). */
const WHITE = [9, 10, 11, 12, 13, 32, 0x85, 0xa0, 0x1680, ...Array.from({ length: 11 }, (_, at) => 0x2000 + at), 0x2028, 0x2029, 0x202f, 0x205f, 0x3000];

/** The characters a name or an email may not hold (`is_hidden` in account.rs). */
function isHidden(point: number): boolean {
  return point <= 0x1f || (point >= 0x7f && point <= 0x9f) || point === 0x2028 || point === 0x2029 || (point >= 0x202a && point <= 0x202e) || (point >= 0x2066 && point <= 0x2069);
}

/** A copy of the server's rules (`plain_name` and `work_email` in crates/observatory-server/src/setup/account.rs). */
function serverTrim(text: string): string {
  const points = [...text];
  while (points.length > 0 && WHITE.includes(points[0]!.codePointAt(0)!)) points.shift();
  while (points.length > 0 && WHITE.includes(points.at(-1)!.codePointAt(0)!)) points.pop();
  return points.join("");
}

function serverTakesName(text: string): boolean {
  const name = [...serverTrim(text)];
  return name.length >= 1 && name.length <= 200 && !name.some((letter) => isHidden(letter.codePointAt(0)!));
}

function serverTakesEmail(text: string): boolean {
  const email = serverTrim(text);
  const points = [...email];
  if (points.length > 254 || points.some((letter) => WHITE.includes(letter.codePointAt(0)!) || isHidden(letter.codePointAt(0)!))) return false;
  const at = email.indexOf("@");
  if (at < 0) return false;
  const local = email.slice(0, at);
  const domain = email.slice(at + 1);
  const dotted = (part: string) => part.split(".").every((label) => label !== "");
  return !domain.includes("@") && domain.includes(".") && dotted(local) && dotted(domain);
}

describe("the app's light checks", () => {
  test("they refuse nothing the server takes, over many random fields", () => {
    const letters = ["a", "Z", "7", "@", "@", ".", ".", "-", "_", cp(0x200b), cp(0xfeff), cp(0x85), cp(0xa0), " ", "\t", cp(0x2028), cp(0x202e), "é", cp(0x1f600)];
    let seed = 7;
    const next = () => ((seed = (seed * 1103515245 + 12345) & 0x7fffffff), seed);
    const random = () => Array.from({ length: next() % 12 }, () => letters[next() % letters.length]).join("");
    // Characters the server takes inside an email, U+200B and U+FEFF among them.
    const clean = ["a", "Z", "7", "-", "_", "é", cp(0x1f600), cp(0x200b), cp(0xfeff)];
    const part = () => Array.from({ length: 1 + (next() % 6) }, () => clean[next() % clean.length]).join("");
    // Two in three emails have an email's shape, so that many are ones the server takes.
    const email = () => [random(), `${part()}@${part()}.${part()}`, `${random()}@${part()}.${part()}${random()}`][next() % 3]!;
    let taken = 0;
    for (let run = 0; run < 4000; run += 1) {
      const draft: Draft = { name: random(), email: email(), organisation: random() };
      const failing = lightCheck(draft);
      if (serverTakesName(draft.name)) expect([draft.name, failing.includes("name")]).toEqual([draft.name, false]);
      if (serverTakesEmail(draft.email)) {
        taken += 1;
        expect([draft.email, failing.includes("email")]).toEqual([draft.email, false]);
      }
      if (serverTakesName(draft.organisation)) expect([draft.organisation, failing.includes("organisation")]).toEqual([draft.organisation, false]);
    }
    // The random fields hold emails the server takes, so the check above was tried.
    expect(taken).toBeGreaterThan(20);
  });

  test("they refuse what is plainly missing, field by field, in the order of the form", () => {
    expect(lightCheck({ name: "", email: "", organisation: "" })).toEqual(["name", "email", "organisation"]);
    expect(lightCheck({ name: " \t", email: "ada@northwind.example", organisation: cp(0x3000) })).toEqual(["name", "organisation"]);
    for (const email of ["ada", "@northwind.example", "ada@", "ada@northwind", "ada@.example", "ada@northwind."]) {
      expect([email, lightCheck({ name: "Ada", email, organisation: "N" })]).toEqual([email, ["email"]]);
    }
    expect(lightCheck({ name: "Ada", email: " ada@northwind.example ", organisation: "N" })).toEqual([]);
  });

  test("the ends are trimmed as the server trims them, not as JavaScript does", () => {
    expect(trimmed(`${cp(0x85)} Ada ${cp(0x3000)}`)).toBe("Ada");
    // U+FEFF is no white space to the server: a name of it alone is a name.
    expect(trimmed(cp(0xfeff))).toBe(cp(0xfeff));
    expect(lightCheck({ name: cp(0xfeff), email: "a@b.c", organisation: cp(0x200b) })).toEqual([]);
  });
});

describe("the readers", () => {
  test("the options: an object and the seconds as a whole number above 0", () => {
    expect(readAccountOptions({ options: { challenge: "x" }, expires_in_seconds: 600 })).toEqual({ options: { challenge: "x" }, expires_in_seconds: 600 });
    for (const json of [null, {}, { options: [], expires_in_seconds: 600 }, { options: {}, expires_in_seconds: 0 }, { options: {}, expires_in_seconds: 1.5 }, { options: {}, expires_in_seconds: "600" }]) {
      expect(readAccountOptions(json)).toBe(null);
    }
  });

  test("the claim's answer: the session's seconds", () => {
    expect(readAccountAnswer({ session_expires_in_seconds: 604800 })).toEqual({ session_expires_in_seconds: 604800 });
    for (const json of [null, {}, { session_expires_in_seconds: -1 }, { session_expires_in_seconds: 2 ** 33 }]) expect(readAccountAnswer(json)).toBe(null);
  });
});
