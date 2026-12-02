// The types of host.js, the page host script, for `nsh check` and the tests that import it. The
// page runs host.js itself, which is plain JavaScript because it is copied into the site as it is.

/** The words `passkey.create` and `passkey.get` answer with. */
export declare const OUTCOMES: readonly string[];

/** The page's `globalThis`, as far as host.js reads it; a test gives a stand-in. */
export interface Browser {
  readonly isSecureContext?: boolean;
  readonly PublicKeyCredential?: unknown;
  readonly navigator?: {
    readonly credentials?: {
      readonly create?: (options: unknown) => Promise<unknown>;
      readonly get?: (options: unknown) => Promise<unknown>;
    };
  };
  readonly AbortController: new () => AbortController;
}

export declare function toBase64url(bytes: ArrayBuffer | ArrayBufferView): string;
export declare function fromBase64url(text: string): ArrayBuffer;
export declare function canMakePasskeys(browser: Browser): boolean;
export declare function canGetPasskeys(browser: Browser): boolean;
export declare function creationOptions(browser: Browser, json: unknown): Record<string, unknown>;
export declare function requestOptions(browser: Browser, json: unknown): Record<string, unknown>;
export declare function credentialJSON(credential: unknown): Record<string, unknown>;
export declare function assertionJSON(credential: unknown): Record<string, unknown>;
export declare function outcomeOf(error: unknown): string;
export declare function passkeyFunctions(browser: Browser): Map<string, (args?: unknown) => unknown>;
export declare function createHost(): { call(name: string, args?: unknown): unknown };
