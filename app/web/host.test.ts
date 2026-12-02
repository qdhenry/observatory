// The page host script (host.js), with a stand-in for the browser: the passkey request leaves in
// the same turn as the call, each answer of the browser becomes its word, and the bytes of a
// passkey travel as base64url both ways, with the browser's own JSON helpers and without them.
// The same for `passkey.get`, which asks a passkey for its answer to a sign-in (step F4).
// The real browsers were tried with the packaged app (the record of step F3).

import { describe, expect, test } from "nsh/test";
import { PASSKEY_FUNCTIONS, PASSKEY_OUTCOMES, readAssertionAnswer, readPasskeyAnswer } from "../api/passkeys";
import {
  assertionJSON,
  canGetPasskeys,
  canMakePasskeys,
  createHost,
  credentialJSON,
  fromBase64url,
  OUTCOMES,
  outcomeOf,
  passkeyFunctions,
  toBase64url,
  type Browser,
} from "./host.js";

const bytes = (...values: number[]) => new Uint8Array(values).buffer;
const list = (buffer: ArrayBuffer) => [...new Uint8Array(buffer)];

/** A browser error of the name `name`, as `navigator.credentials.create` rejects with. */
const failure = (name: string) => Object.assign(new Error(name), { name });

/** A new passkey as the browser gives it, without `toJSON` unless one is given. */
function passkey(extra: Record<string, unknown> = {}) {
  return {
    id: "a2V5",
    rawId: bytes(0x6b, 0x65, 0x79),
    type: "public-key",
    authenticatorAttachment: "platform",
    response: {
      clientDataJSON: bytes(0x7b, 0x7d),
      attestationObject: bytes(0xa0),
      getTransports: () => ["internal", "hybrid"],
    },
    getClientExtensionResults: () => ({ credProps: { rk: true } }),
    ...extra,
  };
}

const SERVER_OPTIONS = {
  rp: { id: "observatory.test", name: "Observatory" },
  user: { id: "AQID", name: "ada@northwind.example", displayName: "Ada Byron" },
  challenge: "BAUG",
  pubKeyCredParams: [{ type: "public-key", alg: -7 }],
  timeout: 300000,
  excludeCredentials: [{ type: "public-key", id: "Bwg" }],
  authenticatorSelection: { residentKey: "required", userVerification: "required" },
  attestation: "none",
};

/** A passkey's answer to a sign-in as the browser gives it, without `toJSON` unless one is given. */
function assertion(extra: Record<string, unknown> = {}) {
  return {
    id: "a2V5",
    rawId: bytes(0x6b, 0x65, 0x79),
    type: "public-key",
    authenticatorAttachment: "platform",
    response: {
      clientDataJSON: bytes(0x7b, 0x7d),
      authenticatorData: bytes(0x01, 0x02),
      signature: bytes(0x03),
      userHandle: bytes(0x04, 0x05) as ArrayBuffer | null,
    },
    getClientExtensionResults: () => ({}),
    ...extra,
  };
}

/** The options of a sign-in, as `POST /api/v1/sign-in/options` answers them. */
const SIGN_IN_OPTIONS = {
  challenge: "BAUG",
  timeout: 300000,
  rpId: "observatory.test",
  allowCredentials: [] as { type: string; id: string }[],
  userVerification: "required",
};

interface Stand {
  secure?: boolean;
  withPublicKeyCredential?: boolean;
  /** `PublicKeyCredential.parseCreationOptionsFromJSON`, which older browsers lack. */
  parse?: (json: unknown) => unknown;
  create?: (options: { publicKey: unknown; signal: AbortSignal }) => unknown;
  /** `PublicKeyCredential.parseRequestOptionsFromJSON`, which older browsers lack. */
  parseRequest?: (json: unknown) => unknown;
  get?: (options: { publicKey: unknown; signal: AbortSignal }) => unknown;
  /** A browser whose `navigator.credentials` has no `get`. */
  withoutGet?: boolean;
}

