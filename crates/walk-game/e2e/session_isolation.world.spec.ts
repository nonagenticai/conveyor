import { expect, test, type Page, type Route } from "@playwright/test";
import { t } from "./timeouts";

// Guest -> sign-in -> workspace change -> sign-out, with replies that arrive late. No answer
// for one session may appear in the next, and the local samples may only ever stand in for a
// guest: never for a denied read, a failed read or a session that expired.
//
// The harness is auth_session.spec.ts's: OIDC mode with a stub issuer, and every `/api`
// request answered here. The issuer's end-session page answers 204, so the browser keeps the
// signed-out game on screen and a late reply still has somewhere to do harm.

type Rect = [number, number, number, number];
type Game = {
  platform(): {
    status: string; tokenInMemory: boolean; manifestCount: number; error: string | null;
    tenant: { id: string } | null; decisions: { title: string }[]; selected: unknown;
  };
  ui(): { nodes: Record<string, Rect>; texts: Record<string, string> };
  destinations(): { open: string | null; reads: { action: string; status: string }[] };
  inventory(): unknown;
};
type Answer = { status?: number; json: unknown };
type Options = {
  grants?: string[];
  /** Answers one action, or returns undefined for the tenant's default rows. */
  action?: (name: string, tenant: string) => Promise<Answer | undefined> | Answer | undefined;
  token?: (call: number) => Promise<Answer> | Answer;
};

const ISSUER = "https://auth.example/realms/conveyor";
const REFRESH_KEY = "conveyor.walk.oidc.refresh";
const TENANT_KEY = "conveyor.walk.tenant";
const ALPHA = { tenant_id: "11111111-1111-4111-8111-111111111111", slug: "alpha", name: "Alpha", role: "owner" };
const BRAVO = { tenant_id: "22222222-2222-4222-8222-222222222222", slug: "bravo", name: "Bravo", role: "owner" };
const GRANTS = ["decisions.list", "portfolios.list", "programmes.list"];
const SAMPLE = "Platform programme";

// A reload leaves a moment with no game on the page yet, so a read waits for one.
const game = async <T>(page: Page, read: "platform" | "ui" | "destinations" | "inventory") =>
  (await page.waitForFunction(read =>
    (window as unknown as { __walkGame?: Record<string, () => unknown> }).__walkGame?.[read]?.(), read)).jsonValue() as Promise<T>;
const platform = (page: Page) => game<ReturnType<Game["platform"]>>(page, "platform");
const ui = (page: Page) => game<ReturnType<Game["ui"]>>(page, "ui");
const destinations = (page: Page) => game<ReturnType<Game["destinations"]>>(page, "destinations");

/** Everything the game currently shows or holds, as one searchable string. */
async function everything(page: Page): Promise<string> {
  return JSON.stringify([
    await platform(page), (await ui(page)).texts, await destinations(page), await game(page, "inventory"),
  ]);
}

/** A reply held until the test lets it go. */
function gate() {
  let release = () => {};
  const wait = new Promise<void>(resolve => { release = resolve; });
  let arrived = 0;
  return { release, arrived: () => arrived, wait: () => { arrived += 1; return wait; } };
}

async function install(page: Page, options: Options = {}) {
  const calls: { path: string; tenant: string }[] = [];
  let tokens = 0;
  const reply = (route: Route, answer: Answer) =>
    // A reply may outlive the test's page; that is the point of holding it.
    route.fulfill({ status: answer.status ?? 200, json: answer.json, headers: { "access-control-allow-origin": "*" } }).catch(() => {});
  await page.route("**/config.json", route =>
    route.fulfill({ json: { issuer: ISSUER, client_id: "conveyor-game", dev_auth: false } }));
  await page.route("https://auth.example/**", async route => {
    if (new URL(route.request().url()).pathname.endsWith("/token")) {
      tokens += 1;
      return reply(route, options.token
        ? await options.token(tokens)
        : { json: { access_token: `access-${tokens}`, refresh_token: `refresh-${tokens + 1}` } });
    }
    return route.fulfill({ status: 204 });
  });
  await page.route("**/api/**", async route => {
    const request = route.request();
    const path = new URL(request.url()).pathname;
    const tenant = request.headers()["x-active-tenant"] ?? "";
    calls.push({ path, tenant });
    const active = [ALPHA, BRAVO].find(row => row.tenant_id === tenant) ?? null;
    if (path === "/api/me") {
      return reply(route, { json: {
        principal: { id: "u-1", subject: "sub-player", display_name: "Player One" },
        active_tenant: active, memberships: [ALPHA, BRAVO],
      } });
    }
    if (path === "/api/actions") {
      return reply(route, { json: { actions: (options.grants ?? GRANTS).map(name => ({ name, version: 1, idempotent: true })) } });
    }
    const name = path.match(/^\/api\/actions\/(.+)\/invocations$/)?.[1];
    const label = active?.name ?? "Nobody";
    if (name) {
      const custom = await options.action?.(name, label);
      if (custom) return reply(route, custom);
      const row = { id: `${label.toLowerCase()}-${name.split(".")[0]}`, name: `${label} record`, title: `${label} decision`, status: "active", version: 1 };
      return reply(route, { json: { output: { items: [row], next_cursor: null } } });
    }
    if (path === "/api/projects") return reply(route, { json: { items: [], next_cursor: null } });
    if (path === "/api/events") return route.fulfill({ contentType: "text/event-stream", body: "" }).catch(() => {});
    return reply(route, { status: 404, json: { type: "not-found", status: 404, title: "Not Found", detail: path } });
  });
  return calls;
}

