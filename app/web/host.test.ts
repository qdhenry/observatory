// The page host script (host.js), with a stand-in for the browser: the passkey request leaves in
// the same turn as the call, each answer of the browser becomes its word, and the bytes of a
// passkey travel as base64url both ways, with the browser's own JSON helpers and without them.
// The real browsers were tried with the packaged app (the record of step F3).

import { describe, expect, test } from "nsh/test";
import { PASSKEY_OUTCOMES, readPasskeyAnswer } from "../api/passkeys";
import {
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

interface Stand {
  secure?: boolean;
  withPublicKeyCredential?: boolean;
  /** `PublicKeyCredential.parseCreationOptionsFromJSON`, which older browsers lack. */
  parse?: (json: unknown) => unknown;
  create?: (options: { publicKey: unknown; signal: AbortSignal }) => unknown;
}

function browser(given: Stand = {}) {
  const requests: { publicKey: unknown; signal: AbortSignal }[] = [];
  const PublicKeyCredential = Object.assign(function PublicKeyCredential() {}, given.parse ? { parseCreationOptionsFromJSON: given.parse } : {});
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
      },
    },
    AbortController,
  };
  return { stand, requests };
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

describe("the page's functions", () => {
  test("three names, the ones nsh.json grants; any other is refused", () => {
    expect([...passkeyFunctions(browser().stand).keys()]).toEqual(["passkey.supported", "passkey.create", "passkey.cancel"]);
    expect(() => createHost().call("passkey.other")).toThrow();
    expect(() => createHost().call("toString")).toThrow();
  });

  test("the words the script answers are the words the app reads, and each reads as itself", () => {
    expect([...OUTCOMES].sort()).toEqual([...PASSKEY_OUTCOMES].sort());
    for (const word of OUTCOMES.filter((outcome) => outcome !== "created")) expect(readPasskeyAnswer({ outcome: word })).toEqual({ kind: word });
    expect(readPasskeyAnswer({ outcome: "created", credential: { id: "k" } })).toEqual({ kind: "created", credential: { id: "k" } });
    for (const junk of [null, {}, { outcome: "created" }, { outcome: "created", credential: [] }, { outcome: "teapot" }, "created"]) {
      expect(readPasskeyAnswer(junk)).toEqual({ kind: "failed" });
    }
  });

  test("the script that ships reads the page's own browser: here, the test's, which has none", () => {
    expect(createHost().call("passkey.supported")).toEqual({ supported: false });
  });
});
