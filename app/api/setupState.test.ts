// The setup state of `GET /api/v1/setup`: what the app reads, where it lands, and whose name the
// bar shows.

import { describe, expect, test } from "nsh/test";
import { setupStateRows } from "./generated/setupStateRows";
import {
  CLAIM_STEPS,
  isKnownStep,
  landingFor,
  organisationFor,
  readSetupState,
  SETUP_STEPS,
  STEP_AFTER_THE_SERVERS,
  type SetupState,
} from "./setupState";

const fresh: SetupState = { claimed: false, claim_ticket: false, signed_in: false, organisation_name: null, next_step: null };
const signedIn: SetupState = { ...fresh, claimed: true, signed_in: true, organisation_name: "Example Co." };

describe("reading the answer", () => {
  test("each of the server's four rows is read as it is", () => {
    // The rows as the server's own constructors write them: generated from
    // crates/observatory-server/src/api.rs, so they cannot drift from what the server sends.
    expect(setupStateRows).toHaveLength(4);
    for (const { row, json } of setupStateRows) {
      const parsed: unknown = JSON.parse(json);
      expect([row, readSetupState(parsed)]).toEqual([row, parsed]);
    }
  });

  test("a step this app has no words for is still read: a newer server may know it", () => {
    expect(readSetupState({ ...signedIn, next_step: "model_choice" })).toEqual({ ...signedIn, next_step: "model_choice" });
    expect(isKnownStep("model_choice")).toBe(false);
    for (const step of SETUP_STEPS) expect(isKnownStep(step)).toBe(true);
  });

  test("a field that a newer server adds is left out, not refused", () => {
    expect(readSetupState({ ...fresh, steps_done: [] })).toEqual(fresh);
  });

  test("an answer of any other shape is refused", () => {
    const wrong: unknown[] = [
      null,
      [],
      "claimed",
      {},
      { ...fresh, claimed: "false" },
      { ...fresh, claim_ticket: 0 },
      { ...fresh, signed_in: undefined },
      { ...fresh, organisation_name: 7 },
      { ...fresh, organisation_name: "  " },
      { ...fresh, next_step: "" },
      { ...fresh, next_step: 3 },
      { ...fresh, next_step: undefined },
      { claimed: false, claim_ticket: false, signed_in: false },
    ];
    for (const json of wrong) expect(readSetupState(json)).toBeNull();
  });
});

describe("the landing table", () => {
  test("each of the server's own four rows lands on its screen, in the plan's order", () => {
    const landings = setupStateRows.map(({ row, json }) => {
      const state = readSetupState(JSON.parse(json));
      if (state === null) throw new Error(`the row "${row}" is not read`);
      return landingFor(state);
    });
    expect(landings).toEqual([
      { screen: "setup-code" },
      { screen: "account" },
      { screen: "sign-in" },
      { screen: "next-step", step: STEP_AFTER_THE_SERVERS },
    ]);
  });

  test("each row of the plan's table", () => {
    expect(landingFor(fresh)).toEqual({ screen: "setup-code" });
    expect(landingFor({ ...fresh, claim_ticket: true })).toEqual({ screen: "account" });
    expect(landingFor({ ...fresh, claimed: true })).toEqual({ screen: "sign-in" });
    expect(landingFor(signedIn)).toEqual({ screen: "next-step", step: "vault" });
  });

  test("signed in with no open step on the server: the step after the server's, which in phase 2 is the vault", () => {
    expect(STEP_AFTER_THE_SERVERS).toBe("vault");
    expect(landingFor({ ...signedIn, next_step: null })).toEqual({ screen: "next-step", step: STEP_AFTER_THE_SERVERS });
  });

  test("a step the server names is the next step, known or not", () => {
    expect(landingFor({ ...signedIn, next_step: "vault" })).toEqual({ screen: "next-step", step: "vault" });
    expect(landingFor({ ...signedIn, next_step: "model_choice" })).toEqual({ screen: "next-step", step: "model_choice" });
  });

  test("signed in, with step 1 or 2 named as next, cannot happen: the claim marks both, so the app shows a problem", () => {
    expect(CLAIM_STEPS).toEqual(["setup_code", "account"]);
    for (const step of CLAIM_STEPS) {
      expect(landingFor({ ...signedIn, next_step: step })).toEqual({ screen: "first-steps-missing" });
    }
  });

  test("the claim decides first: a ticket after it and a sign-in before it count for nothing", () => {
    expect(landingFor({ ...fresh, claimed: true, claim_ticket: true })).toEqual({ screen: "sign-in" });
    expect(landingFor({ ...fresh, signed_in: true })).toEqual({ screen: "setup-code" });
    expect(landingFor({ ...fresh, signed_in: true, claim_ticket: true })).toEqual({ screen: "account" });
  });
});

describe("the company's name", () => {
  test("a signed-in browser's bar names the company", () => {
    expect(organisationFor(signedIn)).toBe("Example Co.");
    expect(organisationFor({ ...signedIn, organisation_name: null })).toBeNull();
  });

  test("no other browser's bar names it, even when an answer carries it", () => {
    const name = { organisation_name: "Example Co." };
    expect(organisationFor({ ...fresh, ...name })).toBeNull();
    expect(organisationFor({ ...fresh, claim_ticket: true, ...name })).toBeNull();
    expect(organisationFor({ ...fresh, claimed: true, ...name })).toBeNull();
    expect(organisationFor({ ...fresh, signed_in: true, ...name })).toBeNull();
  });
});
