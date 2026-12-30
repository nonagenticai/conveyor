// The thin browser bridge (F-UI6, plan §7.1 `bevy/platform`).
//
// Mechanism only: fetch, an SSE chunk pump, WebCrypto, storage and history. Every rule — which
// header goes where, what is cached, which route names which room — lives in Rust
// (`crates/walk-game/src/platform/`), where the native tests can hold it. This file has no
// knowledge of the action contract and never decides anything.
//
// Every async call resolves a JSON string. It never rejects: a rejection across the
// wasm-bindgen boundary loses the message, and the Rust side already has a problem type for
// "the bridge could not do it". The envelope is `{ok: true, value}` or `{ok: false, error}`.

const ok = (value) => JSON.stringify({ ok: true, value });
const fail = (error) => JSON.stringify({ ok: false, error: String(error) });

/** Reads `/config.json` (the server names the origin's public client, ADR 0024). */
export async function loadConfig() {
  try {
    const response = await fetch("/config.json", {
      cache: "no-store",
      credentials: "same-origin",
      headers: { accept: "application/json" },
    });
    if (!response.ok) throw new Error(`config.json answered ${response.status}`);
    const raw = await response.json();
    return ok({
      issuer: typeof raw.issuer === "string" ? raw.issuer : "",
      clientId: typeof raw.client_id === "string" ? raw.client_id : "",
      devAuth: raw.dev_auth === true,
    });
  } catch (error) {
    return fail(error);
  }
}

/**
 * One request. `spec` is `{method, path, headers, body}`; `body` is already serialised.
 * Resolves `{status, headers, body}` with the body as text — the Rust side owns the mapping.
 */
export async function request(specJson) {
  try {
    const spec = JSON.parse(specJson);
    const init = {
      method: spec.method ?? "GET",
      headers: spec.headers ?? {},
      credentials: "same-origin",
      cache: "no-store",
    };
    if (typeof spec.body === "string") init.body = spec.body;
    const response = await fetch(spec.path, init);
    const body = await response.text();
    const headers = {};
    response.headers.forEach((value, key) => {
      headers[key] = value;
    });
    return ok({ status: response.status, headers, body });
  } catch (error) {
    return fail(error);
  }
}

/**
 * Fetch one artefact with the session headers and hand it to the browser as a file download.
 * `spec` is `{path, headers, name}`; the headers carry the bearer and the active tenant, so the
 * bytes are read through the credential exactly as an action read is (a bare `src` or `<a href>`
 * would carry only a cookie and 401 in the deployed app). Resolves `{status, saved}` on success
 * and `{status, body, saved: false}` on a refusal, so the Rust side can show it verbatim.
 */
export async function download(specJson) {
  try {
    const spec = JSON.parse(specJson);
    const response = await fetch(spec.path, {
      headers: spec.headers ?? {},
      credentials: "same-origin",
      cache: "no-store",
    });
    if (!response.ok) {
      const body = await response.text();
      return ok({ status: response.status, body, saved: false });
    }
    const blob = await response.blob();
    const url = URL.createObjectURL(blob);
    const anchor = document.createElement("a");
    anchor.href = url;
    anchor.download = spec.name || "artefact";
    document.body.appendChild(anchor);
    anchor.click();
    anchor.remove();
    // Revoking immediately can cancel the save in some browsers; one turn later is enough.
    setTimeout(() => URL.revokeObjectURL(url), 1000);
    return ok({ status: response.status, saved: true });
  } catch (error) {
    return fail(error);
  }
}

// Open streams, keyed by the id `sse` returns. `sseClose` aborts one.
let nextStream = 1;
const streams = new Map();

/**
 * `GET` an SSE stream and hand each decoded chunk to `onMessage` as `{"chunk": "…"}`, or the
 * failure as `{"error": "…", "status": <http status | 0>}`. Frame parsing is the Rust side's
 * (`platform::sse`): this function only moves bytes, exactly as the response delivered them.
 *
 * Returns the stream id synchronously; `sseClose(id)` aborts it.
 */
export function sse(specJson, onMessage) {
  const spec = JSON.parse(specJson);
  const id = nextStream++;
  const controller = new AbortController();
  streams.set(id, controller);
  void (async () => {
    try {
      const response = await fetch(spec.path, {
        headers: { accept: "text/event-stream", ...(spec.headers ?? {}) },
        credentials: "same-origin",
        cache: "no-store",
        signal: controller.signal,
      });
      if (!response.ok || !response.body) {
        // The Rust side needs the HTTP status: a 401 triggers the single-flight refresh and
        // one reconnect with the Last-Event-ID cursor (#4430).
        if (!controller.signal.aborted) {
          onMessage(JSON.stringify({ error: `events answered ${response.status}`, status: response.status }));
        }
        return;
      }
      const reader = response.body.getReader();
      const decoder = new TextDecoder();
      while (true) {
        const { value, done } = await reader.read();
        if (done) break;
        onMessage(JSON.stringify({ chunk: decoder.decode(value, { stream: true }) }));
      }
      if (!controller.signal.aborted) onMessage(JSON.stringify({ error: "the stream ended", status: 0 }));
    } catch (error) {
      if (!controller.signal.aborted) onMessage(JSON.stringify({ error: String(error), status: 0 }));
    } finally {
      streams.delete(id);
    }
  })();
  return id;
}

