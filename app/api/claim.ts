// The calls of setup's first step: whether the install is claimed, and the try of a setup code.
//
// The server has both routes (steps C1 and C2 of wiki/plans/install-and-claim.md), and each JSON
// shape is a Rust type in crates/observatory-server/src/api.rs, generated into app/api/generated/.
// The screen of step 1, app/setup/SetupCodeScreen.tsx (step F2), sends the code.
//
// | Call        | Request                                        | Answer                                       |
// |-------------|------------------------------------------------|----------------------------------------------|
// | `getStatus` | `GET /api/v1/status`                           | 200 `{"claimed":false}`                      |
// | `claim`     | `POST /api/v1/setup/claim`, `{"code":"…"}`     | 200 `{"ticket_expires_in_seconds":1800}`     |
//
// A correct code also sets the cookie of the claim ticket. It is HttpOnly: this page never reads
// it, and the browser sends it with step 2, because the client sends cookies to the page's own
// origin (`credentials: "same-origin"` in client.ts). A wrong code is an outcome of the kind
// `error`, whose code wording.ts has a sentence for.
//
// Each reader takes the fields its generated type names and nothing else, so a field that the Rust
// type renames fails `nsh check`, and one that it adds fails there too until the reader reads it.
// A field that a newer server adds and the type does not have yet is left out, not refused: the
// server adds fields and never renames or removes one (api.rs).

import { isObject, type Client, type Fields, type Outcome, type Reader, type RequestOptions } from "./client";
import type { ClaimAnswer } from "./generated/ClaimAnswer";
import type { ClaimRequest } from "./generated/ClaimRequest";
import type { Status } from "./generated/Status";
import reading from "./setup-code-reading.json";

/** The path that says whether the install is claimed. */
export const STATUS_PATH = "/api/v1/status";

/** The path that tries a setup code. */
export const CLAIM_PATH = "/api/v1/setup/claim";

/** Reads `{"claimed":bool}`. Anything of another shape gives `null`, which the client reports as unreadable. */
export const readStatus: Reader<Status> = (json) => {
  if (!isObject(json)) return null;
  const { claimed }: Fields<Status> = json;
  if (typeof claimed !== "boolean") return null;
  return { claimed };
};

/**
 * Reads `{"ticket_expires_in_seconds":1800}`. The seconds are a whole number above 0 that fits the
 * server's `u32`; anything else gives `null`.
 */
export const readClaimAnswer: Reader<ClaimAnswer> = (json) => {
  if (!isObject(json)) return null;
  const { ticket_expires_in_seconds: seconds }: Fields<ClaimAnswer> = json;
  if (typeof seconds !== "number" || !Number.isInteger(seconds) || seconds < 1 || seconds > 0xffff_ffff) return null;
  return { ticket_expires_in_seconds: seconds };
};

/** Asks the server whether the install is claimed. */
export function getStatus(client: Client, options?: RequestOptions): Promise<Outcome<Status>> {
  return client.get(STATUS_PATH, readStatus, options);
}

/**
 * The most characters of a typed code that the server takes, once white space and the characters
 * that show no letter are dropped: it refuses a text with more as `setup_code_malformed`
 * (`LONGEST_TYPED` in crates/observatory-server/src/setup/code.rs). It is `longest` in the shared
 * file setup-code-reading.json, which the server's tests hold to the server.
 */
export const LONGEST_TYPED: number = reading.longest;

/** A character class of the code points of the shared file's lists: each line the first and the last, in hexadecimal. */
function characterClass(lists: readonly (readonly string[])[][]): RegExp {
  const ranges = lists.flat().map(([first, last]) => `\\u{${first}}-\\u{${last}}`);
  return new RegExp(`[${ranges.join("")}]`, "gu");
}

/** What the server drops wherever it stands, and does not count: white space and the characters that show no letter. */
const UNSEEN = characterClass([reading.white_space, reading.format_and_ignorable]);

/** All that the server drops wherever it stands: those, and the hyphen and the dashes. */
const DROPPED = characterClass([reading.white_space, reading.format_and_ignorable, reading.dashes]);

/** What a person typed or pasted, as `prepareCode` makes it ready to send. */
export type PreparedCode =
  | { readonly kind: "ready"; readonly code: string }
  /** Nothing is left: the field is empty, or holds only spaces. */
  | { readonly kind: "empty" }
  /** More than the server reads: it would refuse it as `setup_code_malformed`. */
  | { readonly kind: "too-long" };

/**
 * Makes what a person typed or pasted ready to send, and never refuses a text that the server
 * would take as a code.
 *
 * The server is the judge of a code's form (`SetupCode::read` in
 * crates/observatory-server/src/setup/code.rs): it takes the wide forms of ASCII as ASCII, drops
 * white space, the characters that show no letter, hyphens and dashes, reads small letters as
 * capitals and `O`, `I` and `L` as `0`, `1` and `1`, and refuses the rest as
 * `setup_code_malformed`. The characters it drops are in the shared file setup-code-reading.json,
 * with the cases that the server's tests and claim.test.ts both check. This does two of those
 * steps here, which change nothing that the server reads:
 *
 * - The Unicode compatibility forms become their plain characters (NFKC): the wide letters and
 *   digits an input method for Chinese, Japanese or Korean types become `A` to `Z` and `0` to `9`,
 *   as the server takes them. NFKC folds more than the server does, such as a circled letter; it
 *   leaves every character that the server takes as it is, or makes it another that the server
 *   reads the same (a no-break space a space, the non-breaking hyphen the hyphen U+2010).
 * - Then the white space and the characters that show no letter go, wherever they stand: the
 *   shared file's `white_space` and `format_and_ignorable`, as the server drops them.
 *
 * So a text the server reads as a code is read as the same code after this (claim.test.ts checks
 * it for every code point). Nothing is left: `empty`, which the server would refuse too. More
 * characters than the server takes: `too-long`, which it would refuse as malformed, and which a
 * long paste could otherwise push past the claim's limit of 1024 bytes, answered `bad_request`.
 */
export function prepareCode(typed: string): PreparedCode {
  const code = typed.normalize("NFKC").replace(UNSEEN, "");
  if (code === "") return { kind: "empty" };
  if ([...code].length > LONGEST_TYPED) return { kind: "too-long" };
  return { kind: "ready", code };
}

/**
 * The symbols the server reads from a prepared code, without judging whether they make a code:
 * what the shared file's lists hold dropped, small letters as capitals, `O` as `0`, `I` and `L`
 * as `1`. Two texts with the same reading are the same code to the server, so step 1 compares
 * readings, not texts, before it sends a code that was wrong again. The server's reading
 * (`SetupCode::read`) and this are both checked against the cases of setup-code-reading.json.
 */
export function codeReading(prepared: string): string {
  return prepared
    .replace(DROPPED, "")
    .replace(/[a-z]/g, (letter) => letter.toUpperCase())
    .replace(/O/g, "0")
    .replace(/[IL]/g, "1");
}

/**
 * Tries a setup code. The screen sends what `prepareCode` made of the typed text; the server
 * reads small letters, dashes and a missing hyphen as the code. `ok` means the code was
 * right and the browser holds a claim ticket for the seconds of the answer.
 */
export function claim(client: Client, code: string, options?: RequestOptions): Promise<Outcome<ClaimAnswer>> {
  const body: ClaimRequest = { code };
  return client.post(CLAIM_PATH, body, readClaimAnswer, options);
}
