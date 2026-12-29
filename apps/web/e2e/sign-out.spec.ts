import { expect, test, type Browser, type BrowserContext, type Page } from "./fixture";

import { isDevAuth } from "./helpers";

// Issue #4430 — console half: sign-out, workspace-less platform admin, and the SSE reconnect
// after a 401 refresh.
//
//   @verify=WEB.SIGN.OUT.1 signing out of the console ends the local and identity-provider session
//   @verify=WEB.SUPER.1    a workspace-less platform admin reaches the console without tenant calls
//                          (and a non-admin with zero memberships gets the honest no-workspace panel)
//   @verify=WEB.SSE.1      the console SSE reconnects after a 401 refresh with Last-Event-ID
//
// The OIDC half runs through a mocked `/config.json`, a stub issuer for token/end-session and a
// stubbed `/api` (empty manifest), so it exercises the console's real boot, shell, topbar,
// status rail and SSE client in both the dev and the deployed test modes. The dev-cookie
// sign-out additionally runs against the real local server when DEV_AUTH_TOKEN is set.

// A same-origin mock issuer: the local web-gate server has no OIDC issuer configured, so its
// CSP is `connect-src 'self'`; a cross-origin `https://auth.example` fetch is refused before
// Playwright's route can answer it. The path under the app origin is allowed by that CSP.
function issuerFor(baseURL: string | undefined): string {
  const origin = new URL(baseURL ?? "http://127.0.0.1:8931").origin;
  return `${origin}/oidc-mock`;
}
const CLIENT_ID = "conveyor-web";
const REFRESH_KEY = "conveyor.oidc.refresh";
const TENANT_KEY = "conveyor.active_tenant";

const NONAGENTIC = {
  tenantId: "11111111-1111-4111-8111-111111111111",
  slug: "nonagentic",
  name: "Nonagentic",
  role: "owner",
};

type Answer = { status: number; body: unknown };

type Captured = {
  method: string;
  path: string;
  topics: string | null;
  bearer: string | null;
  tenant: string | null;
  lastEventId: string | null;
  body: string | null;
};

type ConsoleOptions = {
  memberships?: typeof NONAGENTIC[];
  superAdmin?: boolean;
  events?: (row: Captured, call: number) => Answer;
};

type ConsoleHarness = {
  requests: Captured[];
  meCalls: Captured[];
  eventsCalls: Captured[];
  eventsStatuses: number[];
  tokenForms: URLSearchParams[];
  logoutUrls: string[];
};

function membershipView(row: typeof NONAGENTIC) {
  return {
    tenant_id: row.tenantId,
    slug: row.slug,
    name: row.name,
    role: row.role,
  };
}

function meBody(memberships: typeof NONAGENTIC[], active: typeof NONAGENTIC | null, superAdmin: boolean) {
  return {
    principal: {
      id: "u-1",
      subject: "sub-console",
      display_name: "Console Player",
      email: null,
    },
    active_tenant: active === null ? null : membershipView(active),
    memberships: memberships.map(membershipView),
    is_super_admin: superAdmin,
  };
}

