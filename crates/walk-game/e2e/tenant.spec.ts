import { expect, test, type Page } from "@playwright/test";
import { t } from "./timeouts";

// Issue #1546: a signed-in player who belongs to more than one tenant chooses before any
// tenant-scoped call. The measured failure (owner's console, 2026-12-04T16:45Z): `/api/me`
// answered 200 with two memberships and no active tenant, the platform then called
// `GET /api/actions` with no `x-active-tenant`, and the server — which never guesses a tenant —
// refused with 400 `active_tenant_required`.
//
//   @verify=TENANT.1 a multi-tenant sign-in asks before it reads
//   @verify=TENANT.2 choosing a tenant names it on every call
//   @verify=TENANT.3 a single-membership sign-in still picks automatically
//
// The harness is `platform.spec.ts`'s: the real dev sign-in through the panel (the dev cookie),
// then `/api/me` and `/api/actions` are answered by this spec so the multi-membership bootstrap
// can be produced exactly as the server produces it.

type Rect = [number, number, number, number];

type Membership = { tenantId: string; slug: string; name: string; role: string };

type Platform = {
  status: "booting" | "signed-out" | "tenant-required" | "signed-in" | "error";
  tenant: { id: string; slug: string } | null;
  memberships: { id: string; slug: string; name: string; role: string }[];
  manifestCount: number;
};

type Captured = { method: string; pathname: string; tenant: string | null };

type ReadStatus = "idle" | "loading" | "ready" | "denied" | "error";

type ScreenRead = { action: string; status: ReadStatus; rows: number; error: string | null };

/** The destination panel's published state, the subset the gate scenarios read. */
type DestinationState = {
  open: string | null;
  path: string | null;
  title: string | null;
  level: number | null;
  reads: ScreenRead[];
  write: { action: string; state: string } | null;
  writes: number;
};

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

/**
 * Answers `/api/me` the way the server does: the active tenant is the one the request named
 * (`x-active-tenant`), and the memberships are always the caller's rows. The game's automatic
 * single-membership pick re-reads with the header set, so this mirrors that round trip.
 */
async function mockMe(page: Page, memberships: Membership[]): Promise<void> {
  await page.route("**/api/me", async (route) => {
    const sent = route.request().headers()["x-active-tenant"];
    const active = memberships.find((row) => row.tenantId === sent) ?? null;
    const view = (row: Membership) => ({
      tenant_id: row.tenantId,
      slug: row.slug,
      name: row.name,
      role: row.role,
    });
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        principal: {
          id: "u-1",
          subject: "sub-multi",
          display_name: "Multi Tenant",
          email: null,
        },
        active_tenant: active === null ? null : view(active),
        memberships: memberships.map(view),
        is_super_admin: false,
      }),
    });
  });
}

/** Answers the manifest and the read model, recording every `/api/actions` request. */
async function mockActions(page: Page, captured: Captured[]): Promise<void> {
  await page.route("**/api/actions/decisions.list/invocations", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items: [] } }),
    });
  });
  await page.route("**/api/actions", async (route) => {
    const request = route.request();
    captured.push({
      method: request.method(),
      pathname: "/api/actions",
      tenant: request.headers()["x-active-tenant"] ?? null,
    });
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        actions: [
          {
            name: "actions.describe",
            version: 1,
            kind: "internal",
            spec_hash: "0000000000000000000000000000000000000000000000000000000000000000",
            scopes: ["actions:read"],
            idempotent: true,
            timeout_ms: 30000,
          },
        ],
        generated_at: new Date().toISOString(),
      }),
    });
  });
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

/** Waits for a keyed control's rectangle to settle, then clicks it (the P4/P5 lesson). */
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

/** The dev sign-in through the panel's own button (the dev cookie, then the reload). */
async function signIn(page: Page): Promise<void> {
  await waitForStatus(page, "signed-out");
  await clickKey(page, "platform.signin");
}

/** Reads the destination panel's published state. */
async function destinationState(page: Page): Promise<DestinationState> {
  return page.evaluate(() => window.__walkGame.destinations());
}

/** Reads the canvas nodes the panel currently draws. */
async function uiNodes(page: Page): Promise<Record<string, Rect>> {
  return page.evaluate(() => window.__walkGame.ui().nodes);
}

