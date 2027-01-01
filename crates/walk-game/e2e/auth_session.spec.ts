import { expect, test, type Page } from "@playwright/test";
import { t } from "./timeouts";

// Issue #4430: the game renews an expired access token, resumes a session across a reload,
// switches and remembers a workspace, signs out of the identity provider, and renders a
// workspace-less platform admin honestly.
//
//   @verify=WALK.SESSION.1 the game renews an expired access token transparently
//   @verify=WALK.SESSION.2 a dead session stops polling and says so
//   @verify=WALK.SESSION.3 a page reload resumes the session
//   @verify=WALK.SIGN.OUT.1 signing out of the game ends the local and identity-provider session
//   @verify=WALK.TENANT.4 a multi-workspace player switches workspace from the signed-in game
//   @verify=WALK.TENANT.5 the chosen workspace survives a reload
//   @verify=WALK.TENANT.6 a stale or forged workspace is dropped
//   @verify=WALK.SUPER.1 the game shows a no-workspace state for a workspace-less platform admin
//
// Issue #4766: the session notice is visible where the player is — an expired session is
// announced on the open destination screen and in the panel, and is never shown to a guest or
// after an ordinary sign-out.
//
//   @verify=EXPIRY.1 an open screen says that the session has expired
//   @verify=EXPIRY.2 the panel says that the session has expired
//   @verify=EXPIRY.3 a guest does not see the expiry text
//   @verify=EXPIRY.4 signing out does not show the expiry text
//   @verify=EXPIRY.5 signing in again clears the expiry text
//
// The harness is tenant.spec.ts's: the game host serves the wasm page and every `/api` request
// is answered by this spec, with `/config.json` set to OIDC mode and the token endpoint at a
// stub issuer, so a stored refresh token drives boot resume and a 401 drives the single-flight
// refresh exactly as the deployed game does.

type Rect = [number, number, number, number];

type Membership = { tenantId: string; slug: string; name: string; role: string };

type Platform = {
  version: number;
  status: "booting" | "signed-out" | "tenant-required" | "signed-in" | "no-workspace" | "error";
  authMode: "dev" | "oidc" | "none";
  tokenInMemory: boolean;
  principal: { displayName: string; subject: string } | null;
  tenant: { id: string; slug: string } | null;
  memberships: { id: string; slug: string; name: string; role: string }[];
  manifestCount: number;
  listed: number;
  decisions: { id: string; title: string; version: number }[];
  selected: { id: string; title: string; version: number } | null;
  route: { hash: string; level: number | null; room: string | null };
  sse: { topic: string | null; frames: number; last: string; lastId: string; open: boolean };
  problem: { status: number; kind: string; text: string } | null;
  error: string | null;
  writes: number;
};

type Captured = {
  method: string;
  path: string;
  action: string | null;
  bearer: string | null;
  tenant: string | null;
  lastEventId: string | null;
  body: string | null;
};

type Answer = { status: number; body: unknown };

const ISSUER = "https://auth.example/realms/conveyor";
const CLIENT_ID = "conveyor-game";
const REFRESH_KEY = "conveyor.walk.oidc.refresh";
const TENANT_KEY = "conveyor.walk.tenant";

const NONAGENTIC: Membership = {
  tenantId: "11111111-1111-4111-8111-111111111111",
  slug: "nonagentic",
  name: "Nonagentic",
  role: "owner",
};
const DEMO: Membership = {
  tenantId: "22222222-2222-4222-8222-222222222222",
  slug: "demo",
  name: "Demo",
  role: "viewer",
};
const FORGED = "33333333-3333-4333-8333-333333333333";

function actionEntry(name: string) {
  return {
    name,
    version: 1,
    kind: "internal",
    spec_hash: "0000000000000000000000000000000000000000000000000000000000000000",
    scopes: ["actions:read"],
    idempotent: name !== "decisions.create",
    timeout_ms: 30000,
  };
}

function membershipView(row: Membership) {
  return {
    tenant_id: row.tenantId,
    slug: row.slug,
    name: row.name,
    role: row.role,
  };
}

function meBody(memberships: Membership[], active: Membership | null, superAdmin: boolean) {
  return {
    principal: {
      id: "u-1",
      subject: "sub-player",
      display_name: "Player One",
      email: null,
    },
    active_tenant: active === null ? null : membershipView(active),
    memberships: memberships.map(membershipView),
    is_super_admin: superAdmin,
  };
}

/** Answers `/api/me` the way the server does: an unpermitted header is 403, one membership resolves. */
function defaultMe(memberships: Membership[], superAdmin: boolean, header: string | undefined): Answer {
  const named = (header ?? "").trim();
  if (named.length > 0) {
    const active = memberships.find((row) => row.tenantId === named || row.slug === named) ?? null;
    if (active === null) {
      return {
        status: 403,
        body: {
          type: "active_tenant_not_permitted",
          status: 403,
          title: "Forbidden",
          detail: "the caller is not a member of the named tenant",
        },
      };
    }
    return { status: 200, body: meBody(memberships, active, superAdmin) };
  }
  const active = memberships.length === 1 ? memberships[0] : null;
  return { status: 200, body: meBody(memberships, active, superAdmin) };
}