function browser(given: Stand = {}) {
  const requests: { publicKey: unknown; signal: AbortSignal }[] = [];
  /** Each request of `navigator.credentials.get`, with every member it was given. */
  const gets: Record<string, unknown>[] = [];
  const PublicKeyCredential = Object.assign(function PublicKeyCredential() {}, {
    ...(given.parse ? { parseCreationOptionsFromJSON: given.parse } : {}),
    ...(given.parseRequest ? { parseRequestOptionsFromJSON: given.parseRequest } : {}),
  });
  const stand: Browser = {
    isSecureContext: given.secure ?? true,
    PublicKeyCredential: given.withPublicKeyCredential === false ? undefined : PublicKeyCredential,
    navigator: {
      credentials: {
        create: (options: unknown) => {
          const request = options as { publicKey: unknown; signal: AbortSignal };
          requests.push(request);
          return (given.create ?? (() => Promise.resolve(passkey())))(request) as Promise<unknown>;
        },
        ...(given.withoutGet
          ? {}
          : {
              get: (options: unknown) => {
                const request = options as { publicKey: unknown; signal: AbortSignal };
                gets.push(request as unknown as Record<string, unknown>);
                return (given.get ?? (() => Promise.resolve(assertion())))(request) as Promise<unknown>;
              },
            }),
      },
    },
    AbortController,
  };
  return { stand, requests, gets };
}

const call = (stand: Browser, name: string, args?: unknown) => passkeyFunctions(stand).get(name)!(args);

describe("base64url", () => {
  test("every byte, in every length that leaves a remainder, goes there and back", () => {
    const all = Array.from({ length: 256 }, (_, value) => value);
    for (const length of [0, 1, 2, 3, 4, 5, 256]) {
      const given = all.slice(0, length);
      const text = toBase64url(bytes(...given));
      expect(/^[A-Za-z0-9_-]*$/.test(text)).toBe(true);
      expect(list(fromBase64url(text))).toEqual(given);
    }
  });

  test("known texts: the letters of URLs, no padding; padding is taken back", () => {
    expect(toBase64url(new TextEncoder().encode("hello"))).toBe("aGVsbG8");
    expect(toBase64url(bytes(0xfb, 0xff))).toBe("-_8");
    expect(list(fromBase64url("-_8"))).toEqual([0xfb, 0xff]);
    expect(list(fromBase64url("aGVsbG8="))).toEqual([...new TextEncoder().encode("hello")]);
  });

  test("text that is not base64url is refused", () => {
    for (const text of ["a+b/", "abcde", "ab cd", 7, null]) expect(() => fromBase64url(text as string)).toThrow();
  });
});

describe("whether this page can make passkeys", () => {
  test("only in a secure context, with PublicKeyCredential and navigator.credentials.create", () => {
    expect(canMakePasskeys(browser().stand)).toBe(true);
    expect(canMakePasskeys(browser({ secure: false }).stand)).toBe(false);
    expect(canMakePasskeys(browser({ withPublicKeyCredential: false }).stand)).toBe(false);
    expect(canMakePasskeys({ ...browser().stand, navigator: {} })).toBe(false);
    expect(call(browser({ secure: false }).stand, "passkey.supported")).toEqual({ supported: false });
    expect(call(browser().stand, "passkey.supported")).toEqual({ supported: true });
  });

  test("a page whose browser cannot is `unsupported`, and nothing is asked of the browser", () => {
    for (const given of [{ secure: false }, { withPublicKeyCredential: false }]) {
      const { stand, requests } = browser(given);
      expect(call(stand, "passkey.create", { options: SERVER_OPTIONS })).toEqual({ outcome: "unsupported" });
      expect(requests).toEqual([]);
    }
  });
});

