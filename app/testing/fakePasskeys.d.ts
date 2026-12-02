// The types of fakePasskeys.js, the stand-in for the page host script, for the tests that import it.

export declare function fakeFunctions(): Record<"passkey.supported" | "passkey.create" | "passkey.get" | "passkey.cancel", (args?: unknown) => unknown>;
export declare function createHost(): { call(name: string, args?: unknown): unknown };
