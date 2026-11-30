// Where setup stands, as the server says, and which screen the app opens at.
//
// PROPOSAL. `GET /api/v1/setup` does not exist yet: step E1 of wiki/plans/install-and-claim.md
// builds it. `SetupState` below is the shape this app expects, written here until the server has
// the Rust type. When E1 adds that type, it joins app/api/generated/ with the one attribute that
// `typescript` in crates/observatory-server/src/lib.rs shows; then `SetupState` here is deleted,
// the generated one is imported, and `readSetupState` keeps checking the JSON against it.

import { isObject, type Reader } from "./client";

/** The path of the request. */
export const SETUP_STATE_PATH = "/api/v1/setup";

/**
 * The ten steps of setup, by the names the database's `setup_step` table uses for the first two.
 * The names of steps 3 to 10 are this app's proposal too. A name the server knows and this list
 * does not is still read: a newer server may have a step this app has no page for yet.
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

/** The answer of `GET /api/v1/setup`, for the browser that asks. PROPOSAL until step E1. */
export type SetupState = {
  /** Whether the install has been claimed: the first org admin's account exists. */
  claimed: boolean;
  /** Whether this browser holds a valid claim ticket, from a correct setup code. Only before the claim. */
  claim_ticket: boolean;
  /** Whether this browser is signed in. Only after the claim. */
  signed_in: boolean;
  /**
   * The company's name, once step 2 has saved it; `null` before.
   *
   * QUESTION FOR Q, before step E1: should a visitor who is not signed in get this name? The bar
   * of the sign-in screen shows it, but anyone who can open the address would read it then. If
   * not, the server sends `null` until the browser is signed in, and this type stays the same.
   */
  organisation_name: string | null;
  /**
   * For a browser that is signed in: the name of the first step that is not done, or `null` when
   * every step is done. Not read for a browser that is not signed in.
   */
  next_step: string | null;
};

/** Checks the JSON of the answer. Anything of another shape gives `null`, which the client reports as unreadable. */
export const readSetupState: Reader<SetupState> = (json) => {
  if (!isObject(json)) return null;
  const { claimed, claim_ticket, signed_in, organisation_name, next_step } = json;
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
  | { readonly screen: "finished" };

/**
 * The landing table of the plan ("Resuming"): the claim decides first, then the ticket or the
 * sign-in. A ticket after the claim and a sign-in before it cannot happen; they count for nothing.
 *
 * | The server says          | The app shows                                   |
 * |--------------------------|-------------------------------------------------|
 * | Not claimed, no ticket   | Step 1                                          |
 * | Not claimed, ticket      | Step 2                                          |
 * | Claimed, not signed in   | Sign-in                                         |
 * | Claimed, signed in       | The next open step; with none left, "finished"  |
 */
export function landingFor(state: SetupState): Landing {
  if (!state.claimed) return { screen: state.claim_ticket ? "account" : "setup-code" };
  if (!state.signed_in) return { screen: "sign-in" };
  return state.next_step === null ? { screen: "finished" } : { screen: "next-step", step: state.next_step };
}