describe("making a passkey", () => {
  test("the browser is asked in the same turn as the call, with the browser's own reading of the options", async () => {
    const read: unknown[] = [];
    const { stand, requests } = browser({ parse: (json) => (read.push(json), { parsed: true }) });
    const answer = call(stand, "passkey.create", { options: SERVER_OPTIONS });
    // No `await` yet: the request has left already.
    expect(requests).toHaveLength(1);
    expect(read).toEqual([SERVER_OPTIONS]);
    expect(requests[0]!.publicKey).toEqual({ parsed: true });
    expect(requests[0]!.signal.aborted).toBe(false);
    expect(await answer).toMatchObject({ outcome: "created" });
  });

  test("without the browser's reader, the bytes of the options are read by hand and the rest is kept", () => {
    const { stand, requests } = browser();
    void call(stand, "passkey.create", { options: SERVER_OPTIONS });
    const publicKey = requests[0]!.publicKey as {
      challenge: ArrayBuffer;
      user: { id: ArrayBuffer; name: string };
      excludeCredentials: { id: ArrayBuffer; type: string }[];
      authenticatorSelection: unknown;
    };
    expect(list(publicKey.challenge)).toEqual([4, 5, 6]);
    expect(list(publicKey.user.id)).toEqual([1, 2, 3]);
    expect(publicKey.user.name).toBe("ada@northwind.example");
    expect(publicKey.excludeCredentials.map((known) => [known.type, list(known.id)])).toEqual([["public-key", [7, 8]]]);
    expect(publicKey.authenticatorSelection).toEqual(SERVER_OPTIONS.authenticatorSelection);
  });

  test("options it cannot read are `failed`, and the browser is not asked", () => {
    for (const options of [undefined, null, [], "x", { ...SERVER_OPTIONS, challenge: "not base64!" }, { ...SERVER_OPTIONS, user: {} }]) {
      const { stand, requests } = browser();
      expect(call(stand, "passkey.create", { options })).toEqual({ outcome: "failed" });
      expect(requests).toEqual([]);
    }
  });

  test("the new passkey comes back as JSON: by its own toJSON, or by hand where that is missing or fails", async () => {
    const byHand = {
      id: "a2V5",
      rawId: "a2V5",
      type: "public-key",
      response: { clientDataJSON: "e30", attestationObject: "oA", transports: ["internal", "hybrid"] },
      clientExtensionResults: { credProps: { rk: true } },
      authenticatorAttachment: "platform",
    };
    const own = { id: "own", response: { clientDataJSON: "e30" } };
    const cases: [string, unknown, unknown][] = [
      ["its own toJSON", passkey({ toJSON: () => own }), own],
      ["no toJSON", passkey(), byHand],
      ["a toJSON that throws", passkey({ toJSON: () => { throw new Error("no"); } }), byHand],
    ];
    for (const [kind, made, json] of cases) {
      const { stand } = browser({ create: () => Promise.resolve(made) });
      expect([kind, await call(stand, "passkey.create", { options: SERVER_OPTIONS })]).toEqual([kind, { outcome: "created", credential: json }]);
    }
    expect(credentialJSON(passkey({ getClientExtensionResults: undefined, authenticatorAttachment: null }))).toMatchObject({ clientExtensionResults: {} });
  });

  test("each answer of the browser becomes its word", async () => {
    const CASES: [string, string][] = [
      ["NotAllowedError", "cancelled"],
      ["AbortError", "aborted"],
      ["InvalidStateError", "exists"],
      ["SecurityError", "security"],
      ["NotSupportedError", "unsuitable"],
      ["ConstraintError", "unsuitable"],
      ["UnknownError", "failed"],
      ["TypeError", "failed"],
    ];
    for (const [name, word] of CASES) {
      expect([name, outcomeOf(failure(name))]).toEqual([name, word]);
      const rejected = browser({ create: () => Promise.reject(failure(name)) });
      expect([name, await call(rejected.stand, "passkey.create", { options: SERVER_OPTIONS })]).toEqual([name, { outcome: word }]);
      const thrown = browser({
        create: () => {
          throw failure(name);
        },
      });
      expect([name, await call(thrown.stand, "passkey.create", { options: SERVER_OPTIONS })]).toEqual([name, { outcome: word }]);
    }
    expect(outcomeOf(undefined)).toBe("failed");
    const nothing = browser({ create: () => Promise.resolve(null) });
    expect(await call(nothing.stand, "passkey.create", { options: SERVER_OPTIONS })).toEqual({ outcome: "failed" });
  });

  test("`passkey.cancel` stops the passkey under way, which answers `aborted`; with none under way it says so", async () => {
    const { stand, requests } = browser({
      create: ({ signal }) => new Promise((_, reject) => signal.addEventListener("abort", () => reject(failure("AbortError")))),
    });
    const functions = passkeyFunctions(stand);
    const making = functions.get("passkey.create")!({ options: SERVER_OPTIONS });
    expect(functions.get("passkey.cancel")!()).toEqual({ cancelled: true });
    expect(requests[0]!.signal.aborted).toBe(true);
    expect(await making).toEqual({ outcome: "aborted" });
    expect(functions.get("passkey.cancel")!()).toEqual({ cancelled: false });
  });

  test("a new request stops the one under way", () => {
    const { stand, requests } = browser({ create: () => new Promise(() => undefined) });
    const functions = passkeyFunctions(stand);
    void functions.get("passkey.create")!({ options: SERVER_OPTIONS });
    void functions.get("passkey.create")!({ options: SERVER_OPTIONS });
    expect(requests.map((request) => request.signal.aborted)).toEqual([true, false]);
  });
});