/** Opens a catalog screen by fragment, exactly as destinations.spec.ts's `openScreen` does. */
async function openDestination(page: Page, path: string, level: number): Promise<void> {
  await page.evaluate(
    ({ target, floor }) => {
      window.location.hash = `#/floor/${floor}/dest${target}`;
    },
    { target: path, floor: level },
  );
  await page.waitForFunction(
    (want) => window.__walkGame?.destinations?.()?.open === want,
    path,
    { timeout: t(20_000) },
  );
}

/** Waits for a keyed canvas control to exist (assert-only; `clickKey` also clicks it). */
async function waitForNode(page: Page, key: string): Promise<void> {
  await page.waitForFunction(
    (name) => window.__walkGame?.ui?.()?.nodes?.[name] !== undefined,
    key,
    { timeout: t(10_000) },
  );
}

// The `/jobs` screen (catalog level 2): three reads and one write.
const JOB_READS = ["job_catalogue.list", "job_releases.list", "job_bindings.list"] as const;

function actionEntry(name: string) {
  return {
    name,
    version: 1,
    kind: "internal",
    spec_hash: "0000000000000000000000000000000000000000000000000000000000000000",
    scopes: ["actions:read"],
    idempotent: true,
    timeout_ms: 30000,
  };
}

/**
 * Answers the `/jobs` screen: each of its three reads with an empty item list, and a manifest
 * that grants exactly those reads (never the write). Every `/api/actions` request is recorded.
 */
async function mockJobScreen(page: Page, captured: Captured[]): Promise<void> {
  for (const name of JOB_READS) {
    await page.route(`**/api/actions/${name}/invocations`, async (route) => {
      await route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ output: { items: [] } }),
      });
    });
  }
  await page.route("**/api/actions", async (route) => {
    const request = route.request();
    captured.push({
      method: request.method(),
      pathname: "/api/actions",
      tenant: request.headers()["x-active-tenant"] ?? null,
    });
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        actions: JOB_READS.map(actionEntry),
        generated_at: new Date().toISOString(),
      }),
    });
  });
}

declare global {
  interface Window {
    __walkGame: {
      platform: () => Platform;
      destinations: () => DestinationState;
      ui: () => { nodes: Record<string, Rect> };
    };
  }
}

test("@verify=TENANT.1 a multi-tenant sign-in asks before it reads", async ({ page }) => {
  const captured: Captured[] = [];
  await mockMe(page, [NONAGENTIC, DEMO]);
  await mockActions(page, captured);

  await page.goto("/");
  await signIn(page);
  await waitForStatus(page, "tenant-required");

  const bridge = await platform(page);
  expect(bridge.memberships.map((row) => row.slug)).toEqual(["nonagentic", "demo"]);
  expect(bridge.tenant).toBeNull();
  expect(bridge.manifestCount).toBe(0);
  // The measured failure: no tenant-scoped request before the choice.
  expect(captured).toHaveLength(0);
  // The chooser is on screen, one keyed button per membership.
  await page.waitForFunction(
    () =>
      window.__walkGame.ui().nodes["platform.tenant.nonagentic"] !== undefined &&
      window.__walkGame.ui().nodes["platform.tenant.demo"] !== undefined,
  );
});

test("@verify=TENANT.2 choosing a tenant names it on every call", async ({ page }) => {
  const captured: Captured[] = [];
  await mockMe(page, [NONAGENTIC, DEMO]);
  await mockActions(page, captured);

  await page.goto("/");
  await signIn(page);
  await waitForStatus(page, "tenant-required");
  await clickKey(page, "platform.tenant.demo");

  await page.waitForFunction(() => {
    const bridge = window.__walkGame?.platform?.();
    return bridge !== undefined && bridge.status === "signed-in" && bridge.manifestCount > 0;
  });

  const bridge = await platform(page);
  expect(bridge.tenant?.id).toBe(DEMO.tenantId);
  expect(bridge.memberships).toHaveLength(2);
  const manifests = captured.filter((row) => row.pathname === "/api/actions");
  expect(manifests).toHaveLength(1);
  expect(manifests[0].tenant).toBe(DEMO.tenantId);
});

