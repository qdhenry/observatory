// A stand-in for the page host script (app/web/host.js), which never touches a real authenticator.
// It answers the same four names with the same words. The app's tests play it in both kinds of
// run, as NSH 0.7.2 gives a test app its page host in each:
//
// - In a browser (`nsh test app --target web`) each app gets the `web.host` of its own nsh.json:
//   app/testing/nsh.json names this file, so the page runs it.
// - Headless (`nsh test app`) every app gets the `web.host` of app/nsh.json, the script that ships,
//   which finds no browser there. So a headless test gives `open` this file's functions as
//   `host.handlers` (setup/AccountScreen.test.tsx), which take the place of the page host.
//
// What it does is written in the options it is given: the faked server of a test puts a script in
// the options' `challenge`, such as "make#2" or "cancelled#1". The word before `#` is the outcome.
//
// | Word     | Answer                                                                          |
// |----------|---------------------------------------------------------------------------------|
// | make     | `created` (`signed` for `passkey.get`), with a credential that names the challenge and how many calls came |
// | once     | `cancelled` the first time, then as `make`: a person who closed the prompt once  |
// | junk     | an answer of no known shape, which the app reads as a failure                    |
// | throw    | a thrown error, which the app reads as a failure                                 |
// | any word of app/web/host.js's outcomes | that outcome                                   |
//
// The credential it makes is `{"id":"fake-<n>","type":"public-key","challenge":"<challenge>","call":<n>}`:
// the faked server reads the challenge back, to see which options the passkey was made with, and
// `call` says how many passkeys were asked of this page. `passkey.get` answers the same credential
// under the word `signed`, and counts its calls together with those of `passkey.create`.
//
// It answers at once. A prompt held open cannot be played here: a step of nsh/test waits until the
// app is quiet, which it is not while a call of the page is unanswered. The headless tests that
// need one wrap these functions with an answer the test gives itself.

function wordOf(options) {
  const challenge = typeof options?.challenge === "string" ? options.challenge : "";
  return { challenge, word: challenge.split("#")[0] };
}

/** The stand-in's four functions, by name, with a state of their own. */
export function fakeFunctions() {
  let calls = 0;

  /** One request of the page: `done` is the word of its success, `created` or `signed`. */
  const answer = (done) => (args) => {
    calls += 1;
    const { challenge, word } = wordOf(args?.options);
    const made = { outcome: done, credential: { id: `fake-${calls}`, type: "public-key", challenge, call: calls } };
    switch (word) {
      case "once":
        return calls === 1 ? { outcome: "cancelled" } : made;
      case "make":
        return made;
      case "junk":
        return { made: true };
      case "throw":
        throw new Error("the stand-in was told to throw");
      default:
        return { outcome: word };
    }
  };

  return {
    "passkey.supported": () => ({ supported: true }),
    "passkey.create": answer("created"),
    "passkey.get": answer("signed"),
    // Every passkey is answered at once, so none is under way to stop.
    "passkey.cancel": () => ({ cancelled: false }),
  };
}

export function createHost() {
  const functions = fakeFunctions();
  return {
    call(name, args) {
      if (!Object.hasOwn(functions, name)) throw new Error(`no host function ${name}`);
      return functions[name](args);
    },
  };
}