async function installConsole(
  context: BrowserContext,
  page: Page,
  issuer: string,
  options: ConsoleOptions = {},
): Promise<ConsoleHarness> {
  const memberships = options.memberships ?? [NONAGENTIC];
  const superAdmin = options.superAdmin ?? false;
  const requests: Captured[] = [];
  const meCalls: Captured[] = [];
  const eventsCalls: Captured[] = [];
  const eventsStatuses: number[] = [];
  const tokenForms: URLSearchParams[] = [];
  const logoutUrls: string[] = [];

  await context.route("**/config.json", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ issuer, client_id: CLIENT_ID, dev_auth: false }),
    }),
  );

  await context.route("**/oidc-mock/**", async (route) => {
    const url = new URL(route.request().url());
    if (url.pathname.endsWith("/protocol/openid-connect/token")) {
      const form = new URLSearchParams(route.request().postData() ?? "");
      tokenForms.push(form);
      const call = tokenForms.length;
      await route.fulfill({
        status: 200,
        contentType: "application/json",
        headers: { "access-control-allow-origin": "*" },
        body: JSON.stringify({
          access_token: `access-${call}`,
          refresh_token: `refresh-${call + 1}`,
          expires_in: 300,
        }),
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

  await context.route("**/api/**", async (route) => {
    const request = route.request();
    const url = new URL(request.url());
    const headers = request.headers();
    if (!headers["authorization"]) {
      // The mocked console is OIDC-only: no bearer means no session (the signed-out boot).
      await route.fulfill({
        status: 401,
        contentType: "application/problem+json",
        body: JSON.stringify({
          type: "unauthorized",
          status: 401,
          title: "Unauthorized",
          detail: "sign in",
        }),
      });
      return;
    }
    const row: Captured = {
      method: request.method(),
      path: url.pathname,
      topics: url.searchParams.get("topics"),
      bearer: headers["authorization"] ?? null,
      tenant: headers["x-active-tenant"] ?? null,
      lastEventId: headers["last-event-id"] ?? null,
      body: request.postData(),
    };
    requests.push(row);
    if (url.pathname === "/api/me") {
      meCalls.push(row);
      const active = memberships.length === 1 ? memberships[0] : null;
      await route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify(meBody(memberships, active, superAdmin)),
      });
      return;
    }
    if (url.pathname === "/api/actions" && request.method() === "GET") {
      await route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ actions: [], generated_at: new Date().toISOString() }),
      });
      return;
    }
    if (url.pathname === "/api/events") {
      eventsCalls.push(row);
      const answer = options.events
        ? options.events(row, eventsCalls.length)
        : { status: 200, body: "" };
      eventsStatuses.push(answer.status);
      await route.fulfill({
        status: answer.status,
        contentType: answer.status === 200 ? "text/event-stream" : "application/problem+json",
        body: typeof answer.body === "string" ? answer.body : JSON.stringify(answer.body),
      });
      return;
    }
    if (url.pathname === "/api/platform/tenants" && request.method() === "GET") {
      await route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify([]),
      });
      return;
    }
    if (url.pathname.startsWith("/api/actions/") && url.pathname.endsWith("/invocations")) {
      await route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ output: { items: [], next_cursor: null } }),
      });
      return;
    }
    if (url.pathname.startsWith("/api/platform/tenants/")) {
      await route.fulfill({ status: 404, contentType: "application/problem+json", body: "{}" });
      return;
    }
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({}),
    });
  });

  return { requests, meCalls, eventsCalls, eventsStatuses, tokenForms, logoutUrls };
}

/** Seeds the tab's storage on a same-origin blank page, then boots the app once. */
async function bootOidc(page: Page, session: { refresh: string; tenant?: string }): Promise<void> {
  // Booting "/" first and reloading after seeding races the wasm app: the first document can
  // start resume_session after the refresh token is written and exchange it twice. A blank
  // same-origin document gives the storage API the origin without running the app.
  await page.route("**/__e2e-seed", (route) =>
    route.fulfill({
      status: 200,
      contentType: "text/html; charset=utf-8",
      body: "<!doctype html><title>seed</title>",
    }),
  );
  await page.goto("/__e2e-seed");
  await page.evaluate(
    ({ refresh, tenant, refreshKey, tenantKey }) => {
      localStorage.removeItem(tenantKey);
      if (tenant) localStorage.setItem(tenantKey, tenant);
      sessionStorage.clear();
      sessionStorage.setItem(refreshKey, refresh);
    },
    { refresh: session.refresh, tenant: session.tenant ?? "", refreshKey: REFRESH_KEY, tenantKey: TENANT_KEY },
  );
  await page.unroute("**/__e2e-seed");
  await page.goto("/");
}

async function freshPage(browser: Browser, baseURL: string | undefined) {
  const context = await browser.newContext({
    baseURL,
    storageState: { cookies: [], origins: [] },
  });
  const page = await context.newPage();
  return { context, page };
}

