// The app's side of the page host script (app/web/host.js), which makes passkeys in the browser.
//
// The app reaches the page through `host.call` of `nsh`, for the three names that `nsh.json`
// grants in `capabilities.host`. Each answer is read here into one outcome, so a screen shows each
// case and none is forgotten, and an answer of another shape counts as a failure. A call never
// throws: a refusal of NSH's (no host, a name not granted) is an outcome too.
//
// `create` calls the page in the same turn as its own call, before it returns: a screen calls it
// first thing in its press handler, with nothing awaited before it, so that the browser still
// counts the person's press (wiki/questions/nsh-passkey-user-activation.md). It waits for the
// person without a time limit (`timeout: 0`): the passkey's options give the browser's prompt 300
// seconds, and the person may take them.
//
// On the macOS app there is no page, and `host.available()` is `false`: every passkey there is
// `unsupported`. The macOS app never opens setup (App.tsx); phase 3 brings its sign-in.

import { host } from "nsh";
import { isObject } from "./client";

/** The names of the page's functions, as `capabilities.host` in nsh.json grants them. */
export const PASSKEY_FUNCTIONS = ["passkey.supported", "passkey.create", "passkey.cancel"] as const;

/** What came of a request for a passkey, as app/web/host.js words it. */
export type PasskeyOutcome =
  | { readonly kind: "created"; readonly credential: Record<string, unknown> }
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

export type PasskeyFailure = Exclude<PasskeyOutcome, { kind: "created" }>["kind"];

/** What a screen needs of the page to make passkeys. Tests of a screen's logic give a stand-in. */
export interface Passkeys {
  /** Whether this browser can make passkeys on this page. `false` when there is no page or no answer. */
  supported(): Promise<boolean>;
  /** Makes a passkey with `options`, calling the page before it returns. */
  create(options: Record<string, unknown>): Promise<PasskeyOutcome>;
  /** Stops the passkey under way, if any: its `create` then gives `aborted`. */
  cancel(): void;
}

/** Every word `passkey.create` answers with; web/host.test.ts holds app/web/host.js to the same list. */
export const PASSKEY_OUTCOMES = [
  "created",
  "cancelled",
  "aborted",
  "exists",
  "unsupported",
  "security",
  "unsuitable",
  "failed",
] as const satisfies readonly PasskeyOutcome["kind"][];

const FAILURES: ReadonlySet<string> = new Set<string>(PASSKEY_OUTCOMES.filter((word) => word !== "created"));

/** Reads the page's answer to `passkey.create`. Anything of another shape is `failed`. */
export function readPasskeyAnswer(json: unknown): PasskeyOutcome {
  if (!isObject(json) || typeof json.outcome !== "string") return { kind: "failed" };
  if (json.outcome === "created") return isObject(json.credential) ? { kind: "created", credential: json.credential } : { kind: "failed" };
  return FAILURES.has(json.outcome) ? { kind: json.outcome as PasskeyFailure } : { kind: "failed" };
}

/** What a refused `host.call` means: no page is `unsupported`; any other refusal a failure. */
function refused(error: unknown): PasskeyOutcome {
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
  cancel: () => {
    if (host.available()) void host.call("passkey.cancel").catch(() => undefined);
  },
};
