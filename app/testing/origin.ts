// The server's origin in the app's tests.
//
// In a browser the app's requests are relative to the page. A headless test has no page, so a
// relative address is no address there ("Invalid URL"), and the tests give the client this origin.
// `.test` is a top-level name kept for tests (RFC 6761): no DNS answers it, so a request to it can
// never reach a real server. A headless run refuses every host an app does not declare, so the
// test entries in this folder have an nsh.json of their own (app/testing/nsh.json), which grants
// this host. The app that ships is built from app/nsh.json, which grants no host at all.

export const TEST_ORIGIN = "http://observatory.test";

/** The address the client asks for where setup stands, as the tests' network routes name it. */
export const SETUP_STATE_URL = `${TEST_ORIGIN}/api/v1/setup`;

/** The address that says whether the install is claimed. */
export const STATUS_URL = `${TEST_ORIGIN}/api/v1/status`;

/** The address that tries a setup code. */
export const CLAIM_URL = `${TEST_ORIGIN}/api/v1/setup/claim`;

/** The address that answers the options of a passkey for step 2's fields. */
export const ACCOUNT_OPTIONS_URL = `${TEST_ORIGIN}/api/v1/setup/account/options`;

/** The address that takes the new passkey and claims the install. */
export const ACCOUNT_URL = `${TEST_ORIGIN}/api/v1/setup/account`;

/** The addresses of the sign-in: its options, the passkey's answer, who is signed in, and the sign-out. */
export const SIGN_IN_OPTIONS_URL = `${TEST_ORIGIN}/api/v1/sign-in/options`;
export const SIGN_IN_URL = `${TEST_ORIGIN}/api/v1/sign-in`;
export const ME_URL = `${TEST_ORIGIN}/api/v1/me`;
export const SIGN_OUT_URL = `${TEST_ORIGIN}/api/v1/sign-out`;

/** The addresses of the reset: the check of the code, and the new passkey. */
export const RESET_OPTIONS_URL = `${TEST_ORIGIN}/api/v1/reset/options`;
export const RESET_URL = `${TEST_ORIGIN}/api/v1/reset`;