test("@verify=WEB.SIGN.OUT.1 signing out of the console ends the local and identity-provider session", async ({
  browser,
  baseURL,
}) => {
  // OIDC mode: the topbar Sign out clears the tab's refresh/PKCE keys and navigates to the
  // issuer's end-session endpoint with this client and the origin root as the return URI.
  const issuer = issuerFor(baseURL);
  const { context, page } = await freshPage(browser, baseURL);
  const harness = await installConsole(context, page, issuer, { memberships: [NONAGENTIC] });
  await bootOidc(page, { refresh: "refresh-1", tenant: NONAGENTIC.tenantId });

  const signOut = page.getByTestId("sign-out");
  await expect(signOut).toBeVisible({ timeout: 20_000 });
  await page.evaluate(() => sessionStorage.setItem("conveyor.pkce.verifier", "verifier-1"));
  const origin = new URL(page.url()).origin;

  await signOut.click();
  await page.waitForURL((url) => url.href.startsWith(`${issuer}/protocol/openid-connect/logout`), {
    timeout: 20_000,
  });
  expect(harness.logoutUrls).toHaveLength(1);
  const ended = new URL(harness.logoutUrls[0]);
  expect(ended.searchParams.get("client_id")).toBe(CLIENT_ID);
  expect(ended.searchParams.get("post_logout_redirect_uri")).toBe(`${origin}/`);

  await page.goto("/");
  await expect(page.getByRole("heading", { name: "Sign in" })).toBeVisible({ timeout: 20_000 });
  const storage = await page.evaluate(
    ({ refreshKey, tenantKey }) => ({
      refresh: sessionStorage.getItem(refreshKey),
      verifier: sessionStorage.getItem("conveyor.pkce.verifier"),
      tenant: localStorage.getItem(tenantKey),
    }),
    { refreshKey: REFRESH_KEY, tenantKey: TENANT_KEY },
  );
  expect(storage.refresh).toBeNull();
  expect(storage.verifier).toBeNull();
  expect(storage.tenant).toBeNull();
  await context.close();

  // Dev-cookie mode: the real local server's POST /__dev/logout clears the cookie and the
  // reloaded boot lands on the Sign in screen.
  if (isDevAuth()) {
    const host = new URL(baseURL ?? "http://127.0.0.1:8931").hostname;
    const devContext = await browser.newContext({ baseURL });
    await devContext.addCookies([{ name: "conveyor_dev", value: "alice", domain: host, path: "/" }]);
    const devPage = await devContext.newPage();
    await devPage.goto("/");
    await expect(devPage.getByRole("heading", { name: "Today" })).toBeVisible({ timeout: 20_000 });
    await devPage.getByTestId("sign-out").click();
    await expect(devPage.getByRole("heading", { name: "Sign in" })).toBeVisible({ timeout: 20_000 });
    const cookies = await devContext.cookies(baseURL);
    expect(cookies.find((cookie) => cookie.name === "conveyor_dev")).toBeUndefined();
    await devContext.close();
  }
});

test("@verify=WEB.SUPER.1 a workspace-less platform admin reaches the console without tenant calls", async ({
  browser,
  baseURL,
}) => {
  // Platform admin with zero memberships: /api/me is 200 with an empty membership list and
  // is_super_admin, the console renders the Platform screen without reading the manifest or
  // any tenant-scoped route.
  const issuer = issuerFor(baseURL);
  const admin = await freshPage(browser, baseURL);
  const harness = await installConsole(admin.context, admin.page, issuer, {
    memberships: [],
    superAdmin: true,
  });
  await bootOidc(admin.page, { refresh: "refresh-1" });
  await expect(admin.page.getByRole("heading", { name: "Platform", level: 1 })).toBeVisible({
    timeout: 20_000,
  });
  await expect(admin.page.getByTestId("no-workspace")).toHaveCount(0);
  await expect(admin.page.getByRole("heading", { name: "Sign in" })).toHaveCount(0);
  await admin.page.waitForTimeout(500);

  const apiPaths = harness.requests
    .map((row) => row.path)
    .filter((path) => path.startsWith("/api/"));
  expect(apiPaths).toContain("/api/me");
  expect(apiPaths).toContain("/api/platform/tenants");
  expect(apiPaths.filter((path) => path === "/api/actions" || path.startsWith("/api/actions/"))).toEqual([]);
  expect(apiPaths.filter((path) => path.startsWith("/api/events"))).toEqual([]);
  const allowed = new Set(["/api/me", "/api/platform/tenants"]);
  expect(apiPaths.filter((path) => !allowed.has(path))).toEqual([]);
  expect(harness.meCalls).toHaveLength(1);
  expect(harness.meCalls[0].tenant).toBeNull();
  await admin.context.close();

  // A non-admin principal with zero memberships gets the honest no-workspace panel (never a
  // false SignIn screen), with a working Sign out and no tenant-scoped read.
  const member = await freshPage(browser, baseURL);
  const panelHarness = await installConsole(member.context, member.page, issuer, {
    memberships: [],
    superAdmin: false,
  });
  await bootOidc(member.page, { refresh: "refresh-1" });
  const panel = member.page.getByTestId("no-workspace");
  await expect(panel).toBeVisible({ timeout: 20_000 });
  await expect(panel.getByRole("heading", { name: "No workspace membership" })).toBeVisible();
  await expect(member.page.getByRole("heading", { name: "Sign in" })).toHaveCount(0);
  await expect(member.page.getByTestId("sign-out")).toBeVisible();
  expect(
    panelHarness.requests.filter(
      (row) => row.path === "/api/actions" || row.path.startsWith("/api/actions/"),
    ),
  ).toEqual([]);

  await member.page.getByTestId("sign-out").click();
  await member.page.waitForURL((url) => url.href.startsWith(`${issuer}/protocol/openid-connect/logout`), {
    timeout: 20_000,
  });
  expect(panelHarness.logoutUrls).toHaveLength(1);
  await member.context.close();
});