type OidcOptions = {
  memberships?: Membership[];
  superAdmin?: boolean;
  manifest?: string[];
  token?: (call: number, form: URLSearchParams) => Answer;
  me?: (captured: Captured, call: number) => Answer;
  action?: (captured: Captured, call: number) => Promise<Answer | null> | Answer | null;
  events?: (captured: Captured, call: number) => Answer;
};

type Harness = {
  captured: Captured[];
  tokenCalls: { call: number; form: URLSearchParams }[];
  logoutUrls: string[];
  meCalls: Captured[];
  eventsCalls: Captured[];
};

/** Installs the OIDC config, the stub token/end-session endpoints and the `/api` doubles. */
async function installOidc(page: Page, options: OidcOptions = {}): Promise<Harness> {
  const memberships = options.memberships ?? [NONAGENTIC];
  const superAdmin = options.superAdmin ?? false;
  const manifest = options.manifest ?? ["decisions.list", "decisions.create", "decisions.update"];
  const captured: Captured[] = [];
  const tokenCalls: { call: number; form: URLSearchParams }[] = [];
  const logoutUrls: string[] = [];
  const meCalls: Captured[] = [];
  const eventsCalls: Captured[] = [];

  await page.route("**/config.json", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ issuer: ISSUER, client_id: CLIENT_ID, dev_auth: false }),
    }),
  );

  await page.route("https://auth.example/**", async (route) => {
    const url = new URL(route.request().url());
    if (url.pathname.endsWith("/protocol/openid-connect/token")) {
      const form = new URLSearchParams(route.request().postData() ?? "");
      tokenCalls.push({ call: tokenCalls.length + 1, form });
      const answer = options.token
        ? options.token(tokenCalls.length, form)
        : {
            status: 200,
            body: {
              access_token: `access-${tokenCalls.length}`,
              refresh_token: `refresh-${tokenCalls.length + 1}`,
              expires_in: 300,
            },
          };
      await route.fulfill({
        status: answer.status,
        contentType: answer.status === 200 ? "application/json" : "application/problem+json",
        headers: { "access-control-allow-origin": "*" },
        body: JSON.stringify(answer.body),
      });
      return;
    }
    if (url.pathname.endsWith("/protocol/openid-connect/logout")) {
      logoutUrls.push(route.request().url());
      await route.fulfill({
        status: 200,
        contentType: "text/html; charset=utf-8",
        body: "<!doctype html><title>signed out</title>",
      });
      return;
    }
    await route.fulfill({ status: 404, contentType: "text/plain", body: "unexpected auth host path" });
  });

  await page.route("**/api/**", async (route) => {
    const request = route.request();
    const url = new URL(request.url());
    const headers = request.headers();
    const row: Captured = {
      method: request.method(),
      path: url.pathname,
      action: null,
      bearer: headers["authorization"] ?? null,
      tenant: headers["x-active-tenant"] ?? null,
      lastEventId: headers["last-event-id"] ?? null,
      body: request.postData(),
    };
    if (url.pathname === "/api/me") {
      meCalls.push(row);
      const answer = options.me
        ? options.me(row, meCalls.length)
        : defaultMe(memberships, superAdmin, headers["x-active-tenant"]);
      await route.fulfill({
        status: answer.status,
        contentType: answer.status === 200 ? "application/json" : "application/problem+json",
        body: JSON.stringify(answer.body),
      });
      return;
    }
    if (url.pathname === "/api/actions" && request.method() === "GET") {
      captured.push(row);
      await route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ actions: manifest.map(actionEntry), generated_at: new Date().toISOString() }),
      });
      return;
    }
    if (url.pathname.startsWith("/api/actions/") && url.pathname.endsWith("/invocations")) {
      row.action = url.pathname.slice("/api/actions/".length, -"/invocations".length);
      captured.push(row);
      const call = captured.filter((entry) => entry.action === row.action).length;
      const custom = options.action ? await options.action(row, call) : null;
      if (custom !== null) {
        await route.fulfill({
          status: custom.status,
          contentType: custom.status === 200 ? "application/json" : "application/problem+json",
          body: JSON.stringify(custom.body),
        });
        return;
      }
      const output =
        row.action === "decisions.create"
          ? { id: `d-${call}`, title: `Decision ${call}`, version: 1 }
          : row.action === "approvals.list" || row.action === "notifications.list"
            ? { items: [], next_cursor: null }
            : row.action === "decisions.list"
              ? { items: [] }
              : { items: [], next_cursor: null };
      await route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ output }),
      });
      return;
    }
    if (url.pathname === "/api/events") {
      eventsCalls.push(row);
      const answer = options.events
        ? options.events(row, eventsCalls.length)
        : { status: 200, body: "" };
      await route.fulfill({
        status: answer.status,
        contentType: "text/event-stream",
        body: String(answer.body),
      });
      return;
    }
    await route.fulfill({
      status: 404,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "not-found",
        status: 404,
        title: "Not Found",
        detail: `unmocked ${url.pathname}`,
      }),
    });
  });

  return { captured, tokenCalls, logoutUrls, meCalls, eventsCalls };
}

