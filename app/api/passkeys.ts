// The app's side of the page host script (app/web/host.js), which makes passkeys in the browser
// and signs in with them.
//
// The app reaches the page through `host.call` of `nsh`, for the four names that `nsh.json`
// grants in `capabilities.host`. Each answer is read here into one outcome, so a screen shows each
// case and none is forgotten, and an answer of another shape counts as a failure. A call never
// throws: a refusal of NSH's (no host, a name not granted) is an outcome too.
//
// `create` and `get` call the page in the same turn as their own call, before they return: a screen
// calls one first thing in its press handler, with nothing awaited before it, so that the browser still
// counts the person's press (wiki/questions/nsh-passkey-user-activation.md). Each waits for the
// person without a time limit (`timeout: 0`): the passkey's options give the browser's prompt 300
// seconds, and the person may take them.
//
// On the macOS app there is no page, and `host.available()` is `false`: every passkey there is
// `unsupported`. The macOS app never opens setup (App.tsx); phase 3 brings its sign-in.

import { host } from "nsh";
import { isObject } from "./client";

/** The names of the page's functions, as `capabilities.host` in nsh.json grants them. */
export const PASSKEY_FUNCTIONS = ["passkey.supported", "passkey.create", "passkey.get", "passkey.cancel"] as const;

/** What the browser said instead of a passkey, or of a passkey's answer, as app/web/host.js words it. */
export type PasskeyRefusal =
  /** The person closed the browser's prompt, or it ran out of time: the browser does not say which. */
  | { readonly kind: "cancelled" }
  /** `cancel` stopped it. */
  | { readonly kind: "aborted" }
  /** The device holds a passkey that the options told it to leave out. */
  | { readonly kind: "exists" }
  /** This browser, or this page, cannot make passkeys: none in the browser, no safe address, or no page at all. */
  | { readonly kind: "unsupported" }
  /** The page's address does not fit the passkey's. */
  | { readonly kind: "security" }
  /** The device cannot keep a passkey of the kind the options ask for. */
  | { readonly kind: "unsuitable" }
  /** Anything else. */
  | { readonly kind: "failed" };

/** What came of a request for a new passkey. */
export type PasskeyOutcome = { readonly kind: "created"; readonly credential: Record<string, unknown> } | PasskeyRefusal;

/** What came of asking a passkey for its answer to a sign-in. `exists` and `unsuitable` do not come of it. */
export type AssertionOutcome = { readonly kind: "signed"; readonly credential: Record<string, unknown> } | PasskeyRefusal;

export type PasskeyFailure = PasskeyRefusal["kind"];

/** What a screen needs of the page to make passkeys. Tests of a screen's logic give a stand-in. */
export interface Passkeys {
  /** Whether this browser can make passkeys on this page. `false` when there is no page or no answer. */
  supported(): Promise<boolean>;
  /** Makes a passkey with `options`, calling the page before it returns. */
  create(options: Record<string, unknown>): Promise<PasskeyOutcome>;
  /** Asks a passkey for its answer to the sign-in's `options`, calling the page before it returns. */
  get(options: Record<string, unknown>): Promise<AssertionOutcome>;
  /** Stops the passkey under way, if any: its `create` or `get` then gives `aborted`. */
  cancel(): void;
}

/** Every word `passkey.create` and `passkey.get` answer with; web/host.test.ts holds app/web/host.js to the same list. */
export const PASSKEY_OUTCOMES = [
  "created",
  "signed",
  "cancelled",
  "aborted",
  "exists",
  "unsupported",
  "security",
  "unsuitable",
  "failed",
] as const satisfies readonly (PasskeyOutcome | AssertionOutcome)["kind"][];

const FAILURES: ReadonlySet<string> = new Set<string>(PASSKEY_OUTCOMES.filter((word) => word !== "created" && word !== "signed"));

/** Reads the page's answer whose word of success is `done`. Anything of another shape, and the other call's success, is `failed`. */
function readAnswer<Done extends "created" | "signed">(
  json: unknown,
  done: Done,
): { readonly kind: Done; readonly credential: Record<string, unknown> } | PasskeyRefusal {
  if (!isObject(json) || typeof json.outcome !== "string") return { kind: "failed" };
  if (json.outcome === done) return isObject(json.credential) ? { kind: done, credential: json.credential } : { kind: "failed" };
  return FAILURES.has(json.outcome) ? ({ kind: json.outcome } as PasskeyRefusal) : { kind: "failed" };
}

/** Reads the page's answer to `passkey.create`. Anything of another shape is `failed`. */
export function readPasskeyAnswer(json: unknown): PasskeyOutcome {
  return readAnswer(json, "created");
}

/** Reads the page's answer to `passkey.get`. Anything of another shape is `failed`. */
export function readAssertionAnswer(json: unknown): AssertionOutcome {
  return readAnswer(json, "signed");
}

/** What a refused `host.call` means: no page is `unsupported`; any other refusal a failure. */
function refused(error: unknown): PasskeyRefusal {
  return (error as { code?: unknown } | null)?.code === "ERR_FEATURE_UNAVAILABLE_ON_PLATFORM" ? { kind: "unsupported" } : { kind: "failed" };
}

/** The page's passkeys, through `host` of `nsh`. */
export const pagePasskeys: Passkeys = {
  supported: () => {
    if (!host.available()) return Promise.resolve(false);
    return host.call("passkey.supported").then(
      (json) => isObject(json) && json.supported === true,
      () => false,
    );
  },
  create: (options) => {
    if (!host.available()) return Promise.resolve({ kind: "unsupported" });
    return host.call("passkey.create", { options }, { timeout: 0 }).then(readPasskeyAnswer, refused);
  },
  get: (options) => {
    if (!host.available()) return Promise.resolve({ kind: "unsupported" });
    return host.call("passkey.get", { options }, { timeout: 0 }).then(readAssertionAnswer, refused);
  },
  cancel: () => {
    if (host.available()) void host.call("passkey.cancel").catch(() => undefined);
  },
};
