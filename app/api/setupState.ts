// Where setup stands, as the server says, and which screen the app opens at.
//
// The server answers `GET /api/v1/setup` (step E1 of wiki/plans/install-and-claim.md). Its JSON
// shape is the Rust type `SetupState` in crates/observatory-server/src/api.rs, generated into
// app/api/generated/SetupState.ts. `readSetupState` takes the fields that type names, so a field
// that the Rust type renames fails `nsh check`.
//
// | The server says          | `claimed` | `claim_ticket` | `signed_in` | The app shows                   |
// |--------------------------|-----------|----------------|-------------|---------------------------------|
// | Not claimed, no ticket   | false     | false          | false       | Step 1, the setup code          |
// | Not claimed, ticket      | false     | true           | false       | Step 2, the account             |
// | Claimed, not signed in   | true      | false          | false       | Sign-in                         |
// | Claimed, signed in       | true      | false          | true        | The next open step              |
//
// The company's name comes only to a browser that is signed in (Q's decision of 2026-11-29), and
// the app shows it to no other either, so a fault of one side alone does not show it to a stranger.

import { isObject, type Fields, type Reader } from "./client";
import type { SetupState } from "./generated/SetupState";

export type { SetupState };

/** The path of the request. */
export const SETUP_STATE_PATH = "/api/v1/setup";

/**
 * The ten steps of setup, by the names the database's `setup_step` table uses for the first two.
 * The names of steps 3 to 10 are this app's proposal. A name the server knows and this list does
 * not is still read: a newer server may have a step this app has no page for yet.
 */
export const SETUP_STEPS = [
  "setup_code",
  "account",
  "vault",
  "ai_model",
  "sign_in",
  "company_interview",
  "units_and_people",
  "unit_interview",
  "limits",
  "first_system",
] as const;

export type SetupStep = (typeof SETUP_STEPS)[number];

/**
 * The step that follows the last step the server has. The server says `next_step: null` to a
 * signed-in browser when no step that it has is open. A server of phase 2 has steps 1 and 2, which
 * the claim marks done, so setup goes on with the vault, which phase 3 builds. The release that
 * gives the server its next step moves this on with it; the app and the server ship together.
 */
export const STEP_AFTER_THE_SERVERS: SetupStep = "vault";

/**
 * The steps that the claim marks done, in the transaction that makes the first account. A server
 * that names one of them as the next step of a signed-in browser gives an answer that cannot
 * happen: the app shows it as a problem, with the answer's id, and does not guess a screen.
 */
export const CLAIM_STEPS: readonly SetupStep[] = ["setup_code", "account"];

/** Checks the JSON of the answer. Anything of another shape gives `null`, which the client reports as unreadable. */
export const readSetupState: Reader<SetupState> = (json) => {
  if (!isObject(json)) return null;
  const { claimed, claim_ticket, signed_in, organisation_name, next_step }: Fields<SetupState> = json;
  if (typeof claimed !== "boolean" || typeof claim_ticket !== "boolean" || typeof signed_in !== "boolean") return null;
  if (organisation_name !== null && (typeof organisation_name !== "string" || organisation_name.trim() === "")) return null;
  if (next_step !== null && (typeof next_step !== "string" || next_step.trim() === "")) return null;
  return { claimed, claim_ticket, signed_in, organisation_name, next_step };
};

/** Whether this app knows the step: whether it has words for it. */
export function isKnownStep(step: string): step is SetupStep {
  return (SETUP_STEPS as readonly string[]).includes(step);
}

/** The screen the app opens at. */
export type Landing =
  | { readonly screen: "setup-code" }
  | { readonly screen: "account" }
  | { readonly screen: "sign-in" }
  | { readonly screen: "next-step"; readonly step: string }
  | { readonly screen: "first-steps-missing" };

/**
 * The landing table of the plan ("Resuming"), in the table at the top of this file: the claim
 * decides first, then the ticket or the sign-in. A ticket after the claim and a sign-in before it
 * cannot happen; they count for nothing. A signed-in browser goes to the step the server names, or
 * to `STEP_AFTER_THE_SERVERS` when the server has no open step. A step of `CLAIM_STEPS` named for a
 * signed-in browser cannot happen either, and lands on "first-steps-missing".
 */
export function landingFor(state: SetupState): Landing {
  if (!state.claimed) return { screen: state.claim_ticket ? "account" : "setup-code" };
  if (!state.signed_in) return { screen: "sign-in" };
  if (state.next_step !== null && (CLAIM_STEPS as readonly string[]).includes(state.next_step)) {
    return { screen: "first-steps-missing" };
  }
  return { screen: "next-step", step: state.next_step ?? STEP_AFTER_THE_SERVERS };
}

/** The company's name for the bar: the answer's, for a browser that is signed in, and else none. */
export function organisationFor(state: SetupState): string | null {
  return state.claimed && state.signed_in ? state.organisation_name : null;
}