async function platform(page: Page): Promise<Platform> {
  return page.evaluate(() => window.__walkGame.platform());
}

async function waitForStatus(page: Page, status: Platform["status"]): Promise<void> {
  await page.waitForFunction(
    (wanted) => window.__walkGame?.platform?.()?.status === wanted,
    status,
    { timeout: t(20_000) },
  );
}

/** Waits for a keyed control's rectangle to settle, then clicks it (tenant.spec.ts's helper). */
async function clickKey(page: Page, key: string): Promise<void> {
  const keyed = (name: string) => window.__walkGame.ui().nodes[name] !== undefined;
  await page.waitForFunction(keyed, key, { timeout: t(10_000) });
  let rect: Rect = await page.evaluate((name) => window.__walkGame.ui().nodes[name], key);
  for (let attempt = 0; attempt < 8; attempt += 1) {
    await page.waitForTimeout(t(80));
    const next: Rect = await page.evaluate((name) => window.__walkGame.ui().nodes[name], key);
    if (next[0] === rect[0] && next[1] === rect[1] && next[2] === rect[2] && next[3] === rect[3]) {
      break;
    }
    rect = next;
  }
  const canvas = await page.locator("#walk-game-canvas").boundingBox();
  expect(canvas).not.toBeNull();
  const [x, y, width, height] = rect;
  await page.mouse.move(canvas!.x + x + width / 2, canvas!.y + y + height / 2);
  await page.waitForTimeout(t(160));
  await page.mouse.down();
  await page.waitForTimeout(t(160));
  await page.mouse.up();
}

/** Opens the OIDC page once (signed out), seeds sessionStorage, then reloads into boot. */
async function bootWithStoredSession(
  page: Page,
  keys: { refresh?: string; tenant?: string },
): Promise<void> {
  await page.goto("/");
  await page.evaluate(
    ({ refresh, tenant, refreshKey, tenantKey }) => {
      if (refresh) sessionStorage.setItem(refreshKey, refresh);
      if (tenant) sessionStorage.setItem(tenantKey, tenant);
    },
    { refresh: keys.refresh ?? "", tenant: keys.tenant ?? "", refreshKey: REFRESH_KEY, tenantKey: TENANT_KEY },
  );
  await page.reload();
}

async function storageSnapshot(page: Page) {
  return page.evaluate(() => {
    const session: Record<string, string> = {};
    for (let index = 0; index < sessionStorage.length; index += 1) {
      const key = sessionStorage.key(index);
      if (key !== null) session[key] = sessionStorage.getItem(key) ?? "";
    }
    const local: Record<string, string> = {};
    for (let index = 0; index < localStorage.length; index += 1) {
      const key = localStorage.key(index);
      if (key !== null) local[key] = localStorage.getItem(key) ?? "";
    }
    return { session, local, url: window.location.href };
  });
}

type UiSnapshot = {
  nodes: Record<string, Rect>;
  texts: Record<string, string>;
  modal: string | null;
};

type DestinationsSnapshot = {
  open: string | null;
  reads: { action: string; status: string }[];
};

declare global {
  interface Window {
    __walkGame: {
      platform: () => Platform;
      ui: () => UiSnapshot;
      destinations: () => DestinationsSnapshot;
    };
  }
}

/** The frame's read-only UI facts, once the bridge exists (also across a navigation). */
async function readUi(page: Page): Promise<UiSnapshot> {
  await page.waitForFunction(() => window.__walkGame?.ui !== undefined, undefined, {
    timeout: t(20_000),
  });
  return page.evaluate(() => window.__walkGame.ui());
}

/** Every visible keyed text the game draws right now, as one string. */
async function visibleText(page: Page): Promise<string> {
  return Object.values((await readUi(page)).texts).join("\n");
}

/** Opens a destination in the game's hash route and waits for the screen to open. */
async function openDestination(page: Page, path: string): Promise<void> {
  await page.evaluate((target) => {
    location.hash = `#/floor/5/dest${target}`;
  }, path);
  await page.waitForFunction(
    (wanted) => window.__walkGame?.destinations?.()?.open === wanted,
    path,
    { timeout: t(20_000) },
  );
}

/** Waits until the open screen's reads have settled (nothing loading when Refresh is clicked). */
async function readsSettled(page: Page, path: string): Promise<void> {
  await page.waitForFunction(
    (wanted) => {
      const snapshot = window.__walkGame?.destinations?.();
      return (
        snapshot !== undefined &&
        snapshot.open === wanted &&
        snapshot.reads.length > 0 &&
        snapshot.reads.every((read) => read.status === "ready")
      );
    },
    path,
    { timeout: t(30_000) },
  );
}

const UNAUTHORIZED: Answer = {
  status: 401,
  body: {
    type: "unauthorized",
    status: 401,
    title: "Unauthorized",
    detail: "the access token has expired",
  },
};

