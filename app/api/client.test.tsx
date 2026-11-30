// The API client: through a probe app on the faked network (app/testing/ClientProbe.tsx), and
// with a `fetch` the test plays, for what a faked route cannot do (a body that breaks off).

import { describe, expect, open, test } from "nsh/test";
import { TEST_ORIGIN } from "../testing/origin";
import { HEADLESS_ONLY, openHeadless } from "../testing/headless";
import { createClient, DEFAULT_MAX_BODY_BYTES, readErrorBody, readNoBody, type Reader } from "./client";

const URL = `${TEST_ORIGIN}/probe`;
const ID = "0b9f6c1e-5d0a-4f43-9d0c-2f3f6f0d7c11";

type Button = "Send GET" | "Send POST" | "Send GET, no body";

async function send(route: unknown, button: Button = "Send GET", options: { clock?: object; modules?: typeof HEADLESS_ONLY } = {}) {
  const method = button === "Send POST" ? "POST" : "GET";
  const app = await open("../testing/ClientProbe.tsx", {
    clock: options.clock,
    modules: options.modules,
    network: { [`${method} ${URL}`]: route } as never,
  });
  await app.press(`text:${button}`);
  return app;
}

async function outcomeOf(app: Awaited<ReturnType<typeof send>>) {
  await app.waitUntil(() => app.texts().some((text) => text.startsWith("{")));
  return JSON.parse(app.texts().find((text) => text.startsWith("{"))!);
}

describe("an answer", () => {
  test("a 2xx answer of the expected shape is ok, with its status and request id", async () => {
    const app = await send({ body: { ok: true }, headers: { "x-request-id": ID } });
    expect(await outcomeOf(app)).toEqual({ kind: "ok", value: { ok: true }, status: 200, requestId: ID });
  });

  test("a success with no body is ok for a reader that takes none, and unreadable for one that wants a body", async () => {
    const empty = await send({ status: 204, headers: { "x-request-id": ID } }, "Send GET, no body");
    expect(await outcomeOf(empty)).toEqual({ kind: "ok", value: true, status: 204, requestId: ID });
    const wanted = await send({ status: 204, headers: { "x-request-id": ID } });
    expect(await outcomeOf(wanted)).toEqual({ kind: "unreadable", status: 204, requestId: ID });
    const notEmpty = await send({ body: { ok: true } }, "Send GET, no body");
    expect(await outcomeOf(notEmpty)).toMatchObject({ kind: "unreadable" });
  });

  test("the server's error body gives the code and the request id", async () => {
    const app = await send({ status: 404, body: { error: { code: "not_found", request_id: ID } }, headers: { "x-request-id": ID } });
    expect(await outcomeOf(app)).toEqual({ kind: "error", code: "not_found", status: 404, requestId: ID });
  });

  test("the body's request id wins over the header's, and the header's stands in for an empty one", async () => {
    const body = await send({ status: 503, body: { error: { code: "timeout", request_id: "from-body" } }, headers: { "x-request-id": "from-header" } });
    expect(await outcomeOf(body)).toMatchObject({ kind: "error", code: "timeout", requestId: "from-body" });
    const empty = await send({ status: 503, body: { error: { code: "timeout", request_id: "" } }, headers: { "x-request-id": "from-header" } });
    expect(await outcomeOf(empty)).toMatchObject({ kind: "error", requestId: "from-header" });
  });

  test("a code the app does not know is still an error, with its code as it came", async () => {
    const app = await send({ status: 409, body: { error: { code: "setup_code_used", request_id: ID } } });
    expect(await outcomeOf(app)).toEqual({ kind: "error", code: "setup_code_used", status: 409, requestId: ID });
  });
});