describe("signing in with a passkey", () => {
  const signal = (request: Record<string, unknown>) => request.signal as AbortSignal;

  test("the browser is asked in the same turn as the call, with its own reading of the options, a signal, and no `mediation`", async () => {
    const read: unknown[] = [];
    const { stand, gets, requests } = browser({ parseRequest: (json) => (read.push(json), { parsed: true }) });
    const answer = call(stand, "passkey.get", { options: SIGN_IN_OPTIONS });
    // No `await` yet: the request has left already.
    expect(gets).toHaveLength(1);
    expect(read).toEqual([SIGN_IN_OPTIONS]);
    // `publicKey` and `signal`, and nothing else: a `mediation` would hide the browser's prompt.
    expect(Object.keys(gets[0]!).sort()).toEqual(["publicKey", "signal"]);
    expect(gets[0]!.publicKey).toEqual({ parsed: true });
    expect(signal(gets[0]!).aborted).toBe(false);
    expect(await answer).toMatchObject({ outcome: "signed" });
    // It made no passkey.
    expect(requests).toEqual([]);
  });

  test("without the browser's reader, the bytes of the options are read by hand and the rest is kept", () => {
    const { stand, gets } = browser();
    void call(stand, "passkey.get", { options: { ...SIGN_IN_OPTIONS, allowCredentials: [{ type: "public-key", id: "Bwg" }] } });
    const publicKey = gets[0]!.publicKey as {
      challenge: ArrayBuffer;
      rpId: string;
      userVerification: string;
      timeout: number;
      allowCredentials: { id: ArrayBuffer; type: string }[];
    };
    expect(list(publicKey.challenge)).toEqual([4, 5, 6]);
    expect(publicKey.allowCredentials.map((known) => [known.type, list(known.id)])).toEqual([["public-key", [7, 8]]]);
    expect([publicKey.rpId, publicKey.userVerification, publicKey.timeout]).toEqual(["observatory.test", "required", 300000]);
    // An empty list, as the server sends for a passkey found without a typed name, stays one.
    const empty = browser();
    void call(empty.stand, "passkey.get", { options: SIGN_IN_OPTIONS });
    expect((empty.gets[0]!.publicKey as { allowCredentials: unknown[] }).allowCredentials).toEqual([]);
  });

  test("options it cannot read are `failed`, and the browser is not asked", () => {
    for (const options of [undefined, null, [], "x", { ...SIGN_IN_OPTIONS, challenge: "not base64!" }, { ...SIGN_IN_OPTIONS, challenge: undefined }]) {
      const { stand, gets } = browser();
      expect(call(stand, "passkey.get", { options })).toEqual({ outcome: "failed" });
      expect(gets).toEqual([]);
    }
  });

  test("a page whose browser cannot is `unsupported`, and nothing is asked of the browser", () => {
    expect(canGetPasskeys(browser().stand)).toBe(true);
    for (const given of [{ secure: false }, { withPublicKeyCredential: false }, { withoutGet: true }]) {
      const { stand, gets } = browser(given);
      expect(canGetPasskeys(stand)).toBe(false);
      expect(call(stand, "passkey.get", { options: SIGN_IN_OPTIONS })).toEqual({ outcome: "unsupported" });
      expect(gets).toEqual([]);
    }
  });

  test("the answer comes back as JSON: by its own toJSON, or by hand where that is missing or fails", async () => {
    const byHand = {
      id: "a2V5",
      rawId: "a2V5",
      type: "public-key",
      response: { clientDataJSON: "e30", authenticatorData: "AQI", signature: "Aw", userHandle: "BAU" },
      clientExtensionResults: {},
      authenticatorAttachment: "platform",
    };
    const own = { id: "own", response: { signature: "Aw" } };
    const cases: [string, unknown, unknown][] = [
      ["its own toJSON", assertion({ toJSON: () => own }), own],
      ["no toJSON", assertion(), byHand],
      ["a toJSON that throws", assertion({ toJSON: () => { throw new Error("no"); } }), byHand],
    ];
    for (const [kind, given, json] of cases) {
      const { stand } = browser({ get: () => Promise.resolve(given) });
      expect([kind, await call(stand, "passkey.get", { options: SIGN_IN_OPTIONS })]).toEqual([kind, { outcome: "signed", credential: json }]);
    }
    // A passkey that gives no user handle: the member is left out, not sent as `null`.
    const without = assertion();
    without.response.userHandle = null;
    expect("userHandle" in (assertionJSON(without).response as object)).toBe(false);
    expect(assertionJSON(assertion({ getClientExtensionResults: undefined, authenticatorAttachment: null }))).toMatchObject({ clientExtensionResults: {} });
  });

  test("each answer of the browser becomes its word, as for `passkey.create`", async () => {
    const CASES: [string, string][] = [
      ["NotAllowedError", "cancelled"],
      ["AbortError", "aborted"],
      ["InvalidStateError", "exists"],
      ["SecurityError", "security"],
      ["NotSupportedError", "unsuitable"],
      ["ConstraintError", "unsuitable"],
      ["UnknownError", "failed"],
      ["TypeError", "failed"],
    ];
    for (const [name, word] of CASES) {
      const rejected = browser({ get: () => Promise.reject(failure(name)) });
      expect([name, await call(rejected.stand, "passkey.get", { options: SIGN_IN_OPTIONS })]).toEqual([name, { outcome: word }]);
      const thrown = browser({
        get: () => {
          throw failure(name);
        },
      });
      expect([name, await call(thrown.stand, "passkey.get", { options: SIGN_IN_OPTIONS })]).toEqual([name, { outcome: word }]);
    }
    const nothing = browser({ get: () => Promise.resolve(null) });
    expect(await call(nothing.stand, "passkey.get", { options: SIGN_IN_OPTIONS })).toEqual({ outcome: "failed" });
  });

  test("`passkey.cancel` stops the sign-in under way, which answers `aborted`", async () => {
    const { stand, gets } = browser({
      get: ({ signal: given }) => new Promise((_, reject) => given.addEventListener("abort", () => reject(failure("AbortError")))),
    });
    const functions = passkeyFunctions(stand);
    const asking = functions.get("passkey.get")!({ options: SIGN_IN_OPTIONS });
    expect(functions.get("passkey.cancel")!()).toEqual({ cancelled: true });
    expect(signal(gets[0]!).aborted).toBe(true);
    expect(await asking).toEqual({ outcome: "aborted" });
    expect(functions.get("passkey.cancel")!()).toEqual({ cancelled: false });
  });

  test("one request at a time, of either kind: a new one stops the one under way", () => {
    const { stand, gets, requests } = browser({ get: () => new Promise(() => undefined), create: () => new Promise(() => undefined) });
    const functions = passkeyFunctions(stand);
    void functions.get("passkey.get")!({ options: SIGN_IN_OPTIONS });
    void functions.get("passkey.create")!({ options: SERVER_OPTIONS });
    expect(signal(gets[0]!).aborted).toBe(true);
    void functions.get("passkey.get")!({ options: SIGN_IN_OPTIONS });
    expect(requests[0]!.signal.aborted).toBe(true);
    expect(signal(gets[1]!).aborted).toBe(false);
  });
});