/** Boot gets the first token; the renewal is refused; any later sign-in gets fresh tokens. */
function expiryToken(call: number): Answer {
  if (call === 1) {
    return {
      status: 200,
      body: { access_token: "access-1", refresh_token: "refresh-2", expires_in: 300 },
    };
  }
  if (call === 2) {
    return { status: 400, body: { error: "invalid_grant", error_description: "Token is not active" } };
  }
  return {
    status: 200,
    body: { access_token: `access-${call}`, refresh_token: `refresh-${call + 1}`, expires_in: 300 },
  };
}

test("@verify=WALK.SESSION.1 the game renews an expired access token transparently", async ({
  page,
}) => {
  test.setTimeout(t(180_000));
  let armed = false;
  const firstWave: Captured[] = [];
  const retries: Captured[] = [];
  let pairResolve!: () => void;
  const pairArrived = new Promise<void>((resolve) => {
    pairResolve = resolve;
  });

  const harness = await installOidc(page, {
    memberships: [NONAGENTIC, DEMO],
    manifest: ["decisions.list", "decisions.create", "decisions.update"],
    action: async (row) => {
      if (row.action !== "decisions.create") return null;
      if (armed && row.bearer === "Bearer access-1") {
        firstWave.push(row);
        if (firstWave.length >= 2) pairResolve();
        await Promise.race([pairArrived, new Promise((resolve) => setTimeout(resolve, t(15_000)))]);
        return {
          status: 401,
          body: {
            type: "unauthorized",
            status: 401,
            title: "Unauthorized",
            detail: "the access token has expired",
          },
        };
      }
      if (armed && row.bearer === "Bearer access-2") retries.push(row);
      return null;
    },
  });

  await bootWithStoredSession(page, { refresh: "refresh-1", tenant: NONAGENTIC.tenantId });
  await waitForStatus(page, "signed-in");
  await page.waitForFunction(() => (window.__walkGame?.platform?.()?.manifestCount ?? 0) > 0);
  expect(harness.tokenCalls).toHaveLength(1);

  // Two callers race on the same expired access token: both reach the route with access-1
  // before either refresh answer is released, so their 401s overlap.
  armed = true;
  await clickKey(page, "platform.create");
  await clickKey(page, "platform.create");
  await page.waitForFunction(
    () => {
      const bridge = window.__walkGame?.platform?.();
      return bridge !== undefined && bridge.writes >= 1 && bridge.problem === null;
    },
    undefined,
    { timeout: t(30_000) },
  );
  await expect
    .poll(() => ({ tokens: harness.tokenCalls.length, retries: retries.length }), {
      timeout: t(20_000),
    })
    .toEqual({ tokens: 2, retries: 2 });

  // One exchange served both callers: boot resume (call 1) plus one recovery (call 2).
  expect(harness.tokenCalls).toHaveLength(2);
  expect(harness.tokenCalls[1].form.get("grant_type")).toBe("refresh_token");
  expect(harness.tokenCalls[1].form.get("refresh_token")).toBe("refresh-2");
  expect(firstWave).toHaveLength(2);
  expect(retries.length).toBeGreaterThanOrEqual(2);
  for (const row of firstWave) expect(row.tenant).toBe(NONAGENTIC.tenantId);
  for (const row of retries) {
    expect(row.tenant).toBe(NONAGENTIC.tenantId);
    expect(row.action).toBe("decisions.create");
  }
  expect(retries.map((row) => row.body).sort()).toEqual(firstWave.map((row) => row.body).sort());

  const bridge = await platform(page);
  expect(bridge.status).toBe("signed-in");
  expect(bridge.problem).toBeNull();
  expect(bridge.tokenInMemory).toBe(true);
  const storage = await storageSnapshot(page);
  expect(storage.session[REFRESH_KEY]).toBe("refresh-3");
  expect(JSON.stringify(storage)).not.toContain("access-");
});