/** Opens the page as a guest, then signs in by resuming a stored session on reload. */
async function signIn(page: Page) {
  await page.evaluate(([refresh, tenant, id]) => {
    sessionStorage.setItem(refresh, "refresh-1");
    sessionStorage.setItem(tenant, id);
  }, [REFRESH_KEY, TENANT_KEY, ALPHA.tenant_id]);
  await page.reload();
}

async function status(page: Page, wanted: string) {
  await page.waitForFunction(wanted =>
    (window as unknown as { __walkGame?: Game }).__walkGame?.platform?.()?.status === wanted, wanted, { timeout: t(20_000) });
}

async function ready(page: Page, tenant: string) {
  await status(page, "signed-in");
  await expect.poll(async () => {
    const bridge = await platform(page);
    return bridge.tenant?.id === tenant && bridge.manifestCount > 0;
  }, { timeout: t(20_000) }).toBe(true);
}

async function open(page: Page, path: string | null) {
  await page.evaluate(path => { location.hash = `#/floor/5${path === null ? "" : `/dest${path}`}`; }, path);
  await expect.poll(async () => (await destinations(page)).open, { timeout: t(15_000) }).toBe(path);
}

const reads = async (page: Page) => (await destinations(page)).reads.map(read => [read.action, read.status]);

async function press(page: Page, key: string) {
  await expect.poll(async () => (await ui(page)).nodes[key], { message: key, timeout: t(15_000) }).toBeDefined();
  let previous: Rect = (await ui(page)).nodes[key];
  await expect.poll(async () => {
    await page.waitForTimeout(t(100));
    const rect = (await ui(page)).nodes[key];
    const still = rect !== undefined && rect.every((value, index) => value === previous?.[index]);
    previous = rect;
    return still;
  }, { message: `${key} holds still` }).toBe(true);
  const [x, y, w, h] = previous;
  const canvas = (await page.locator("#walk-game-canvas").boundingBox())!;
  await page.mouse.move(canvas.x + x + w / 2, canvas.y + y + h / 2);
  await page.waitForTimeout(t(120));
  await page.mouse.click(canvas.x + x + w / 2, canvas.y + y + h / 2, { delay: 120 });
}

/** Gives a released reply several frames to land, so "nothing changed" means something. */
const lateFrames = (page: Page) => page.waitForTimeout(t(900));

test.use({ viewport: { width: 1440, height: 1080 } });

test("signing in replaces the guest samples and signing out leaves nothing of the tenant", async ({ page }) => {
  test.setTimeout(t(150_000));
  const calls = await install(page);
  await page.goto("/");
  await status(page, "signed-out");
  await open(page, "/portfolio");
  await expect.poll(async () => (await ui(page)).nodes["dest.demo.label"]).toBeDefined();
  expect(await everything(page)).toContain(SAMPLE);
  expect(calls).toEqual([]);

  await signIn(page);
  await ready(page, ALPHA.tenant_id);
  await open(page, "/portfolio");
  await expect.poll(async () => everything(page)).toContain("Alpha record");
  expect(await everything(page)).not.toContain(SAMPLE);
  const signedIn = (await ui(page)).nodes;
  expect(signedIn["hud.demo"]).toBeUndefined();
  expect(signedIn["dest.demo.label"]).toBeUndefined();

  await open(page, null);
  await press(page, "platform.signout");
  await status(page, "signed-out");
  await expect.poll(async () => (await ui(page)).nodes["hud.demo"]).toBeDefined();
  const sent = calls.length;
  await open(page, "/portfolio");
  await expect.poll(async () => everything(page)).toContain(SAMPLE);
  expect(await everything(page)).not.toContain("Alpha");
  expect(calls.length).toBe(sent);
});

