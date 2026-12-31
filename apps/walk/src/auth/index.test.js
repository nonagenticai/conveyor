import assert from "node:assert/strict";
import test from "node:test";

import { Auth } from "./index.js";

const config = {
  issuer: "https://auth.example.test/realms/conveyor",
  clientId: "conveyor-game",
  devAuth: false,
};

/** Stub the browser globals `Auth.boot` reads; `fetch` answers 401 unless overridden. */
function browser(url) {
  const store = new Map();
  const assigned = [];
  const location = new URL(url);
  const previous = {
    window: globalThis.window,
    sessionStorage: globalThis.sessionStorage,
    fetch: globalThis.fetch,
  };
  globalThis.sessionStorage = {
    getItem: (key) => (store.has(key) ? store.get(key) : null),
    setItem: (key, value) => {
      store.set(key, String(value));
    },
    removeItem: (key) => {
      store.delete(key);
    },
  };
  globalThis.window = {
    location: {
      href: location.href,
      origin: location.origin,
      pathname: location.pathname,
      search: location.search,
      assign: (target) => assigned.push(String(target)),
    },
  };
  globalThis.fetch = async () => ({ status: 401, ok: false });
  return {
    store,
    assigned,
    restore() {
      globalThis.window = previous.window;
      globalThis.sessionStorage = previous.sessionStorage;
      globalThis.fetch = previous.fetch;
    },
  };
}

// @verify=WH.5
test("the_signin_param_starts_the_auth_code_round_trip", async () => {
  const stub = browser("https://walk.example.test/portfolio?board=7&signin=1");
  try {
    const auth = new Auth(config);
    const me = await auth.boot();
    assert.equal(me, null);
    assert.equal(stub.assigned.length, 1, "boot starts exactly one sign-in redirect");
    const authorize = new URL(stub.assigned[0]);
    assert.equal(authorize.origin, "https://auth.example.test");
    assert.equal(authorize.pathname, "/realms/conveyor/protocol/openid-connect/auth");
    assert.equal(authorize.searchParams.get("client_id"), "conveyor-game");
    assert.equal(authorize.searchParams.get("redirect_uri"), "https://walk.example.test/");
    assert.equal(authorize.searchParams.get("response_type"), "code");
    assert.equal(authorize.searchParams.get("code_challenge_method"), "S256");
    assert.equal(stub.store.get("conveyor.walk.return"), "/portfolio?board=7");
    assert.ok(stub.store.get("conveyor.walk.pkce.verifier"));
    assert.ok(stub.store.get("conveyor.walk.pkce.state"));
    assert.equal(
      authorize.searchParams.get("state"),
      stub.store.get("conveyor.walk.pkce.state"),
    );
  } finally {
    stub.restore();
  }
});

test("boot without signin does not start a redirect", async () => {
  const stub = browser("https://walk.example.test/portfolio");
  try {
    const auth = new Auth(config);
    assert.equal(await auth.boot(), null);
    assert.equal(stub.assigned.length, 0);
  } finally {
    stub.restore();
  }
});

test("a signed-in boot ignores signin=1", async () => {
  const stub = browser("https://walk.example.test/portfolio?signin=1");
  try {
    const tenant = { tenant_id: "t1", slug: "t", name: "T", role: "member" };
    globalThis.fetch = async () => ({
      status: 200,
      ok: true,
      json: async () => ({
        principal: { id: 1, subject: "s", display_name: "D" },
        active_tenant: tenant,
        memberships: [tenant],
      }),
    });
    const auth = new Auth(config);
    const me = await auth.boot();
    assert.ok(me);
    assert.equal(stub.assigned.length, 0);
  } finally {
    stub.restore();
  }
});


// @verify=walklogin.2 — the non-secret session marker re-authenticates silently on a full load.
test("a session marker re-authenticates silently on a full load without storing a token", async () => {
  const stub = browser("https://walk.example.test/issues?filter=open");
  try {
    stub.store.set("conveyor.walk.session", "1");
    const auth = new Auth(config);
    const me = await auth.boot();
    assert.equal(me, null);
    assert.equal(auth.redirecting, true);
    assert.equal(stub.assigned.length, 1, "boot starts one silent sign-in redirect");
    const authorize = new URL(stub.assigned[0]);
    assert.equal(authorize.origin, "https://auth.example.test");
    assert.equal(authorize.searchParams.get("redirect_uri"), "https://walk.example.test/");
    assert.equal(stub.store.get("conveyor.walk.return"), "/issues?filter=open");
    for (const [key, value] of stub.store) {
      assert.doesNotMatch(String(value), /access_token|Bearer/i, `${key} must not hold a token`);
    }
  } finally {
    stub.restore();
  }
});

test("no session marker and no signin param leaves the page signed out without a redirect", async () => {
  const stub = browser("https://walk.example.test/issues");
  try {
    const auth = new Auth(config);
    assert.equal(await auth.boot(), null);
    assert.equal(auth.redirecting, false);
    assert.equal(stub.assigned.length, 0);
  } finally {
    stub.restore();
  }
});