test("@verify=WALK.SESSION.2 a dead session stops polling and says so", async ({ page }) => {
  test.setTimeout(t(180_000));
  const harness = await installOidc(page, {
    memberships: [NONAGENTIC],
    manifest: ["decisions.list", "decisions.create", "decisions.update"],
    token: (call) =>
      call === 1
        ? {
            status: 200,
            body: { access_token: "access-1", refresh_token: "refresh-2", expires_in: 300 },
          }
        : {
            status: 400,
            body: { error: "invalid_grant", error_description: "Token is not active" },
          },
    action: (row) =>
      row.action === "decisions.list"
        ? {
            status: 401,
            body: {
              type: "unauthorized",
              status: 401,
              title: "Unauthorized",
              detail: "the access token has expired",
            },
          }
        : null,
  });

  await bootWithStoredSession(page, { refresh: "refresh-1", tenant: NONAGENTIC.tenantId });
  await waitForStatus(page, "signed-out");

  const bridge = await platform(page);
  expect(bridge.status).toBe("signed-out");
  expect(bridge.tokenInMemory).toBe(false);
  expect(bridge.tenant).toBeNull();
  expect(bridge.memberships).toHaveLength(0);
  expect(bridge.manifestCount).toBe(0);
  expect(bridge.error ?? "").toMatch(/expired/i);
  expect(harness.tokenCalls).toHaveLength(2);

  const storage = await storageSnapshot(page);
  expect(storage.session[REFRESH_KEY]).toBeUndefined();
  expect(storage.session[TENANT_KEY]).toBeUndefined();

  // No poller keeps firing after the session ended.
  const requestsAtEnd = harness.captured.length + harness.meCalls.length + harness.eventsCalls.length;
  await page.waitForTimeout(t(2500));
  const requestsLater =
    harness.captured.length + harness.meCalls.length + harness.eventsCalls.length;
  expect(requestsLater).toBe(requestsAtEnd);
  expect(harness.tokenCalls).toHaveLength(2);

  await page.waitForFunction(
    () => window.__walkGame?.ui?.()?.nodes?.["platform.signin"] !== undefined,
    undefined,
    { timeout: t(10_000) },
  );
  expect(await page.evaluate(() => window.__walkGame.ui().nodes["platform.signout"])).toBeUndefined();
});

test("@verify=WALK.SESSION.3 a page reload resumes the session", async ({ page }) => {
  test.setTimeout(t(180_000));
  const harness = await installOidc(page, { memberships: [NONAGENTIC] });

  await bootWithStoredSession(page, { refresh: "refresh-1", tenant: NONAGENTIC.tenantId });
  await waitForStatus(page, "signed-in");
  await page.waitForFunction(() => (window.__walkGame?.platform?.()?.manifestCount ?? 0) > 0);

  expect(harness.tokenCalls).toHaveLength(1);
  expect(harness.tokenCalls[0].form.get("grant_type")).toBe("refresh_token");
  expect(harness.tokenCalls[0].form.get("refresh_token")).toBe("refresh-1");
  expect(harness.tokenCalls[0].form.get("client_id")).toBe(CLIENT_ID);

  const bridge = await platform(page);
  expect(bridge.status).toBe("signed-in");
  expect(bridge.principal?.displayName).toBe("Player One");
  expect(bridge.tenant?.id).toBe(NONAGENTIC.tenantId);
  expect(bridge.tokenInMemory).toBe(true);

  const storage = await storageSnapshot(page);
  expect(storage.session[REFRESH_KEY]).toBe("refresh-2");
  expect(storage.session[TENANT_KEY]).toBe(NONAGENTIC.tenantId);
  expect(JSON.stringify(storage)).not.toContain("access-");
  expect(storage.url).not.toContain("access-");
});

test("@verify=WALK.SIGN.OUT.1 signing out of the game ends the local and identity-provider session", async ({
  page,
}) => {
  test.setTimeout(t(180_000));
  const harness = await installOidc(page, { memberships: [NONAGENTIC] });

  await bootWithStoredSession(page, { refresh: "refresh-1", tenant: NONAGENTIC.tenantId });
  await waitForStatus(page, "signed-in");
  await page.waitForFunction(() => (window.__walkGame?.platform?.()?.manifestCount ?? 0) > 0);

  // Read before the click: afterwards the page is at the identity provider.
  const home = `${new URL(page.url()).origin}/`;
  await clickKey(page, "platform.signout");
  await page.waitForURL(
    (url) => url.href.startsWith(`${ISSUER}/protocol/openid-connect/logout`),
    { timeout: t(20_000) },
  );
  expect(harness.logoutUrls).toHaveLength(1);
  const ended = new URL(harness.logoutUrls[0]);
  expect(ended.searchParams.get("client_id")).toBe(CLIENT_ID);
  expect(ended.searchParams.get("post_logout_redirect_uri")).toBe(home);

  // Returning to the game finds no stored session: the signed-out state, no refresh or tenant.
  await page.goto("/");
  await waitForStatus(page, "signed-out");
  const storage = await storageSnapshot(page);
  expect(storage.session[REFRESH_KEY]).toBeUndefined();
  expect(storage.session[TENANT_KEY]).toBeUndefined();
});