test("@verify=TENANT.3 a single-membership sign-in still picks automatically", async ({ page }) => {
  const captured: Captured[] = [];
  await mockMe(page, [NONAGENTIC]);
  await mockActions(page, captured);

  await page.goto("/");
  await signIn(page);
  await waitForStatus(page, "signed-in");
  await page.waitForFunction(
    () => (window.__walkGame?.platform?.()?.manifestCount ?? 0) > 0,
  );

  const bridge = await platform(page);
  expect(bridge.tenant?.id).toBe(NONAGENTIC.tenantId);
  expect(captured).toHaveLength(1);
  expect(captured[0].tenant).toBe(NONAGENTIC.tenantId);
});

// The GATE scenarios: the destination panel's own session gate. Opening `/jobs` (catalog level
// 2, three reads and one write) while the platform is not live must issue no tenant-scoped read;
// the panel offers one way forward per state and the manifest is the contract.

test("@verify=GATE.1 a signed-out destination offers one way in and no API traffic", async ({
  page,
}) => {
  test.setTimeout(t(120_000));
  const apiRequests: string[] = [];
  page.on("request", (request) => {
    if (request.url().includes("/api/")) apiRequests.push(request.url());
  });

  await page.goto("/");
  await waitForStatus(page, "signed-out");
  await openDestination(page, "/jobs", 2);
  await waitForNode(page, "dest.signin");
  // #2265 makes the signed-out screen a labelled demo: the CTA stays, the rows come from the
  // in-memory store, and nothing is requested. (The old "no control, nothing drawn" gate is
  // kept in `screen.rs` for a build without demo data; it is unreachable here.)
  await waitForNode(page, "dest.demo.label");
  await waitForNode(page, "dest.write");

  const nodes = await uiNodes(page);
  expect(nodes["dest.signin"]).toBeDefined();
  expect(nodes["dest.demo.label"]).toBeDefined();
  expect(nodes["dest.read.0"]).toBeDefined();
  expect(nodes["dest.read.1"]).toBeDefined();
  expect(nodes["dest.read.2"]).toBeDefined();
  expect(nodes["dest.write"]).toBeDefined();

  // The model is the demo store: one entry per read, each ready, and no request at all.
  const state = await destinationState(page);
  expect(state.reads).toHaveLength(3);
  expect(state.reads.every((read) => read.status === "ready")).toBe(true);
  expect(state.reads.some((read) => read.rows > 0)).toBe(true);
  expect(apiRequests).toHaveLength(0);
});

test("@verify=GATE.2 a multi-tenant destination asks before its manifest", async ({ page }) => {
  test.setTimeout(t(120_000));
  const captured: Captured[] = [];
  await mockMe(page, [NONAGENTIC, DEMO]);
  await mockJobScreen(page, captured);

  await page.goto("/");
  await signIn(page);
  await waitForStatus(page, "tenant-required");
  await openDestination(page, "/jobs", 2);

  await waitForNode(page, "dest.gate.tenant");
  await waitForNode(page, "dest.tenant.nonagentic");
  await waitForNode(page, "dest.tenant.demo");
  // The gate holds: no manifest is read before the tenant is chosen.
  expect(captured).toHaveLength(0);

  await clickKey(page, "dest.tenant.demo");
  await page.waitForFunction(
    () => {
      const bridge = window.__walkGame?.platform?.();
      return bridge !== undefined && bridge.status === "signed-in" && bridge.manifestCount > 0;
    },
    undefined,
    { timeout: t(20_000) },
  );

  // The screen's three reads reach a settled state, never idle/loading.
  await page.waitForFunction(
    () => {
      const state = window.__walkGame?.destinations?.();
      return (
        state !== undefined &&
        state.reads.length === 3 &&
        state.reads.every((read) => read.status !== "idle" && read.status !== "loading")
      );
    },
    undefined,
    { timeout: t(90_000) },
  );

  const bridge = await platform(page);
  expect(bridge.tenant?.id).toBe(DEMO.tenantId);
  const manifests = captured.filter((row) => row.pathname === "/api/actions");
  expect(manifests).toHaveLength(1);
  expect(manifests[0].tenant).toBe(DEMO.tenantId);
});

