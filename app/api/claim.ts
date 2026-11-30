// The calls of setup's first step: whether the install is claimed, and the try of a setup code.
//
// The server has both routes (steps C1 and C2 of wiki/plans/install-and-claim.md), and each JSON
// shape is a Rust type in crates/observatory-server/src/api.rs, generated into app/api/generated/.
// Step F2 builds the screen that uses them.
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
 * Tries the setup code as the person typed it. The server reads small letters, spaces and a
 * missing hyphen as the code, so the app sends the text unchanged. `ok` means the code was right
 * and the browser holds a claim ticket for the seconds of the answer.
 */
export function claim(client: Client, code: string, options?: RequestOptions): Promise<Outcome<ClaimAnswer>> {
  const body: ClaimRequest = { code };
  return client.post(CLAIM_PATH, body, readClaimAnswer, options);
}