test("@verify=WALK.TENANT.4 a multi-workspace player switches workspace from the signed-in game", async ({
  page,
}) => {
  test.setTimeout(t(180_000));
  const harness = await installOidc(page, { memberships: [NONAGENTIC, DEMO] });

  await bootWithStoredSession(page, { refresh: "refresh-1", tenant: NONAGENTIC.tenantId });
  await waitForStatus(page, "signed-in");
  await page.waitForFunction(
    () =>
      (window.__walkGame?.platform?.()?.manifestCount ?? 0) > 0 &&
      window.__walkGame.ui().nodes["platform.tenant.nonagentic"] !== undefined &&
      window.__walkGame.ui().nodes["platform.tenant.demo"] !== undefined,
    undefined,
    { timeout: t(20_000) },
  );
  const manifestsBefore = harness.captured.filter(
    (row) => row.path === "/api/actions" && row.method === "GET",
  ).length;

  await clickKey(page, "platform.tenant.demo");
  await page.waitForFunction(
    () => {
      const bridge = window.__walkGame?.platform?.();
      return bridge !== undefined && bridge.status === "signed-in" && bridge.tenant?.id === "22222222-2222-4222-8222-222222222222" && bridge.manifestCount > 0;
    },
    undefined,
    { timeout: t(30_000) },
  );

  const manifests = harness.captured.filter(
    (row) => row.path === "/api/actions" && row.method === "GET",
  );
  expect(manifests.length).toBeGreaterThan(manifestsBefore);
  expect(manifests.map((row) => row.tenant)).toEqual([NONAGENTIC.tenantId, DEMO.tenantId]);
  const decisions = harness.captured.filter((row) => row.action === "decisions.list");
  expect(decisions.some((row) => row.tenant === DEMO.tenantId)).toBe(true);

  const bridge = await platform(page);
  expect(bridge.tenant?.id).toBe(DEMO.tenantId);
  expect(bridge.error).toBeNull();
  expect(harness.tokenCalls).toHaveLength(1);
  const storage = await storageSnapshot(page);
  expect(storage.session[TENANT_KEY]).toBe(DEMO.tenantId);
});

test("@verify=WALK.TENANT.5 the chosen workspace survives a reload", async ({ page }) => {
  test.setTimeout(t(180_000));
  const harness = await installOidc(page, { memberships: [NONAGENTIC, DEMO] });

  await bootWithStoredSession(page, { refresh: "refresh-1", tenant: NONAGENTIC.tenantId });
  await waitForStatus(page, "signed-in");
  await page.waitForFunction(
    () =>
      (window.__walkGame?.platform?.()?.manifestCount ?? 0) > 0 &&
      window.__walkGame.ui().nodes["platform.tenant.demo"] !== undefined,
    undefined,
    { timeout: t(20_000) },
  );
  await clickKey(page, "platform.tenant.demo");
  await page.waitForFunction(
    () =>
      window.__walkGame?.platform?.()?.tenant?.id === "22222222-2222-4222-8222-222222222222" &&
      (window.__walkGame?.platform?.()?.manifestCount ?? 0) > 0,
    undefined,
    { timeout: t(30_000) },
  );

  const meBefore = harness.meCalls.length;
  await page.reload();
  await waitForStatus(page, "signed-in");
  await page.waitForFunction(
    (before) => window.__walkGame?.platform?.()?.manifestCount > 0 && true,
    meBefore,
    { timeout: t(20_000) },
  );

  expect(harness.meCalls.length).toBeGreaterThan(meBefore);
  const bootMe = harness.meCalls[meBefore];
  expect(bootMe.tenant).toBe(DEMO.tenantId);
  expect(harness.tokenCalls).toHaveLength(2);
  expect(harness.tokenCalls[1].form.get("grant_type")).toBe("refresh_token");
  expect(harness.tokenCalls[1].form.get("refresh_token")).toBe("refresh-2");

  const bridge = await platform(page);
  expect(bridge.tenant?.id).toBe(DEMO.tenantId);
  expect(bridge.manifestCount).toBeGreaterThan(0);
  const storage = await storageSnapshot(page);
  expect(storage.session[TENANT_KEY]).toBe(DEMO.tenantId);
});

test("@verify=WALK.TENANT.6 a stale or forged workspace is dropped", async ({ page }) => {
  test.setTimeout(t(180_000));
  const harness = await installOidc(page, { memberships: [NONAGENTIC, DEMO] });

  await bootWithStoredSession(page, { refresh: "refresh-1", tenant: FORGED });
  await waitForStatus(page, "tenant-required");

  const bridge = await platform(page);
  expect(bridge.status).toBe("tenant-required");
  expect(bridge.tenant).toBeNull();
  expect(bridge.memberships.map((row) => row.slug)).toEqual(["nonagentic", "demo"]);
  expect(bridge.manifestCount).toBe(0);

  expect(harness.meCalls).toHaveLength(2);
  expect(harness.meCalls[0].tenant).toBe(FORGED);
  expect(harness.meCalls[1].tenant).toBeNull();
  expect(harness.captured.filter((row) => row.path === "/api/actions")).toHaveLength(0);

  const storage = await storageSnapshot(page);
  expect(storage.session[TENANT_KEY]).toBeUndefined();

  await page.waitForFunction(
    () =>
      window.__walkGame?.ui?.()?.nodes?.["platform.tenant.nonagentic"] !== undefined &&
      window.__walkGame?.ui?.()?.nodes?.["platform.tenant.demo"] !== undefined,
    undefined,
    { timeout: t(10_000) },
  );
  await clickKey(page, "platform.tenant.nonagentic");
  await page.waitForFunction(
    () => {
      const current = window.__walkGame?.platform?.();
      return (
        current !== undefined &&
        current.status === "signed-in" &&
        current.tenant?.id === "11111111-1111-4111-8111-111111111111" &&
        current.manifestCount > 0
      );
    },
    undefined,
    { timeout: t(30_000) },
  );
  expect((await platform(page)).error).toBeNull();
});