test("a workspace change drops the previous workspace's replies that are still in flight", async ({ page }) => {
  test.setTimeout(t(150_000));
  const held = gate();
  await install(page, {
    action: async (_name, tenant) => { if (tenant === "Alpha") await held.wait(); return undefined; },
  });
  await page.goto("/");
  await status(page, "signed-out");
  await signIn(page);
  await ready(page, ALPHA.tenant_id);
  await open(page, "/portfolio");
  await expect.poll(held.arrived).toBeGreaterThan(1);
  await open(page, null);

  await press(page, "platform.tenant.bravo");
  await ready(page, BRAVO.tenant_id);
  await open(page, "/portfolio");
  await expect.poll(async () => everything(page)).toContain("Bravo record");

  held.release();
  await lateFrames(page);
  const after = await everything(page);
  expect(after).not.toContain("Alpha record");
  expect(after).not.toContain("Alpha decision");
  expect((await platform(page)).decisions.map(row => row.title)).toEqual(["Bravo decision"]);
  expect((await ui(page)).nodes["hud.demo"]).toBeUndefined();
});

test("replies and a token renewal that finish after sign-out bring nothing back", async ({ page }) => {
  test.setTimeout(t(150_000));
  const rows = gate();
  const renewal = gate();
  await install(page, {
    action: async name => {
      if (name === "decisions.list") { await rows.wait(); return undefined; }
      // The expired bearer starts a renewal, which is still running when the player leaves.
      return { status: 401, json: { type: "unauthorized", status: 401, title: "Unauthorized", detail: "expired" } };
    },
    token: async call => {
      if (call > 1) await renewal.wait();
      return { json: { access_token: `access-${call}`, refresh_token: `refresh-${call + 1}` } };
    },
  });
  await page.goto("/");
  await status(page, "signed-out");
  await signIn(page);
  await ready(page, ALPHA.tenant_id);
  await expect.poll(rows.arrived).toBeGreaterThan(0);
  await expect.poll(renewal.arrived, { timeout: t(20_000) }).toBeGreaterThan(0);

  await press(page, "platform.signout");
  await status(page, "signed-out");
  rows.release();
  renewal.release();
  await lateFrames(page);

  const bridge = await platform(page);
  expect(bridge.status).toBe("signed-out");
  expect(bridge.tokenInMemory).toBe(false);
  expect(bridge.decisions).toEqual([]);
  expect(bridge.manifestCount).toBe(0);
  expect(await page.evaluate(key => sessionStorage.getItem(key), REFRESH_KEY)).toBeNull();
  expect(await everything(page)).not.toContain("Alpha");
});

test("a denied or failed tenant read never shows a sample", async ({ page }) => {
  test.setTimeout(t(120_000));
  await install(page, {
    grants: ["programmes.list"],
    action: () => ({ status: 500, json: { type: "internal", status: 500, title: "Failed", detail: "the store is down" } }),
  });
  await page.goto("/");
  await status(page, "signed-out");
  await signIn(page);
  await ready(page, ALPHA.tenant_id);
  await open(page, "/portfolio");
  await expect.poll(async () => (await reads(page)).slice(0, 2), { timeout: t(15_000) })
    .toEqual([["portfolios.list", "denied"], ["programmes.list", "error"]]);
  const shown = await ui(page);
  expect(shown.nodes["dest.demo.label"]).toBeUndefined();
  expect(shown.nodes["hud.demo"]).toBeUndefined();
  expect(await everything(page)).not.toContain(SAMPLE);
});

test("an expired session says so instead of turning into the guest tour", async ({ page }) => {
  test.setTimeout(t(120_000));
  await install(page, {
    action: () => ({ status: 401, json: { type: "unauthorized", status: 401, title: "Unauthorized", detail: "expired" } }),
    token: call => call === 1
      ? { json: { access_token: "access-1", refresh_token: "refresh-2" } }
      : { status: 400, json: { error: "invalid_grant" } },
  });
  await page.goto("/");
  await status(page, "signed-out");
  await signIn(page);
  await expect.poll(async () => (await platform(page)).error ?? "", { timeout: t(30_000) }).toContain("expired");
  await status(page, "signed-out");
  await open(page, "/portfolio");
  await expect.poll(async () => (await ui(page)).texts["dest.gate.error"] ?? "").toContain("expired");
  const shown = await ui(page);
  expect(shown.nodes["hud.demo"]).toBeUndefined();
  expect(shown.nodes["dest.demo.label"]).toBeUndefined();
  expect(await everything(page)).not.toContain(SAMPLE);
});
