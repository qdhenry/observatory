// A test entry that sends one request through the client and shows the outcome as JSON, so the
// client's tests read each outcome exactly. Nothing in App.tsx imports it.
//
// "Send GET" asks for /probe and "Send POST" posts { "hello": "server" } to /probe: an answer is
// `ok` when its JSON is { "ok": true }. "Send GET, no body" asks for /probe and takes an answer
// with no body. "Ask status" and "Send code" make the two calls of setup's first step (api/claim.ts):
// whether the install is claimed, and the try of the setup code "k7qm 4xpa", as a person might type
// it. "Cancel" aborts the request under way. The time limit is the client's default, so a test moves
// a manual clock past it.

import { mount, signal, Text, View } from "nsh";
import { Button } from "nsh/base";
import { claim, getStatus } from "../api/claim";
import { createClient, isObject, readNoBody, type Outcome, type Reader } from "../api/client";
import { TEST_ORIGIN } from "./origin";

const readOk: Reader<{ ok: true }> = (json) => (isObject(json) && json.ok === true ? { ok: true } : null);

function ClientProbe() {
  const client = createClient({ origin: TEST_ORIGIN });
  const outcome = signal<Outcome<unknown> | null>(null);
  let controller = new AbortController();
  const show = (pending: Promise<Outcome<unknown>>) => {
    outcome.set(null);
    void pending.then((given) => outcome.set(given));
  };
  const fresh = () => {
    controller = new AbortController();
    return { signal: controller.signal };
  };
  return (
    <View class="gap-2 p-4">
      <Button onPress={() => show(client.get("/probe", readOk, fresh()))}>
        <Text>Send GET</Text>
      </Button>
      <Button onPress={() => show(client.post("/probe", { hello: "server" }, readOk, fresh()))}>
        <Text>Send POST</Text>
      </Button>
      <Button onPress={() => show(client.get("/probe", readNoBody, fresh()))}>
        <Text>Send GET, no body</Text>
      </Button>
      <Button onPress={() => show(getStatus(client, fresh()))}>
        <Text>Ask status</Text>
      </Button>
      <Button onPress={() => show(claim(client, "k7qm 4xpa", fresh()))}>
        <Text>Send code</Text>
      </Button>
      <Button onPress={() => controller.abort()}>
        <Text>Cancel</Text>
      </Button>
      <Text testID="outcome">{outcome() === null ? "waiting" : JSON.stringify(outcome())}</Text>
    </View>
  );
}

mount(ClientProbe);