test("@verify=WALK.SUPER.1 the game shows a no-workspace state for a workspace-less platform admin", async ({
  page,
}) => {
  test.setTimeout(t(180_000));
  const harness = await installOidc(page, { memberships: [], superAdmin: true });

  await bootWithStoredSession(page, { refresh: "refresh-1" });
  await waitForStatus(page, "no-workspace");

  const bridge = await platform(page);
  expect(bridge.status).toBe("no-workspace");
  expect(bridge.principal?.subject).toBe("sub-player");
  expect(bridge.memberships).toHaveLength(0);
  expect(bridge.tenant).toBeNull();
  expect(bridge.manifestCount).toBe(0);
  expect(bridge.error).toBeNull();
  expect(bridge.tokenInMemory).toBe(true);
  expect(harness.tokenCalls).toHaveLength(1);
  expect(harness.meCalls).toHaveLength(1);
  expect(harness.meCalls[0].tenant).toBeNull();

  // No tenant-scoped request, ever: nothing loaded and no poller started.
  const tenantScoped = () =>
    harness.captured.filter(
      (row) => row.path === "/api/actions" || row.path.startsWith("/api/actions/"),
    ).length + harness.eventsCalls.length;
  expect(tenantScoped()).toBe(0);
  await page.waitForTimeout(t(2000));
  expect(tenantScoped()).toBe(0);
  expect((await platform(page)).status).toBe("no-workspace");

  await page.waitForFunction(
    () =>
      window.__walkGame?.ui?.()?.nodes?.["platform.signout"] !== undefined &&
      window.__walkGame?.ui?.()?.nodes?.["platform.signin"] === undefined,
    undefined,
    { timeout: t(10_000) },
  );

  // The Sign out control on the no-workspace screen ends the identity session too.
  await clickKey(page, "platform.signout");
  await page.waitForURL(
    (url) => url.href.startsWith(`${ISSUER}/protocol/openid-connect/logout`),
    { timeout: t(20_000) },
  );
  expect(harness.logoutUrls).toHaveLength(1);
});

// @verify=EXPIRY.1 — the open screen says the session expired and offers Sign in.
test("an_open_screen_says_that_the_session_has_expired", async ({ page }) => {
  test.setTimeout(t(180_000));
  let armed = false;
  await installOidc(page, {
    memberships: [NONAGENTIC],
    manifest: ["portfolios.list", "programmes.list", "portfolio.in_flight", "value_stream_budgets.list", "stakeholders.list", "metrics.flow", "positions.chart", "raci.matrix"],
    token: expiryToken,
    action: (row) => (armed && row.action === "portfolios.list" ? UNAUTHORIZED : null),
  });

  await bootWithStoredSession(page, { refresh: "refresh-1", tenant: NONAGENTIC.tenantId });
  await waitForStatus(page, "signed-in");
  await page.waitForFunction(() => (window.__walkGame?.platform?.()?.manifestCount ?? 0) > 0);
  await openDestination(page, "/portfolio");
  await readsSettled(page, "/portfolio");

  // The next read meets an expired bearer and the renewal is refused.
  armed = true;
  await clickKey(page, "dest.refresh");
  await waitForStatus(page, "signed-out");

  await expect
    .poll(async () => (await readUi(page)).texts["dest.gate.error"] ?? "", { timeout: t(30_000) })
    .toContain("session expired");
  const shown = await readUi(page);
  expect(shown.nodes["dest.signin"]).toBeDefined();
  expect(shown.texts["dest.demo.label"]).toBeUndefined();
  expect(await visibleText(page)).not.toContain("Demo data");
});

// @verify=EXPIRY.2 — with no screen open the panel says the session expired and offers Sign in.
// The panel notice line carries UiKey `platform.notice` (panel.rs), so the assertion reads the
// visible text, not the stored `platform().error`.
test("the_panel_says_that_the_session_has_expired", async ({ page }) => {
  test.setTimeout(t(180_000));
  let armed = false;
  await installOidc(page, {
    memberships: [NONAGENTIC],
    manifest: ["decisions.list", "decisions.create", "decisions.update"],
    token: expiryToken,
    action: (row) => (armed && row.action === "decisions.create" ? UNAUTHORIZED : null),
  });

  await bootWithStoredSession(page, { refresh: "refresh-1", tenant: NONAGENTIC.tenantId });
  await waitForStatus(page, "signed-in");
  await page.waitForFunction(() => (window.__walkGame?.platform?.()?.manifestCount ?? 0) > 0);
  expect(await page.evaluate(() => window.__walkGame.destinations().open)).toBeNull();

  armed = true;
  await clickKey(page, "platform.create");
  await waitForStatus(page, "signed-out");

  await page.waitForFunction(
    () => window.__walkGame.ui().nodes["platform.signin"] !== undefined,
    undefined,
    { timeout: t(20_000) },
  );
  await expect
    .poll(async () => (await readUi(page)).texts["platform.notice"] ?? "", { timeout: t(30_000) })
    .toContain("session expired");
  const shown = await readUi(page);
  expect(shown.nodes["platform.signin"]).toBeDefined();
  expect(shown.texts["dest.gate.error"]).toBeUndefined();
  expect(shown.texts["platform.notice"] ?? "").not.toContain("Demo data");
});