describe("an answer the app cannot read", () => {
  const cases: [string, unknown, number, string | null][] = [
    ["a 2xx answer that is not JSON", { body: "ok", headers: { "x-request-id": ID } }, 200, ID],
    ["a 2xx answer of another shape", { body: { ok: "yes" } }, 200, null],
    ["an empty error answer, as the HTTP library gives a request it cannot read", { status: 431 }, 431, null],
    ["an HTML page from something in front of the server", { status: 502, body: "<html>Bad gateway</html>", headers: { "content-type": "text/html" } }, 502, null],
    ["JSON that is not the error body", { status: 400, body: { error: "bad" }, headers: { "x-request-id": ID } }, 400, ID],
    ["an error body without a code", { status: 500, body: { error: { request_id: ID } } }, 500, null],
    ["a body larger than the client reads", { body: { ok: true, padding: "x".repeat(DEFAULT_MAX_BODY_BYTES) }, headers: { "x-request-id": ID } }, 200, ID],
  ];
  for (const [name, route, status, requestId] of cases) {
    test(`${name} is unreadable, with its status and the header's request id`, async () => {
      expect(await outcomeOf(await send(route))).toEqual({ kind: "unreadable", status, requestId });
    });
  }
});

describe("no answer", () => {
  test("a request that gets no answer at all is unreachable", async () => {
    expect(await outcomeOf(await send({ error: "offline" }))).toEqual({ kind: "unreachable" });
  });

  test("no answer within 35 seconds is a timeout", async () => {
    const slow = await send({ body: { ok: true }, delay: 120_000 }, "Send GET", { clock: {} });
    await slow.clock!.runFor(34_900);
    expect(slow.texts()).toContain("waiting");
    await slow.clock!.runFor(200);
    expect(await outcomeOf(slow)).toEqual({ kind: "timeout" });
  });

  test("the server's own timeout answer, after its 30 seconds, still arrives within the client's limit", async () => {
    const app = await openHeadless(
      open("../testing/ClientProbe.tsx", {
        clock: {},
        modules: HEADLESS_ONLY,
        network: { [`GET ${URL}`]: { status: 503, body: { error: { code: "timeout", request_id: ID } }, delay: 30_000 } } as never,
      }),
      "a route's delay follows the manual clock only headless; with --target it takes 30 real seconds",
    );
    if (app === null) return;
    await app.press("text:Send GET");
    await app.clock!.runFor(30_100);
    expect(await outcomeOf(app)).toMatchObject({ kind: "error", code: "timeout" });
  });

  test("a request the caller gives up is cancelled, not a problem", async () => {
    const app = await send({ body: { ok: true }, delay: 800 });
    await app.press("text:Cancel");
    expect(await outcomeOf(app)).toEqual({ kind: "cancelled" });
  });
});

describe("the request", () => {
  test("a GET asks for JSON", async () => {
    const app = await send({ body: { ok: true } });
    await outcomeOf(app);
    const [request] = app.requests();
    expect(request).toMatchObject({ method: "GET", url: URL });
    expect(request.headers.accept).toBe("application/json");
  });

  test("a POST sends its body as JSON", async () => {
    const app = await send((request: { body?: string }) => ({ body: { ok: JSON.parse(request.body!).hello === "server" } }), "Send POST");
    expect(await outcomeOf(app)).toMatchObject({ kind: "ok" });
    const [request] = app.requests();
    expect(request).toMatchObject({ method: "POST", url: URL, body: '{"hello":"server"}' });
    expect(request.headers["content-type"]).toBe("application/json");
    expect(request.headers.accept).toBe("application/json");
  });
});

// What a faked route cannot play: the answer's headers arrive, and then its body fails. Here the
// test gives the client a `fetch` of its own, which answers with a body it controls.

const readOk: Reader<{ ok: true }> = (json) => ((json as { ok?: unknown })?.ok === true ? { ok: true } : null);

/**
 * A `fetch` whose answer's headers arrive at once, with a body that `source` fills. As a real
 * `fetch` does, an abort of the request ends the body with an AbortError. `stopped()` says whether
 * the client stopped reading the body.
 */
