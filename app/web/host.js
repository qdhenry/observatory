// The page host script of the browser app: the part of Observatory that runs in the page itself,
// outside NSH, and makes passkeys (step F3 of wiki/plans/install-and-claim.md).
//
// `app/nsh.json` names this module in `web.host`. `nsh package --target web` copies it into the
// site as it is (`host.<digest>.js`), and the page runs `createHost` before the app starts. The app
// reaches it with `host.call(name, args)` of `nsh`, for the three names that `capabilities.host`
// grants, and each call travels as JSON both ways. So this file imports nothing, and every byte of
// a passkey travels as base64url text, as Web Authentication Level 3 writes it in JSON.
//
// | Name                | Takes            | Answers                                                         |
// |---------------------|------------------|-----------------------------------------------------------------|
// | `passkey.supported` | nothing          | `{"supported":true}` when this browser can make passkeys here   |
// | `passkey.create`    | `{"options":…}`  | `{"outcome":"created","credential":…}`, or another outcome below |
// | `passkey.cancel`    | nothing          | `{"cancelled":true}` when a passkey was being made              |
//
// `options` is what `POST /api/v1/setup/account/options` answers as `options`: the `publicKey`
// member of `navigator.credentials.create`, in its JSON form. `credential` is what
// `PublicKeyCredential.toJSON()` gives, which `POST /api/v1/setup/account` takes.
//
// The browser asks for the person's own press before it makes a passkey: the press must still
// count when `navigator.credentials.create` runs (transient user activation). Q's trial of
// 2026-11-29 found that a call from an NSH button through `host.call` still counts in Chrome and
// Safari, when the app calls at once from the press (wiki/questions/nsh-passkey-user-activation.md).
// So nothing here waits before `navigator.credentials.create` either: reading the options is done
// in the same turn.
//
// What the browser says, as one stable word that the app has a sentence for (app/api/passkeys.ts):
//
// | The browser                                                      | `outcome`     |
// |------------------------------------------------------------------|---------------|
// | Made the passkey                                                 | `created`     |
// | `NotAllowedError`: the person closed the prompt, or it timed out | `cancelled`   |
// | `AbortError`: `passkey.cancel` stopped it                        | `aborted`     |
// | `InvalidStateError`: the device holds a passkey it was told to leave out | `exists` |
// | No `PublicKeyCredential`, no `navigator.credentials.create`, or not a secure context | `unsupported` |
// | `SecurityError`: the page's address does not fit the passkey's   | `security`    |
// | `NotSupportedError`, `ConstraintError`: the device cannot keep such a passkey | `unsuitable` |
// | Anything else, options it cannot read, or an answer it cannot write as JSON | `failed` |
//
// A browser that lacks `PublicKeyCredential.parseCreationOptionsFromJSON` or `toJSON()` (Chrome
// before 129, Safari before 18, some password managers' own passkeys) gets the same work done by
// hand below. Nothing of the options or the passkey is logged or kept once the call answers.

/** The letters of base64url (RFC 4648, section 5), in the order of their values. */
const ALPHABET = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/** The words `passkey.create` answers with. app/api/passkeys.ts reads the same list. */
export const OUTCOMES = ["created", "cancelled", "aborted", "exists", "unsupported", "security", "unsuitable", "failed"];

/** Bytes (an `ArrayBuffer` or a view of one) as base64url text, without padding. */
export function toBase64url(given) {
  const bytes = ArrayBuffer.isView(given)
    ? new Uint8Array(given.buffer, given.byteOffset, given.byteLength)
    : new Uint8Array(given);
  let text = "";
  for (let at = 0; at < bytes.length; at += 3) {
    const left = bytes.length - at;
    const value = (bytes[at] << 16) | ((left > 1 ? bytes[at + 1] : 0) << 8) | (left > 2 ? bytes[at + 2] : 0);
    text += ALPHABET[(value >> 18) & 63] + ALPHABET[(value >> 12) & 63];
    if (left > 1) text += ALPHABET[(value >> 6) & 63];
    if (left > 2) text += ALPHABET[value & 63];
  }
  return text;
}

/** Base64url text as an `ArrayBuffer`. Padding at its end is taken; any other letter throws a `TypeError`. */
export function fromBase64url(given) {
  if (typeof given !== "string") throw new TypeError("not base64url");
  const text = given.replace(/=+$/, "");
  if (!/^[A-Za-z0-9_-]*$/.test(text) || text.length % 4 === 1) throw new TypeError("not base64url");
  const bytes = new Uint8Array(Math.floor((text.length * 3) / 4));
  let at = 0;
  let value = 0;
  let bits = 0;
  for (const letter of text) {
    value = ((value << 6) | ALPHABET.indexOf(letter)) & 0xffffff;
    bits += 6;
    if (bits >= 8) {
      bits -= 8;
      bytes[at++] = (value >> bits) & 255;
    }
  }
  return bytes.buffer;
}

