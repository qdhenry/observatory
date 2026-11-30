// The one module that calls the Observatory server.
//
// Every request goes through `createClient`. A request never throws: it gives an `Outcome`, one
// of six kinds, so that each screen shows each case and none is forgotten.
//
// | Kind          | When                                                                        |
// |---------------|-----------------------------------------------------------------------------|
// | `ok`          | A 2xx answer whose body the reader takes                                     |
// | `error`       | An answer with the server's error body: its code and its request id          |
// | `unreadable`  | Any other answer, or one whose body breaks off, comes too slowly or is too   |
// |               | large: with the status and the request id of the headers that did arrive     |
// | `unreachable` | No answer at all: no network, the server is down, the request refused       |
// | `timeout`     | No answer within the time limit                                              |
// | `cancelled`   | The caller gave up (a screen that went away); show nothing                   |
//
// The server's error body is `{"error":{"code":"not_found","request_id":"…"}}`. Its reader below
// reaches each field through the generated types (app/api/generated/ErrorBody.ts and
// ErrorDetail.ts), so a field that the Rust type renames fails `nsh check`. The request id is also
// in the `x-request-id` header of every answer, including answers without the body.
//
// Where the server is: in the browser the app talks to the origin that served the page, so the
// origin is "" and the paths stay relative. Cookies then go with every request, because the browser
// sends them to the page's own origin. Headless tests have no page, so they give a full origin.

import type { ErrorBody } from "./generated/ErrorBody";
import type { ErrorDetail } from "./generated/ErrorDetail";

/** A path of the server, from its root: `/api/v1/setup`. */
export type Path = `/${string}`;

/**
 * Reads the JSON of a 2xx answer: the value, or `null` when the shape is wrong. An answer with no
 * body gives `undefined`. A reader that throws counts as a wrong shape.
 */
export type Reader<T> = (json: unknown) => T | null;

/** The reader of a success that has no body, such as 204: `true` when the body is empty. */
export const readNoBody: Reader<true> = (json) => (json === undefined ? true : null);

export type Outcome<T> =
  | { readonly kind: "ok"; readonly value: T; readonly status: number; readonly requestId: string | null }
  | { readonly kind: "error"; readonly code: string; readonly status: number; readonly requestId: string | null }
  | { readonly kind: "unreadable"; readonly status: number; readonly requestId: string | null }
  | { readonly kind: "unreachable" }
  | { readonly kind: "timeout" }
  | { readonly kind: "cancelled" };

/** An outcome that a screen shows as a problem: every kind but `ok` and `cancelled`. */
export type Problem = Exclude<Outcome<unknown>, { kind: "ok" } | { kind: "cancelled" }>;

export interface Client {
  get<T>(path: Path, read: Reader<T>, options?: RequestOptions): Promise<Outcome<T>>;
  post<T>(path: Path, body: unknown, read: Reader<T>, options?: RequestOptions): Promise<Outcome<T>>;
}

export interface RequestOptions {
  /** Aborts the request. The outcome is then `cancelled`. */
  readonly signal?: AbortSignal;
}

export interface ClientOptions {
  /** The server's origin, such as `https://observatory.example`; "" for the page's own. */
  readonly origin: string;
  /**
   * How long to wait for the whole answer, in milliseconds. The server stops a request after 30
   * seconds and answers with the code `timeout` (wiki/decisions/server-skeleton-choices.md,
   * choice 7), so the default waits a little longer: that answer arrives, and only a server that
   * does not answer at all gives the outcome `timeout`.
   */
  readonly timeoutMs?: number;
  /** The most bytes of a body the client reads. The API's answers are far smaller. */
  readonly maxBodyBytes?: number;
  /** The `fetch` to send with: the global one, unless a test gives one that plays the network. */
  readonly fetch?: typeof fetch;
}

export const DEFAULT_TIMEOUT_MS = 35_000;
export const DEFAULT_MAX_BODY_BYTES = 64 * 1024;

/** The header that carries the request id on every answer of the server. */
export const REQUEST_ID_HEADER = "x-request-id";

export function createClient(options: ClientOptions): Client {
  const settings: Settings = {
    timeoutMs: options.timeoutMs ?? DEFAULT_TIMEOUT_MS,
    maxBodyBytes: options.maxBodyBytes ?? DEFAULT_MAX_BODY_BYTES,
    fetch: options.fetch ?? ((input, init) => fetch(input, init)),
  };
  const send = <T>(path: Path, init: RequestInit, read: Reader<T>, given?: RequestOptions) =>
    request(`${options.origin}${path}`, init, read, settings, given?.signal);
  return {
    get: (path, read, given) => send(path, { method: "GET" }, read, given),
    post: (path, body, read, given) =>
      send(path, { method: "POST", body: JSON.stringify(body), headers: { "content-type": "application/json" } }, read, given),
  };
}

