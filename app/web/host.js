// The page host script of the browser app: the part of Observatory that runs in the page itself,
// outside NSH, and makes passkeys (step F3 of wiki/plans/install-and-claim.md) and signs in with
// them (step F4).
//
// `app/nsh.json` names this module in `web.host`. `nsh package --target web` copies it into the
// site as it is (`host.<digest>.js`), and the page runs `createHost` before the app starts. The app
// reaches it with `host.call(name, args)` of `nsh`, for the four names that `capabilities.host`
// grants, and each call travels as JSON both ways. So this file imports nothing, and every byte of
// a passkey travels as base64url text, as Web Authentication Level 3 writes it in JSON.
//
// | Name                | Takes            | Answers                                                         |
// |---------------------|------------------|-----------------------------------------------------------------|
// | `passkey.supported` | nothing          | `{"supported":true}` when this browser can make passkeys here   |
// | `passkey.create`    | `{"options":…}`  | `{"outcome":"created","credential":…}`, or another outcome below |
// | `passkey.get`       | `{"options":…}`  | `{"outcome":"signed","credential":…}`, or another outcome below  |
// | `passkey.cancel`    | nothing          | `{"cancelled":true}` when a passkey was being made or asked for |
//
// For `passkey.create`, `options` is what `POST /api/v1/setup/account/options` answers as
// `options` (and `POST /api/v1/reset/options`, for a new passkey after a reset): the `publicKey`
// member of `navigator.credentials.create`, in its JSON form. `credential` is what
// `PublicKeyCredential.toJSON()` gives, which `POST /api/v1/setup/account` takes.
//
// For `passkey.get`, `options` is what `POST /api/v1/sign-in/options` answers as `options`: the
// `publicKey` member of `navigator.credentials.get`. The call passes no `mediation`: a press
// starts the sign-in, and the browser shows its prompt (crates/observatory-server/src/passkey.rs).
// `credential` is the browser's answer as `toJSON()` gives it, which `POST /api/v1/sign-in` takes.
//
// The browser asks for the person's own press before it makes a passkey: the press must still
// count when `navigator.credentials.create` runs (transient user activation). Q's trial of
// 2026-11-29 found that a call from an NSH button through `host.call` still counts in Chrome and
// Safari, when the app calls at once from the press (wiki/questions/nsh-passkey-user-activation.md).
// So nothing here waits before `navigator.credentials.create` or `navigator.credentials.get`
// either: reading the options is done in the same turn.
//
// What the browser says, as one stable word that the app has a sentence for (app/api/passkeys.ts):
//
// | The browser                                                      | `outcome`     |
// |------------------------------------------------------------------|---------------|
// | Made the passkey (`passkey.create`)                              | `created`     |
// | Gave the passkey's answer (`passkey.get`)                        | `signed`      |
// | `NotAllowedError`: the person closed the prompt, or it timed out | `cancelled`   |
// | `AbortError`: `passkey.cancel` stopped it                        | `aborted`     |
// | `InvalidStateError`: the device holds a passkey it was told to leave out | `exists` |
// | No `PublicKeyCredential`, no `navigator.credentials.create` (or `.get`), or not a secure context | `unsupported` |
// | `SecurityError`: the page's address does not fit the passkey's   | `security`    |
// | `NotSupportedError`, `ConstraintError`: the device cannot keep such a passkey | `unsuitable` |
// | Anything else, options it cannot read, or an answer it cannot write as JSON | `failed` |
//
// A browser that lacks `PublicKeyCredential.parseCreationOptionsFromJSON`,
// `parseRequestOptionsFromJSON` or `toJSON()` (Chrome before 129, Safari before 18, some password
// managers' own passkeys) gets the same work done by hand below. Nothing of the options or the passkey is logged or kept once the call answers.

/** The letters of base64url (RFC 4648, section 5), in the order of their values. */
const ALPHABET = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/** The words `passkey.create` and `passkey.get` answer with. app/api/passkeys.ts reads the same list. */
export const OUTCOMES = ["created", "signed", "cancelled", "aborted", "exists", "unsupported", "security", "unsuitable", "failed"];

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