/** Aborts an open stream (a no-op for an unknown or already-closed id). */
export function sseClose(id) {
  const controller = streams.get(id);
  if (controller !== undefined) {
    controller.abort();
    streams.delete(id);
  }
}

/** A base64url random string of `bytes` bytes (the PKCE verifier and state). */
export function randomString(bytes) {
  const buffer = new Uint8Array(bytes);
  crypto.getRandomValues(buffer);
  let binary = "";
  for (const byte of buffer) binary += String.fromCharCode(byte);
  return btoa(binary).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}

/** SHA-256 of `text`, base64url (the PKCE S256 challenge). */
export async function sha256Base64Url(text) {
  const digest = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text));
  const bytes = new Uint8Array(digest);
  let binary = "";
  for (const byte of bytes) binary += String.fromCharCode(byte);
  return btoa(binary).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}

/** The value under `key` in sessionStorage, or "" (storage can throw in a private window). */
export function sessionGet(key) {
  try {
    return sessionStorage.getItem(key) ?? "";
  } catch {
    return "";
  }
}

/** Stores `value` under `key` in sessionStorage (best effort). */
export function sessionSet(key, value) {
  try {
    sessionStorage.setItem(key, value);
  } catch {
    // A blocked storage is a degraded session, never a crash.
  }
}

/** Removes `key` from sessionStorage (best effort). */
export function sessionRemove(key) {
  try {
    sessionStorage.removeItem(key);
  } catch {
    // As above.
  }
}

/** The value under `key` in localStorage, or "" (prefs only; never a credential). */
export function storageGet(key) {
  try {
    return localStorage.getItem(key) ?? "";
  } catch {
    return "";
  }
}

/** Stores `value` under `key` in localStorage (best effort). */
export function storageSet(key, value) {
  try {
    localStorage.setItem(key, value);
  } catch {
    // As above.
  }
}

/** Whether a cookie of this name is present (the dev session's cookie is not HttpOnly). */
export function hasCookie(name) {
  try {
    return document.cookie.split("; ").some((part) => part.startsWith(`${name}=`));
  } catch {
    return false;
  }
}

/** The current fragment, `""` when the URL has none. */
export function currentHash() {
  return window.location.hash ?? "";
}

/** The page origin (`https://game.nonagentic.ai`, `http://127.0.0.1:8977`). */
export function currentOrigin() {
  return window.location.origin;
}

/** Pushes a fragment onto the session history (no navigation, no reload). */
export function pushHash(hash) {
  if ((window.location.hash ?? "") === hash) return;
  history.pushState(null, "", hash);
}

/** Replaces the current history entry's fragment (the boot state, never a new entry). */
export function replaceHash(hash) {
  if ((window.location.hash ?? "") === hash) return;
  history.replaceState(null, "", hash);
}

/** `callback(hash)` on every back/forward; returns nothing (the page lives as long as the app). */
export function onPopState(callback) {
  const handler = () => callback(window.location.hash ?? "");
  window.addEventListener("popstate", handler);
  window.addEventListener("hashchange", handler);
}

/** A full navigation (the sign-in redirect, the sign-out reset). */
export function assign(url) {
  window.location.assign(url);
}

/**
 * The PKCE callback in the query string, if any: `{present, code, state, error}`. The one-time
 * code is stripped from the address bar before the exchange (`history.replaceState`), so it
 * never survives in the URL — and it is never written anywhere else.
 */
export function takeCallback() {
  const url = new URL(window.location.href);
  const params = url.searchParams;
  if (!params.has("code") && !params.has("error")) {
    return JSON.stringify({ present: false, code: "", state: "", error: "" });
  }
  const out = {
    present: true,
    code: params.get("code") ?? "",
    state: params.get("state") ?? "",
    error: params.get("error") ?? "",
  };
  params.delete("code");
  params.delete("state");
  params.delete("error");
  const query = params.toString();
  history.replaceState(null, "", `${url.pathname}${query ? `?${query}` : ""}${url.hash}`);
  return JSON.stringify(out);
}
