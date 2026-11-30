// For a test that states a fact of a headless run only (`nsh test app`, as the gate runs it).
//
// Such a test opens its app with `modules: HEADLESS_ONLY`. Only headless runs take stand-ins for
// native modules: with `--target` (`nsh test app --target web`, in a browser) `open` refuses a
// `modules` that names one, with ERR_NSH_TEST_UNSUPPORTED (an empty `modules` it takes, so the
// option names one). The stand-in is for `appInfo` of `nsh`, which the app never calls, so it
// changes nothing in a headless run. The test then says it is skipped there, and why, and ends.
//
// nsh/test cannot skip a test while it runs, and a test file cannot learn the target before its
// tests are declared (an `open` outside a test always runs headless), so the test is reported as
// passed, with the line that says why it skipped.

import type { App } from "nsh/test";

export const HEADLESS_ONLY = {
  nsh: { appInfo: { id: "com.example.observatory.tests", name: "Observatory tests", version: "1.0.0", build: 1, development: true } },
};

export async function openHeadless(opening: Promise<App>, reason: string): Promise<App | null> {
  try {
    return await opening;
  } catch (error) {
    if ((error as { code?: string }).code !== "ERR_NSH_TEST_UNSUPPORTED") throw error;
    console.log(`skipped with --target: ${reason}`);
    return null;
  }
}