test("@verify=GATE.3 a failed session read is an error, not a denial", async ({ page }) => {
  test.setTimeout(t(120_000));
  await page.route("**/api/me", async (route) => {
    await route.fulfill({
      status: 500,
      contentType: "application/json",
      body: JSON.stringify({ error: "session read failed" }),
    });
  });

  await page.goto("/");
  // A credential-less boot never calls /api/me (it would be a 401 the player did nothing to
  // cause), so the 500 is only reachable once the dev cookie exists: sign in first.
  await signIn(page);
  await waitForStatus(page, "error");
  await openDestination(page, "/jobs", 2);
  await waitForNode(page, "dest.retry");
  await waitForNode(page, "dest.gate.error");

  const nodes = await uiNodes(page);
  expect(nodes["dest.retry"]).toBeDefined();
  expect(nodes["dest.gate.error"]).toBeDefined();
  expect(nodes["dest.read.0"]).toBeUndefined();
  expect(nodes["dest.write"]).toBeUndefined();
  const bridge = await platform(page);
  expect(bridge.status).toBe("error");
});

test("@verify=GATE.4 a signed-in session with no actions says so once", async ({ page }) => {
  test.setTimeout(t(120_000));
  await page.route("**/api/actions", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ actions: [], generated_at: new Date().toISOString() }),
    });
  });

  await page.goto("/");
  await signIn(page);
  await waitForStatus(page, "signed-in");

  const bridge = await platform(page);
  expect(bridge.manifestCount).toBe(0);

  await openDestination(page, "/jobs", 2);
  await waitForNode(page, "dest.gate.empty");
  const nodes = await uiNodes(page);
  expect(nodes["dest.gate.empty"]).toBeDefined();
  expect(nodes["dest.read.0"]).toBeUndefined();
  expect(nodes["dest.write"]).toBeUndefined();
  const state = await destinationState(page);
  expect(state.write).toBeNull();
});

test("@verify=GATE.5 a failed manifest after the tenant choice is an error", async ({ page }) => {
  test.setTimeout(t(120_000));
  await mockMe(page, [NONAGENTIC, DEMO]);
  await page.route("**/api/actions", async (route) => {
    await route.fulfill({
      status: 403,
      contentType: "application/json",
      body: JSON.stringify({ error: "forbidden" }),
    });
  });

  await page.goto("/");
  await signIn(page);
  await waitForStatus(page, "tenant-required");
  await openDestination(page, "/jobs", 2);
  await clickKey(page, "dest.tenant.demo");
  await waitForStatus(page, "error");
  await waitForNode(page, "dest.retry");
  await waitForNode(page, "dest.gate.error");

  const nodes = await uiNodes(page);
  expect(nodes["dest.retry"]).toBeDefined();
  expect(nodes["dest.gate.error"]).toBeDefined();
  expect(nodes["dest.read.0"]).toBeUndefined();
  expect(nodes["dest.write"]).toBeUndefined();
  const bridge = await platform(page);
  expect(bridge.status).toBe("error");
  expect(bridge.status).not.toBe("signed-in");
});

test("@verify=GATE.6 a 401 with a credential is readable", async ({ page }) => {
  test.setTimeout(t(120_000));
  await page.goto("/");
  await signIn(page);
  // The dev cookie is established; the session read now refuses with a credential present.
  await waitForStatus(page, "signed-in");
  await page.route("**/api/me", async (route) => {
    await route.fulfill({
      status: 401,
      contentType: "application/json",
      body: JSON.stringify({ error: "unauthorized" }),
    });
  });
  await page.reload();
  await waitForStatus(page, "error");
  await openDestination(page, "/jobs", 2);
  await waitForNode(page, "dest.retry");
  await waitForNode(page, "dest.gate.error");

  // Same Error state as GATE.3: the model records the screen's reads as denied, but the panel
  // draws neither the read nor the write block — only the retry control.
  const nodes = await uiNodes(page);
  expect(nodes["dest.retry"]).toBeDefined();
  expect(nodes["dest.gate.error"]).toBeDefined();
  expect(nodes["dest.read.0"]).toBeUndefined();
  expect(nodes["dest.write"]).toBeUndefined();
  const bridge = await platform(page);
  expect(bridge.status).toBe("error");
});