interface Settings {
  readonly timeoutMs: number;
  readonly maxBodyBytes: number;
  readonly fetch: typeof fetch;
}

async function request<T>(
  url: string,
  init: RequestInit,
  read: Reader<T>,
  settings: Settings,
  given: AbortSignal | undefined,
): Promise<Outcome<T>> {
  if (given?.aborted) return { kind: "cancelled" };
  // One controller ends the request, for the caller and for the time limit, and the flag says which.
  const controller = new AbortController();
  let timedOut = false;
  const timer = setTimeout(() => {
    timedOut = true;
    controller.abort();
  }, settings.timeoutMs);
  const cancel = () => controller.abort();
  given?.addEventListener("abort", cancel);
  try {
    let response: Response;
    try {
      response = await settings.fetch(url, {
        ...init,
        headers: { accept: "application/json", ...(init.headers as Record<string, string> | undefined) },
        // The browser sends cookies to the page's own origin only. Saying so keeps it that way.
        credentials: "same-origin",
        signal: controller.signal,
      });
    } catch {
      // No answer: no network, a refused or failed connection, or the abort above.
      if (given?.aborted) return { kind: "cancelled" };
      return timedOut ? { kind: "timeout" } : { kind: "unreachable" };
    }
    // The headers have arrived. From here on, whatever goes wrong is an answer that cannot be
    // read, and it keeps the status and the request id that came.
    const status = response.status;
    const requestId = response.headers.get(REQUEST_ID_HEADER);
    const unreadable = { kind: "unreadable", status, requestId } as const;
    let text: string | null;
    try {
      text = await readText(response, settings.maxBodyBytes);
    } catch {
      return given?.aborted ? { kind: "cancelled" } : unreadable;
    }
    const json = text === null ? null : parseJson(text);
    if (json === null) return unreadable;
    if (response.ok) {
      const value = readSafely(read, json.value);
      return value === null ? unreadable : { kind: "ok", value, status, requestId };
    }
    const error = readErrorBody(json.value);
    if (error === null) return unreadable;
    return { kind: "error", code: error.code, status, requestId: error.requestId || requestId };
  } finally {
    clearTimeout(timer);
    given?.removeEventListener("abort", cancel);
  }
}

/**
 * The body as text, or `null` when it is larger than `limit` bytes or is not UTF-8. It throws
 * when the body breaks off or is aborted.
 */
async function readText(response: Response, limit: number): Promise<string | null> {
  const declared = Number(response.headers.get("content-length") ?? "");
  if (Number.isFinite(declared) && declared > limit) {
    await response.body?.cancel();
    return null;
  }
  if (response.body === null) return "";
  const reader = response.body.getReader();
  const chunks: Uint8Array[] = [];
  let size = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    size += value.byteLength;
    if (size > limit) {
      await reader.cancel();
      return null;
    }
    chunks.push(value);
  }
  const bytes = new Uint8Array(size);
  let at = 0;
  for (const chunk of chunks) {
    bytes.set(chunk, at);
    at += chunk.byteLength;
  }
  try {
    return new TextDecoder("utf-8", { fatal: true }).decode(bytes);
  } catch {
    return null;
  }
}

/** The JSON of a body: `undefined` for an empty body, `null` when it is not JSON. */
function parseJson(text: string): { value: unknown } | null {
  if (text.trim() === "") return { value: undefined };
  try {
    return { value: JSON.parse(text) as unknown };
  } catch {
    return null;
  }
}

function readSafely<T>(read: Reader<T>, json: unknown): T | null {
  try {
    return read(json);
  } catch {
    return null;
  }
}

/**
 * The fields of a generated type as JSON may hold them: each one there or not, of any type. A
 * reader takes its fields from this, so a field that the Rust type renames fails `nsh check`.
 */
export type Fields<T> = { readonly [K in keyof T]?: unknown };

/** The code and the request id of the server's error body, or `null` for any other JSON. */
export function readErrorBody(json: unknown): { code: string; requestId: string } | null {
  if (!isObject(json)) return null;
  const body: Fields<ErrorBody> = json;
  if (!isObject(body.error)) return null;
  const detail: Fields<ErrorDetail> = body.error;
  const { code, request_id: requestId } = detail;
  if (typeof code !== "string" || code === "" || typeof requestId !== "string") return null;
  return { code, requestId };
}

export function isObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}
