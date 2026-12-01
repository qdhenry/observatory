// The calls of setup's second step: the options of a new passkey, and the claim with the passkey.
//
// The server has both routes since step D1 (crates/observatory-server/src/setup/account.rs), and
// each JSON shape is a Rust type in crates/observatory-server/src/api.rs, generated into
// app/api/generated/. The screen of step 2, app/setup/AccountScreen.tsx (step F3), uses them.
//
// | Call             | Request                                                         | Answer                                    |
// |------------------|-----------------------------------------------------------------|-------------------------------------------|
// | `requestOptions` | `POST /api/v1/setup/account/options`, `{"name","email","organisation_name"}` | 200 `{"options":{…},"expires_in_seconds":…}` |
// | `createAccount`  | `POST /api/v1/setup/account`, `{"credential":{…}}`              | 200 `{"session_expires_in_seconds":604800}` |
//
// The three fields go with the request for options, because they are fixed inside the passkey when
// it is made. Both requests carry the claim ticket's cookie, which the browser sends by itself.
// The second request takes the options' state out on the server before it checks anything, so
// options are used up by it, whatever it answers. New options replace a ticket's earlier ones.
//
// The app checks the fields lightly before it asks for options (`lightCheck`): only what the
// server's rules need of every field they take, so that the app never refuses a text the server
// would take. The server judges the rest, and answers `name_malformed`, `email_malformed` or
// `organisation_name_malformed` for the first field that breaks its rules.

import { isObject, type Client, type Fields, type Outcome, type Reader, type RequestOptions } from "./client";
import type { AccountAnswer } from "./generated/AccountAnswer";
import type { AccountOptions } from "./generated/AccountOptions";
import type { AccountOptionsRequest } from "./generated/AccountOptionsRequest";
import type { AccountRequest } from "./generated/AccountRequest";

export const ACCOUNT_OPTIONS_PATH = "/api/v1/setup/account/options";
export const ACCOUNT_PATH = "/api/v1/setup/account";

/**
 * The most characters of each field, as the server counts them (Unicode code points, after white
 * space at the ends is dropped): `LONGEST_NAME` and `LONGEST_EMAIL` in account.rs. A field's
 * `maxLength` counts code points too, but counts white space at its ends as well.
 */
export const LONGEST = { name: 200, email: 254, organisation: 200 } as const;

/**
 * How many seconds before its end the app gives up options and asks for new ones: the 300 seconds
 * the options give the browser's prompt (`TIMEOUT` in crates/observatory-server/src/passkey.rs).
 * Options used later could run out while the person is in the prompt, and leave a passkey on the
 * device for an account that is never made.
 */
export const NEW_OPTIONS_BEFORE_SECONDS = 300;

/** What the person typed at step 2, as typed. */
export interface Draft {
  readonly name: string;
  readonly email: string;
  readonly organisation: string;
}

export type FieldName = keyof Draft;

export const FIELDS: readonly FieldName[] = ["name", "email", "organisation"];

export const EMPTY_DRAFT: Draft = { name: "", email: "", organisation: "" };

/** Whether two drafts hold the same text in each field. */
export function sameDraft(a: Draft, b: Draft): boolean {
  return a.name === b.name && a.email === b.email && a.organisation === b.organisation;
}

/** Whether nothing is typed in any field. */
export function isEmptyDraft(draft: Draft): boolean {
  return draft.name === "" && draft.email === "" && draft.organisation === "";
}

/**
 * The 25 characters that Unicode calls white space, which the server drops at the ends of a field
 * (`is_white_space` in account.rs). Not JavaScript's `trim`: that drops U+FEFF too, which the
 * server keeps, and keeps U+0085, which the server drops. The pattern is built from text, with
 * each character written as an escape, so that no line separator stands in the source.
 */
const WHITE_SPACE = "[\\t-\\r \\u0085\\u00a0\\u1680\\u2000-\\u200a\\u2028\\u2029\\u202f\\u205f\\u3000]+";
const ENDS = new RegExp(`^${WHITE_SPACE}|${WHITE_SPACE}$`, "g");

/** A field without white space at its ends, as the server reads it. */
export function trimmed(text: string): string {
  return text.replace(ENDS, "");
}

/**
 * The fields that the server would refuse for sure, in the order of the form. A name and the
 * company's name need a character; an email needs a character, an `@` after it, and a dot after
 * that which neither follows the `@` nor ends the email. The server asks more of each (account.rs);
 * nothing here refuses what it takes.
 */
export function lightCheck(draft: Draft): FieldName[] {
  const failing: FieldName[] = [];
  if (trimmed(draft.name) === "") failing.push("name");
  if (!looksLikeAnEmail(trimmed(draft.email))) failing.push("email");
  if (trimmed(draft.organisation) === "") failing.push("organisation");
  return failing;
}

function looksLikeAnEmail(email: string): boolean {
  const at = email.indexOf("@");
  if (at < 1) return false;
  const domain = email.slice(at + 1);
  return domain.includes(".") && !domain.startsWith(".") && !domain.endsWith(".");
}

/**
 * Reads `{"options":{…},"expires_in_seconds":…}`. The options are an object, which the page host
 * script reads; the seconds a whole number above 0 that fits the server's `u32`.
 */
export const readAccountOptions: Reader<AccountOptions> = (json) => {
  if (!isObject(json)) return null;
  const { options, expires_in_seconds: seconds }: Fields<AccountOptions> = json;
  if (!isObject(options)) return null;
  if (typeof seconds !== "number" || !Number.isInteger(seconds) || seconds < 1 || seconds > 0xffff_ffff) return null;
  return { options, expires_in_seconds: seconds };
};

/** Reads `{"session_expires_in_seconds":604800}`. */
export const readAccountAnswer: Reader<AccountAnswer> = (json) => {
  if (!isObject(json)) return null;
  const { session_expires_in_seconds: seconds }: Fields<AccountAnswer> = json;
  if (typeof seconds !== "number" || !Number.isInteger(seconds) || seconds < 1 || seconds > 0xffff_ffff) return null;
  return { session_expires_in_seconds: seconds };
};

/** Asks for the options of a passkey for the fields as typed. The server drops white space at their ends. */
export function requestOptions(client: Client, draft: Draft, options?: RequestOptions): Promise<Outcome<AccountOptions>> {
  const body: AccountOptionsRequest = { name: draft.name, email: draft.email, organisation_name: draft.organisation };
  return client.post(ACCOUNT_OPTIONS_PATH, body, readAccountOptions, options);
}

/** Sends the new passkey, which claims the install. */
export function createAccount(
  client: Client,
  credential: Record<string, unknown>,
  options?: RequestOptions,
): Promise<Outcome<AccountAnswer>> {
  const body: AccountRequest = { credential };
  return client.post(ACCOUNT_PATH, body, readAccountAnswer, options);
}
