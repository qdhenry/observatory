// The calls of the sign-in, the sign-out and the reset of the first org admin's passkey (step F4
// of wiki/plans/install-and-claim.md). The screens are app/setup/SignInScreen.tsx,
// ResetScreen.tsx and SignedIn.tsx.
//
// | Call                  | Request                                                    | Answer                                        |
// |-----------------------|------------------------------------------------------------|-----------------------------------------------|
// | `requestSignInOptions`| `POST /api/v1/sign-in/options`, `{}`                       | 200 `{"options":{…},"expires_in_seconds":600}` |
// | `signIn`              | `POST /api/v1/sign-in`, `{"credential":{…}}`, with `"recovery_code":"…"` when the server asked for one | 200 `{"session_expires_in_seconds":604800}` |
// | `getMe`               | `GET /api/v1/me`                                           | 200 `{"name","email","organisation_name","roles"}` |
// | `signOut`             | `POST /api/v1/sign-out`, `{}`                              | 204                                           |
// | `requestResetOptions` | `POST /api/v1/reset/options`, `{"code":"…"}`               | 200 `{"options":{…},"expires_in_seconds":…}`   |
// | `resetPasskey`        | `POST /api/v1/reset`, `{"code":"…","credential":{…}}`      | 200 `{}`, and no session                      |
//
// The sign-in's options come with a cookie that carries their state, signed by the server
// (crates/observatory-server/src/sign_in.rs). It is HttpOnly: the browser sends it back by itself
// with the sign-in, and this page never reads it. New options replace it.
//
// TO THE COORDINATOR, AT THE JOINING OF D3, D4 AND F4. The server halves were built at the same
// time as this file, so four shapes had no generated type yet, and are written by hand below,
// between the two marks. Swap each for the generated type of the same JSON, and delete the mark:
//
// - `SignInRequestWithCode`: the body of `POST /api/v1/sign-in` since step D3 (the generated
//   `SignInRequest` has `credential` alone).
// - `ResetOptionsRequest`, `ResetOptions`, `ResetRequest`: the bodies and the answer of step D4.
//
// The error codes that these routes add are in the same state: their sentences wait in
// `sentencesForCodesToCome` in app/wording.ts.

import { isObject, readNoBody, type Client, type Fields, type Outcome, type Reader, type RequestOptions } from "./client";
import type { Me } from "./generated/Me";
import type { NoFields } from "./generated/NoFields";
import type { SignInAnswer } from "./generated/SignInAnswer";
import type { SignInOptions } from "./generated/SignInOptions";

export const SIGN_IN_OPTIONS_PATH = "/api/v1/sign-in/options";
export const SIGN_IN_PATH = "/api/v1/sign-in";
export const ME_PATH = "/api/v1/me";
export const SIGN_OUT_PATH = "/api/v1/sign-out";
export const RESET_OPTIONS_PATH = "/api/v1/reset/options";
export const RESET_PATH = "/api/v1/reset";

// ---- Written by hand until the joining: swap for the generated types. ----

/** The body of `POST /api/v1/sign-in`: the browser's answer, and a recovery code when the server asked for one. */
export interface SignInRequestWithCode {
  /** The browser's answer, as `PublicKeyCredential.toJSON()` gives it. */
  readonly credential: Record<string, unknown>;
  /** A code of the recovery kit, as typed, at most 64 characters: the server cleans it. */
  readonly recovery_code?: string;
}

/** The body of `POST /api/v1/reset/options`: the reset code, typed like a setup code. */
export interface ResetOptionsRequest {
  readonly code: string;
}

/** The answer to `POST /api/v1/reset/options`: the options of `navigator.credentials.create`, and how long they work. */
export interface ResetOptions {
  readonly options: Record<string, unknown>;
  /** How many seconds the options work: 600 at most. */
  readonly expires_in_seconds: number;
}

/** The body of `POST /api/v1/reset`: the reset code again, and the new passkey. */
export interface ResetRequest {
  readonly code: string;
  readonly credential: Record<string, unknown>;
}

// ---- The end of what is written by hand. ----