function answering(source: UnderlyingDefaultSource<Uint8Array>, status = 200) {
  let stopped = false;
  const fake: typeof fetch = async (_input, init) => {
    let feed: ReadableStreamDefaultController<Uint8Array> | undefined;
    const body = new ReadableStream<Uint8Array>({
      start: (controller) => {
        feed = controller;
        return source.start?.(controller);
      },
      pull: source.pull,
      cancel: () => {
        stopped = true;
      },
    });
    init?.signal?.addEventListener("abort", () => {
      try {
        feed?.error(new DOMException("The operation was aborted.", "AbortError"));
      } catch {
        // The body has ended already.
      }
    });
    return new Response(body, { status, headers: { "x-request-id": ID } });
  };
  return { fetch: fake, stopped: () => stopped };
}

const bytes = (text: string) => new TextEncoder().encode(text);

describe("a body that fails after its headers", () => {
  test("a body that breaks off is unreadable, with the status and the request id that came", async () => {
    const network = answering({
      start(controller) {
        controller.enqueue(bytes('{"ok":'));
        controller.error(new TypeError("Network request failed: connection reset"));
      },
    });
    const client = createClient({ origin: TEST_ORIGIN, fetch: network.fetch });
    expect(await client.get("/probe", readOk)).toEqual({ kind: "unreadable", status: 200, requestId: ID });
  });

  test("a body that comes too slowly is unreadable at the time limit, with the status and the request id", async () => {
    const network = answering({
      start(controller) {
        controller.enqueue(bytes('{"ok":'));
      },
    });
    const client = createClient({ origin: TEST_ORIGIN, fetch: network.fetch, timeoutMs: 50 });
    expect(await client.get("/probe", readOk)).toEqual({ kind: "unreadable", status: 200, requestId: ID });
  });

  test("a body that is not UTF-8 is unreadable", async () => {
    const network = answering({
      start(controller) {
        controller.enqueue(new Uint8Array([0x7b, 0xff, 0x7d]));
        controller.close();
      },
    });
    const client = createClient({ origin: TEST_ORIGIN, fetch: network.fetch });
    expect(await client.get("/probe", readOk)).toEqual({ kind: "unreadable", status: 200, requestId: ID });
  });

  test("a body that grows past the limit is unreadable, even when no length was given, and is not read on", async () => {
    // It never ends: only the limit stops it.
    const network = answering({
      pull(controller) {
        controller.enqueue(new Uint8Array(1024).fill(0x20));
      },
    });
    const client = createClient({ origin: TEST_ORIGIN, fetch: network.fetch, maxBodyBytes: 2048 });
    expect(await client.get("/probe", readOk)).toEqual({ kind: "unreadable", status: 200, requestId: ID });
    expect(network.stopped()).toBe(true);
  });

  test("a caller who gives up while the body comes gets cancelled", async () => {
    const network = answering({
      start(controller) {
        controller.enqueue(bytes('{"ok":'));
      },
    });
    const controller = new AbortController();
    const client = createClient({ origin: TEST_ORIGIN, fetch: network.fetch });
    const pending = client.get("/probe", readOk, { signal: controller.signal });
    setTimeout(() => controller.abort(), 20);
    expect(await pending).toEqual({ kind: "cancelled" });
  });

  test("a reader that throws makes the answer unreadable, not unreachable", async () => {
    const network = answering({
      start(controller) {
        controller.enqueue(bytes('{"ok":true}'));
        controller.close();
      },
    });
    const throwing: Reader<never> = () => {
      throw new Error("the reader broke");
    };
    const client = createClient({ origin: TEST_ORIGIN, fetch: network.fetch });
    expect(await client.get("/probe", throwing)).toEqual({ kind: "unreadable", status: 200, requestId: ID });
  });
});

describe("readers", () => {
  test("the error body's reader reads the fields the generated types name, and nothing else counts", () => {
    expect(readErrorBody({ error: { code: "not_found", request_id: ID } })).toEqual({ code: "not_found", requestId: ID });
    expect(readErrorBody({ error: { code: "not_found", requestId: ID } })).toBeNull();
    expect(readErrorBody({ fault: { code: "not_found", request_id: ID } })).toBeNull();
    expect(readErrorBody(undefined)).toBeNull();
  });

  test("the reader of no body takes only an empty body", () => {
    expect(readNoBody(undefined)).toBe(true);
    expect(readNoBody(null)).toBeNull();
    expect(readNoBody({})).toBeNull();
  });
});