describe("the page's functions", () => {
  test("four names, the ones nsh.json grants; any other is refused", () => {
    expect([...passkeyFunctions(browser().stand).keys()]).toEqual([...PASSKEY_FUNCTIONS]);
    expect([...PASSKEY_FUNCTIONS]).toEqual(["passkey.supported", "passkey.create", "passkey.get", "passkey.cancel"]);
    expect(() => createHost().call("passkey.other")).toThrow();
    expect(() => createHost().call("toString")).toThrow();
  });

  test("the words the script answers are the words the app reads, and each reads as itself", () => {
    expect([...OUTCOMES].sort()).toEqual([...PASSKEY_OUTCOMES].sort());
    for (const word of OUTCOMES.filter((outcome) => outcome !== "created" && outcome !== "signed")) {
      expect(readPasskeyAnswer({ outcome: word })).toEqual({ kind: word });
      expect(readAssertionAnswer({ outcome: word })).toEqual({ kind: word });
    }
    expect(readPasskeyAnswer({ outcome: "created", credential: { id: "k" } })).toEqual({ kind: "created", credential: { id: "k" } });
    expect(readAssertionAnswer({ outcome: "signed", credential: { id: "k" } })).toEqual({ kind: "signed", credential: { id: "k" } });
    // The success of the other call is no answer to this one.
    expect(readPasskeyAnswer({ outcome: "signed", credential: { id: "k" } })).toEqual({ kind: "failed" });
    expect(readAssertionAnswer({ outcome: "created", credential: { id: "k" } })).toEqual({ kind: "failed" });
    for (const junk of [null, {}, { outcome: "signed" }, { outcome: "signed", credential: [] }, { outcome: "teapot" }, "signed"]) {
      expect(readAssertionAnswer(junk)).toEqual({ kind: "failed" });
    }
    for (const junk of [null, {}, { outcome: "created" }, { outcome: "created", credential: [] }, { outcome: "teapot" }, "created"]) {
      expect(readPasskeyAnswer(junk)).toEqual({ kind: "failed" });
    }
  });

  test("the script that ships reads the page's own browser: here, the test's, which has none", () => {
    expect(createHost().call("passkey.supported")).toEqual({ supported: false });
    expect(createHost().call("passkey.get", { options: SIGN_IN_OPTIONS })).toEqual({ outcome: "unsupported" });
  });
});