test("@verify=WEB.SSE.1 the console SSE reconnects after a 401 refresh with Last-Event-ID", async ({
  browser,
  baseURL,
}) => {
  const issuer = issuerFor(baseURL);
  const { context, page } = await freshPage(browser, baseURL);
  // The Today page and the status rail each open one SSE subscription. Only the Today stream
  // (`run,approval,document`) is the subject here; the rail's `tenant` stream stays quiet so
  // the two subscriptions cannot interleave into the assertions.
  const subject = "run,approval,document";
  let subjectCalls = 0;
  const subjectStatuses: number[] = [];
  const harness = await installConsole(context, page, issuer, {
    memberships: [NONAGENTIC],
    events: (row) => {
      if (row.topics !== subject) return { status: 200, body: "" };
      subjectCalls += 1;
      const answer =
        subjectCalls === 1
          ? { status: 200, body: 'id: 7\nevent: stream.live\ndata: {"last_event_id":7}\n\n' }
          : row.bearer === "Bearer access-1"
            ? {
                status: 401,
                body: {
                  type: "unauthorized",
                  status: 401,
                  title: "Unauthorized",
                  detail: "the access token has expired",
                },
              }
            : { status: 200, body: "" };
      subjectStatuses.push(answer.status);
      return answer;
    },
  });

  await bootOidc(page, { refresh: "refresh-1", tenant: NONAGENTIC.tenantId });
  await expect(page.getByTestId("status-rail")).toBeVisible({ timeout: 20_000 });
  await expect
    .poll(() => harness.eventsCalls.filter((row) => row.topics === subject).length, {
      timeout: 30_000,
    })
    .toBeGreaterThanOrEqual(3);

  const calls = harness.eventsCalls.filter((row) => row.topics === subject);
  expect(calls[0].bearer).toBe("Bearer access-1");
  expect(calls[0].lastEventId).toBeNull();
  expect(calls[1].bearer).toBe("Bearer access-1");
  expect(calls[1].lastEventId).toBe("7");
  expect(subjectStatuses[1]).toBe(401);
  expect(calls[2].bearer).toBe("Bearer access-2");
  expect(calls[2].lastEventId).toBe("7");
  expect(subjectStatuses[2]).toBe(200);

  // One boot resume plus one 401 recovery, and the refresh rotated in sessionStorage.
  expect(harness.tokenForms).toHaveLength(2);
  expect(harness.tokenForms[0].get("grant_type")).toBe("refresh_token");
  expect(harness.tokenForms[0].get("refresh_token")).toBe("refresh-1");
  expect(harness.tokenForms[1].get("grant_type")).toBe("refresh_token");
  expect(harness.tokenForms[1].get("refresh_token")).toBe("refresh-2");
  const stored = await page.evaluate((key) => sessionStorage.getItem(key), REFRESH_KEY);
  expect(stored).toBe("refresh-3");
  await context.close();
});