// @verify=EXPIRY.3 — a guest sees the demo label, never the expiry text.
test("a_guest_does_not_see_the_expiry_text", async ({ page }) => {
  test.setTimeout(t(180_000));
  await installOidc(page, { memberships: [NONAGENTIC] });

  await page.goto("/");
  await waitForStatus(page, "signed-out");
  await openDestination(page, "/portfolio");

  await expect
    .poll(async () => (await readUi(page)).texts["dest.demo.label"] ?? "", { timeout: t(20_000) })
    .toBe("Demo data - sign in for your tenant");
  const shown = await readUi(page);
  expect(shown.nodes["dest.signin"]).toBeDefined();
  expect(shown.texts["dest.gate.error"]).toBeUndefined();
  expect(shown.texts["platform.notice"]).toBeUndefined();
  expect((await visibleText(page)).toLowerCase()).not.toContain("session expired");
});

// @verify=EXPIRY.4 — an ordinary sign-out leaves no expiry text anywhere.
test("signing_out_does_not_show_the_expiry_text", async ({ page }) => {
  test.setTimeout(t(180_000));
  await installOidc(page, { memberships: [NONAGENTIC] });
  // Keep the game on screen: the issuer's end-session page answers 204 instead of navigating.
  await page.route(
    (url) => url.pathname.endsWith("/protocol/openid-connect/logout"),
    (route) => route.fulfill({ status: 204 }),
  );

  await bootWithStoredSession(page, { refresh: "refresh-1", tenant: NONAGENTIC.tenantId });
  await waitForStatus(page, "signed-in");
  await page.waitForFunction(() => (window.__walkGame?.platform?.()?.manifestCount ?? 0) > 0);

  await clickKey(page, "platform.signout");
  await waitForStatus(page, "signed-out");
  await page.waitForFunction(
    () => window.__walkGame.ui().nodes["platform.signin"] !== undefined,
    undefined,
    { timeout: t(20_000) },
  );

  const shown = await readUi(page);
  expect(shown.texts["platform.notice"]).toBeUndefined();
  expect(shown.texts["dest.gate.error"]).toBeUndefined();
  expect(shown.nodes["platform.signin"]).toBeDefined();
  expect((await visibleText(page)).toLowerCase()).not.toContain("session expired");
  expect((await platform(page)).error).toBeNull();
});

// @verify=EXPIRY.5 — signing in again removes the expiry text.
test("signing_in_again_clears_the_expiry_text", async ({ page }) => {
  test.setTimeout(t(180_000));
  let armed = false;
  await installOidc(page, {
    memberships: [NONAGENTIC],
    manifest: ["portfolios.list", "programmes.list", "portfolio.in_flight", "value_stream_budgets.list", "stakeholders.list", "metrics.flow", "positions.chart", "raci.matrix"],
    token: expiryToken,
    action: (row) => (armed && row.action === "portfolios.list" ? UNAUTHORIZED : null),
  });
  // The issuer's authorization endpoint returns to the game with a code at once.
  await page.route(
    (url) => url.pathname.endsWith("/protocol/openid-connect/auth"),
    (route) => {
      const asked = new URL(route.request().url()).searchParams;
      const back = `${asked.get("redirect_uri")}?code=code-1&state=${asked.get("state")}`;
      return route.fulfill({
        contentType: "text/html",
        body: `<script>location.replace(${JSON.stringify(back)})</script>`,
      });
    },
  );

  await bootWithStoredSession(page, { refresh: "refresh-1", tenant: NONAGENTIC.tenantId });
  await waitForStatus(page, "signed-in");
  await page.waitForFunction(() => (window.__walkGame?.platform?.()?.manifestCount ?? 0) > 0);
  await openDestination(page, "/portfolio");
  await readsSettled(page, "/portfolio");

  armed = true;
  await clickKey(page, "dest.refresh");
  await waitForStatus(page, "signed-out");
  await expect
    .poll(async () => (await readUi(page)).texts["dest.gate.error"] ?? "", { timeout: t(30_000) })
    .toContain("session expired");

  // Sign in again from the screen: the authorization-code round trip returns signed in.
  armed = false;
  await clickKey(page, "dest.signin");
  await waitForStatus(page, "signed-in");
  await page.waitForFunction(() => (window.__walkGame?.platform?.()?.manifestCount ?? 0) > 0);

  const shown = await readUi(page);
  expect(shown.texts["dest.gate.error"]).toBeUndefined();
  expect(shown.texts["platform.notice"]).toBeUndefined();
  expect((await visibleText(page)).toLowerCase()).not.toContain("session expired");
  expect((await platform(page)).error).toBeNull();
});
