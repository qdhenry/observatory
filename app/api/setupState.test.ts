// The setup state the app proposes for step E1: what it reads, and where it lands.

import { describe, expect, test } from "nsh/test";
import { isKnownStep, landingFor, readSetupState, SETUP_STEPS, type SetupState } from "./setupState";

const fresh: SetupState = { claimed: false, claim_ticket: false, signed_in: false, organisation_name: null, next_step: null };
const signedIn: SetupState = { ...fresh, claimed: true, signed_in: true };

describe("reading the answer", () => {
  test("an answer of the proposed shape is read as it is", () => {
    const given = { claimed: true, claim_ticket: false, signed_in: true, organisation_name: "Example Co.", next_step: "vault" };
    expect(readSetupState(given)).toEqual(given);
    expect(readSetupState(fresh)).toEqual(fresh);
  });

  test("a step this app has no words for is still read: a newer server may know it", () => {
    expect(readSetupState({ ...signedIn, next_step: "model_choice" })).toEqual({ ...signedIn, next_step: "model_choice" });
    expect(isKnownStep("model_choice")).toBe(false);
    for (const step of SETUP_STEPS) expect(isKnownStep(step)).toBe(true);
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
  test("each row of the plan's table", () => {
    expect(landingFor(fresh)).toEqual({ screen: "setup-code" });
    expect(landingFor({ ...fresh, claim_ticket: true })).toEqual({ screen: "account" });
    expect(landingFor({ ...fresh, claimed: true })).toEqual({ screen: "sign-in" });
    expect(landingFor({ ...signedIn, next_step: "vault" })).toEqual({ screen: "next-step", step: "vault" });
  });

  test("signed in with every step done is a screen of its own, and an unknown step is a next step", () => {
    expect(landingFor({ ...signedIn, next_step: null })).toEqual({ screen: "finished" });
    expect(landingFor({ ...signedIn, next_step: "model_choice" })).toEqual({ screen: "next-step", step: "model_choice" });
  });

  test("the claim decides first: a ticket after it and a sign-in before it count for nothing", () => {
    expect(landingFor({ ...fresh, claimed: true, claim_ticket: true })).toEqual({ screen: "sign-in" });
    expect(landingFor({ ...fresh, signed_in: true })).toEqual({ screen: "setup-code" });
    expect(landingFor({ ...fresh, signed_in: true, claim_ticket: true })).toEqual({ screen: "account" });
  });
});
