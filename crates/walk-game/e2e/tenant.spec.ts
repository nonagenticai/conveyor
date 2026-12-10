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

declare global {
  interface Window {
    __walkGame: {
      platform: () => Platform;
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