/** Whether `browser` can ask a passkey for its answer on this page: what a sign-in needs. */
export function canGetPasskeys(browser) {
  return (
    browser.isSecureContext === true &&
    typeof browser.PublicKeyCredential === "function" &&
    typeof browser.navigator?.credentials?.get === "function"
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

/**
 * A sign-in's options in the form `navigator.credentials.get` takes as `publicKey`: through the
 * browser's own reader where it has one, else by hand, for the two members that hold bytes.
 */
export function requestOptions(browser, json) {
  if (typeof json !== "object" || json === null || Array.isArray(json)) throw new TypeError("no options");
  const reader = browser.PublicKeyCredential.parseRequestOptionsFromJSON;
  if (typeof reader === "function") return reader.call(browser.PublicKeyCredential, json);
  const options = { ...json, challenge: fromBase64url(json.challenge) };
  if (Array.isArray(json.allowCredentials)) {
    options.allowCredentials = json.allowCredentials.map((known) => ({ ...known, id: fromBase64url(known.id) }));
  }
  return options;
}

/** What a credential's own `toJSON()` gives, where it has one that works; else `null`. */
function ownJSON(credential) {
  if (typeof credential.toJSON !== "function") return null;
  try {
    const json = credential.toJSON();
    if (typeof json === "object" && json !== null) return JSON.parse(JSON.stringify(json));
  } catch {
    // Some password managers give a passkey whose toJSON fails: it is written by hand instead.
  }
  return null;
}

/** The new passkey as JSON: its own `toJSON()` where it has one that works, else by hand. */
export function credentialJSON(credential) {
  const own = ownJSON(credential);
  if (own !== null) return own;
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

/** A passkey's answer to a sign-in as JSON: its own `toJSON()` where it has one that works, else by hand. */
export function assertionJSON(credential) {
  const own = ownJSON(credential);
  if (own !== null) return own;
  const response = credential.response;
  const json = {
    id: credential.id,
    rawId: toBase64url(credential.rawId),
    type: credential.type,
    response: {
      clientDataJSON: toBase64url(response.clientDataJSON),
      authenticatorData: toBase64url(response.authenticatorData),
      signature: toBase64url(response.signature),
    },
    clientExtensionResults:
      typeof credential.getClientExtensionResults === "function" ? credential.getClientExtensionResults() : {},
  };
  // The user handle names the account: a passkey that can be found without a typed name gives one.
  if (response.userHandle != null) json.response.userHandle = toBase64url(response.userHandle);
  if (typeof credential.authenticatorAttachment === "string") json.authenticatorAttachment = credential.authenticatorAttachment;
  return JSON.parse(JSON.stringify(json));
}

/** The outcome word for what `navigator.credentials.create` or `.get` rejected with. */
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
 * `globalThis`; a test gives a stand-in). One passkey is made or asked for at a time: a new request
 * stops the one under way, and `passkey.cancel` stops either, as when the screen goes away.
 */
export function passkeyFunctions(browser) {
  let pending = null;

  /**
   * One request of the browser. `kind` says whether this page can make it, how the options are
   * read, which call of the browser it is, the word of its success, and how its answer is written.
   */
  const request = (kind, args) => {
    if (!kind.can(browser)) return { outcome: "unsupported" };
    let publicKey;
    try {
      publicKey = kind.read(browser, args?.options);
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
    let asking;
    try {
      // The first thing that leaves this turn: the press must still count here. No `mediation`.
      asking = browser.navigator.credentials[kind.call]({ publicKey, signal: controller.signal });
    } catch (error) {
      return settle({ outcome: outcomeOf(error) });
    }
    return Promise.resolve(asking).then(
      (credential) => {
        if (typeof credential !== "object" || credential === null) return settle({ outcome: "failed" });
        try {
          return settle({ outcome: kind.word, credential: kind.write(credential) });
        } catch {
          return settle({ outcome: "failed" });
        }
      },
      (error) => settle({ outcome: outcomeOf(error) }),
    );
  };

  const CREATE = { can: canMakePasskeys, read: creationOptions, call: "create", word: "created", write: credentialJSON };
  const GET = { can: canGetPasskeys, read: requestOptions, call: "get", word: "signed", write: assertionJSON };

  const cancel = () => {
    const under = pending;
    pending = null;
    under?.abort();
    return { cancelled: under !== null };
  };

  return new Map([
    ["passkey.supported", () => ({ supported: canMakePasskeys(browser) })],
    ["passkey.create", (args) => request(CREATE, args)],
    ["passkey.get", (args) => request(GET, args)],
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