/** The most characters of a recovery code that the server takes, as typed. */
export const LONGEST_RECOVERY_CODE = 64;

function isSeconds(value: unknown): value is number {
  return typeof value === "number" && Number.isInteger(value) && value >= 1 && value <= 0xffff_ffff;
}

/** Reads `{"options":{…},"expires_in_seconds":600}`. */
export const readSignInOptions: Reader<SignInOptions> = (json) => {
  if (!isObject(json)) return null;
  const { options, expires_in_seconds: seconds }: Fields<SignInOptions> = json;
  if (!isObject(options) || !isSeconds(seconds)) return null;
  return { options, expires_in_seconds: seconds };
};

/** Reads `{"session_expires_in_seconds":604800}`. */
export const readSignInAnswer: Reader<SignInAnswer> = (json) => {
  if (!isObject(json)) return null;
  const { session_expires_in_seconds: seconds }: Fields<SignInAnswer> = json;
  if (!isSeconds(seconds)) return null;
  return { session_expires_in_seconds: seconds };
};

/** Reads who is signed in: three texts and the roles' names. */
export const readMe: Reader<Me> = (json) => {
  if (!isObject(json)) return null;
  const { name, email, organisation_name, roles }: Fields<Me> = json;
  if (typeof name !== "string" || typeof email !== "string" || typeof organisation_name !== "string") return null;
  if (!Array.isArray(roles) || !roles.every((role): role is string => typeof role === "string")) return null;
  return { name, email, organisation_name, roles };
};

/** Reads the options of the new passkey of a reset, as `readSignInOptions` reads a sign-in's. */
export const readResetOptions: Reader<ResetOptions> = (json) => {
  if (!isObject(json)) return null;
  const { options, expires_in_seconds: seconds }: Fields<ResetOptions> = json;
  if (!isObject(options) || !isSeconds(seconds)) return null;
  return { options, expires_in_seconds: seconds };
};

/** Reads `{}`, the answer to a reset: an object, whose fields a newer server may add to. */
export const readResetAnswer: Reader<true> = (json) => (isObject(json) ? true : null);

const NO_FIELDS: NoFields = {};

/** Asks for the options of a sign-in. The answer sets the cookie of their state. */
export function requestSignInOptions(client: Client, options?: RequestOptions): Promise<Outcome<SignInOptions>> {
  return client.post(SIGN_IN_OPTIONS_PATH, NO_FIELDS, readSignInOptions, options);
}

/** Sends the passkey's answer, with the recovery code when there is one. `ok` means the browser is signed in. */
export function signIn(
  client: Client,
  credential: Record<string, unknown>,
  recoveryCode: string | null,
  options?: RequestOptions,
): Promise<Outcome<SignInAnswer>> {
  const body: SignInRequestWithCode = recoveryCode === null ? { credential } : { credential, recovery_code: recoveryCode };
  return client.post(SIGN_IN_PATH, body, readSignInAnswer, options);
}

/** Asks who is signed in on this browser. It is a use of the session. */
export function getMe(client: Client, options?: RequestOptions): Promise<Outcome<Me>> {
  return client.get(ME_PATH, readMe, options);
}

/** Ends the browser's session. */
export function signOut(client: Client, options?: RequestOptions): Promise<Outcome<true>> {
  return client.post(SIGN_OUT_PATH, NO_FIELDS, readNoBody, options);
}

/** Checks a reset code, as `prepareCode` of claim.ts made it ready, and asks for the options of the new passkey. */
export function requestResetOptions(client: Client, code: string, options?: RequestOptions): Promise<Outcome<ResetOptions>> {
  const body: ResetOptionsRequest = { code };
  return client.post(RESET_OPTIONS_PATH, body, readResetOptions, options);
}

/** Sends the reset code with the new passkey. `ok` means the new passkey is the account's only one; nobody is signed in. */
export function resetPasskey(
  client: Client,
  code: string,
  credential: Record<string, unknown>,
  options?: RequestOptions,
): Promise<Outcome<true>> {
  const body: ResetRequest = { code, credential };
  return client.post(RESET_PATH, body, readResetAnswer, options);
}