/** Whether `browser` (the page's `globalThis`) can make a passkey on this page. */
export function canMakePasskeys(browser) {
  return (
    browser.isSecureContext === true &&
    typeof browser.PublicKeyCredential === "function" &&
    typeof browser.navigator?.credentials?.create === "function"
  );
}

/**
 * The server's options in the form `navigator.credentials.create` takes as `publicKey`: through
 * the browser's own reader where it has one, else by hand, for the three members that hold bytes.
 */
export function creationOptions(browser, json) {
  if (typeof json !== "object" || json === null || Array.isArray(json)) throw new TypeError("no options");
  const reader = browser.PublicKeyCredential.parseCreationOptionsFromJSON;
  if (typeof reader === "function") return reader.call(browser.PublicKeyCredential, json);
  const options = { ...json, challenge: fromBase64url(json.challenge), user: { ...json.user, id: fromBase64url(json.user?.id) } };
  if (Array.isArray(json.excludeCredentials)) {
    options.excludeCredentials = json.excludeCredentials.map((known) => ({ ...known, id: fromBase64url(known.id) }));
  }
  return options;
}

/** The new passkey as JSON: its own `toJSON()` where it has one that works, else by hand. */
export function credentialJSON(credential) {
  if (typeof credential.toJSON === "function") {
    try {
      const json = credential.toJSON();
      if (typeof json === "object" && json !== null) return JSON.parse(JSON.stringify(json));
    } catch {
      // Some password managers give a passkey whose toJSON fails: it is written by hand below.
    }
  }
  const response = credential.response;
  const json = {
    id: credential.id,
    rawId: toBase64url(credential.rawId),
    type: credential.type,
    response: {
      clientDataJSON: toBase64url(response.clientDataJSON),
      attestationObject: toBase64url(response.attestationObject),
      transports: typeof response.getTransports === "function" ? response.getTransports() : [],
    },
    clientExtensionResults:
      typeof credential.getClientExtensionResults === "function" ? credential.getClientExtensionResults() : {},
  };
  if (typeof credential.authenticatorAttachment === "string") json.authenticatorAttachment = credential.authenticatorAttachment;
  // Only JSON travels back to the app: what JSON cannot hold is left out here, not refused there.
  return JSON.parse(JSON.stringify(json));
}

/** The outcome word for what `navigator.credentials.create` rejected with. */
export function outcomeOf(error) {
  switch (error?.name) {
    case "NotAllowedError":
      return "cancelled";
    case "AbortError":
      return "aborted";
    case "InvalidStateError":
      return "exists";
    case "SecurityError":
      return "security";
    case "NotSupportedError":
    case "ConstraintError":
      return "unsuitable";
    default:
      return "failed";
  }
}

/**
 * The functions this page answers, by their exact names, for the browser `browser` (the page's
 * `globalThis`; a test gives a stand-in). One passkey is made at a time: a new request stops the
 * one under way, and `passkey.cancel` stops it, as when the screen goes away.
 */
export function passkeyFunctions(browser) {
  let pending = null;

  const create = (args) => {
    if (!canMakePasskeys(browser)) return { outcome: "unsupported" };
    let publicKey;
    try {
      publicKey = creationOptions(browser, args?.options);
    } catch {
      return { outcome: "failed" };
    }
    pending?.abort();
    const controller = new browser.AbortController();
    pending = controller;
    const settle = (outcome) => {
      if (pending === controller) pending = null;
      return outcome;
    };
    let making;
    try {
      // The first thing that leaves this turn: the press must still count here.
      making = browser.navigator.credentials.create({ publicKey, signal: controller.signal });
    } catch (error) {
      return settle({ outcome: outcomeOf(error) });
    }
    return Promise.resolve(making).then(
      (credential) => {
        if (typeof credential !== "object" || credential === null) return settle({ outcome: "failed" });
        try {
          return settle({ outcome: "created", credential: credentialJSON(credential) });
        } catch {
          return settle({ outcome: "failed" });
        }
      },
      (error) => settle({ outcome: outcomeOf(error) }),
    );
  };

  const cancel = () => {
    const under = pending;
    pending = null;
    under?.abort();
    return { cancelled: under !== null };
  };

  return new Map([
    ["passkey.supported", () => ({ supported: canMakePasskeys(browser) })],
    ["passkey.create", create],
    ["passkey.cancel", cancel],
  ]);
}

/** What the page runs before the app starts: the answers to the app's `host.call`. */
export function createHost() {
  const functions = passkeyFunctions(globalThis);
  return {
    call(name, args) {
      const answer = functions.get(name);
      if (answer === undefined) throw new Error(`no host function ${name}`);
      return answer(args);
    },
  };
}
