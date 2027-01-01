import { expect, test, type Page } from "@playwright/test";
import { readCount } from "./catalogue";
import { placement } from "./panel";
import { t } from "./timeouts";

// Issue #2390: the knowledge floor's lesson loop (GEMBA-WALK wave 2). The manifest is the
// contract — a granted action draws a control and an ungranted one draws nothing and calls
// nothing. The lesson controls open with an empty `initial`, and the signed-out demo models
// none of them, so opening the floor draws no lesson control and stays off `/api`.
//
//   @verify=W2.2 lessons.propose describes and submits its form's input
//   @verify=W2.3 an ungranted lesson action draws nothing
//   @verify=W2.4 the signed-out demo refuses the lesson actions honestly
//
// The harness is jobs.spec.ts's and wave1.spec.ts's: the dev sign-in through the panel,
// `/api/me` and `/api/actions` answered here so the manifest can be produced exactly, a click
// sent only after the panel's rectangles settle, and a control scrolled into the panel's
// visible band before it is clicked. No request reaches the real server: every read and
// invocation the screen issues is mocked, and every request is recorded.
//
// The action surface's keys (fixed by the renderer's contract):
//   screen action button       dest.action.<slug>
//   action field / submit      dest.action.<slug>.<field> / dest.action.<slug>.submit
// where <slug> is the action with every non-alphanumeric character replaced by `-`.

type Rect = [number, number, number, number];

type Platform = {
  status: "booting" | "signed-out" | "tenant-required" | "signed-in" | "error";
  manifestCount: number;
};

type ReadStatus = "idle" | "loading" | "ready" | "denied" | "error";

type ScreenRead = { action: string; status: ReadStatus; rows: number; error: string | null };

type ActionState = {
  action: string;
  state: "loading" | "ready" | "error";
  outcome: string | null;
};

type DestinationState = {
  open: string | null;
  path: string | null;
  title: string | null;
  level: number | null;
  reads: ScreenRead[];
  action: ActionState | null;
  write: unknown;
  writes: number;
};

/** One issued request, recorded before any route answered it. */
type Recorded = { method: string; url: string; pathname: string; body: string | null };

declare global {
  interface Window {
    __walkGame: {
      platform: () => Platform;
      destinations: () => DestinationState;
      ui: () => { nodes: Record<string, Rect> };
    };
  }
}

// `/knowledge` is catalog level 1 and reads one action: capabilities.list (0).
const KNOWLEDGE_PATH = "/knowledge";
const KNOWLEDGE_HASH = "#/floor/1/dest/knowledge";
const KNOWLEDGE_READS = ["capabilities.list"] as const;

const TENANT = {
  id: "11111111-1111-4111-8111-111111111111",
  slug: "nonagentic",
  name: "Nonagentic",
  role: "owner",
};

/** Records every request the page issues, whatever route answers it. */
function record(page: Page): Recorded[] {
  const rows: Recorded[] = [];
  page.on("request", (request) => {
    rows.push({
      method: request.method(),
      url: request.url(),
      pathname: new URL(request.url()).pathname,
      body: request.postData(),
    });
  });
  return rows;
}

/**
 * Answers `/api/me` the way the server does: the active tenant is the one the request named
 * (`x-active-tenant`); a boot without it lists the membership and the client picks it (TENANT.3).
 */
async function mockMe(page: Page): Promise<void> {
  await page.route("**/api/me", async (route) => {
    const sent = route.request().headers()["x-active-tenant"];
    const active = sent === TENANT.id ? TENANT : null;
    const view = (row: typeof TENANT) => ({
      tenant_id: row.id,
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
          subject: "sub-wave2-actions",
          display_name: "Knowledge Player",
          email: null,
        },
        active_tenant: active === null ? null : view(active),
        memberships: [view(TENANT)],
        is_super_admin: false,
      }),
    });
  });
}

function actionEntry(name: string) {
  return {
    name,
    version: 1,
    kind: "internal",
    spec_hash: "0".repeat(64),
    scopes: ["actions:read"],
    idempotent: true,
    timeout_ms: 30000,
  };
}

/** Answers the manifest with exactly the granted actions: the manifest is the contract. */
async function mockManifest(page: Page, names: readonly string[]): Promise<void> {
  await page.route("**/api/actions", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        actions: names.map(actionEntry),
        generated_at: new Date().toISOString(),
      }),
    });
  });
}

/** Answers one read invocation with the given rows. */
async function mockRead(
  page: Page,
  action: string,
  items: Record<string, unknown>[],
): Promise<void> {
  await page.route(`**/api/actions/${action}/invocations`, async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items } }),
    });
  });
}

/** Answers `actions.describe` with a form schema (the action contract's own describe). */
async function mockDescribe(page: Page, schema: Record<string, unknown>): Promise<void> {
  await page.route("**/api/actions/actions.describe/invocations", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { input: schema } }),
    });
  });
}

/** Answers one action's invocation with a successful output. */
async function mockInvocation(page: Page, action: string): Promise<void> {
  await page.route(`**/api/actions/${action}/invocations`, async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { id: `${action}-e2e` } }),
    });
  });
}

function invocation(recorded: Recorded[], action: string): Recorded | undefined {
  return recorded.find((row) => row.pathname === `/api/actions/${action}/invocations`);
}

function bodyOf(row: Recorded): Record<string, unknown> {
  return JSON.parse(row.body ?? "{}") as Record<string, unknown>;
}

async function platform(page: Page): Promise<Platform> {
  return page.evaluate(() => window.__walkGame.platform());
}

async function destinationsState(page: Page): Promise<DestinationState> {
  return page.evaluate(() => window.__walkGame.destinations());
}

async function uiNodes(page: Page): Promise<Record<string, Rect>> {
  return page.evaluate(() => window.__walkGame.ui().nodes);
}

async function waitForBridge(page: Page): Promise<void> {
  await page.waitForFunction(
    () => {
      const game = window.__walkGame;
      if (game?.platform === undefined) return false;
      const status = game.platform().status;
      return (
        status === "signed-out" ||
        status === "tenant-required" ||
        status === "signed-in" ||
        status === "error"
      );
    },
    undefined,
    { timeout: t(20_000) },
  );
}

/** The dev sign-in through the panel's own button (the dev cookie, then the reload). */
async function signedIn(page: Page): Promise<void> {
  await waitForBridge(page);
  const status = (await platform(page)).status;
  if (status === "signed-in") return;
  const rect = await waitForKey(page, "platform.signin");
  await clickRect(page, rect);
  await page.waitForFunction(
    () => {
      // Signing in navigates: the predicate runs against the outgoing document for a moment,
      // where `__walkGame` does not exist yet. Returning false polls; throwing aborts the wait.
      const bridge = window.__walkGame?.platform();
      return bridge !== undefined && bridge.status === "signed-in" && bridge.manifestCount > 0;
    },
    undefined,
    { timeout: t(20_000) },
  );
}

async function waitForKey(page: Page, key: string): Promise<Rect> {
  await page.waitForFunction(
    (name) => window.__walkGame.ui().nodes[name] !== undefined,
    key,
    { timeout: t(10_000) },
  );
  return page.evaluate((name) => window.__walkGame.ui().nodes[name], key);
}

async function waitForNode(page: Page, key: string): Promise<void> {
  await page.waitForFunction(
    (name) => window.__walkGame?.ui?.()?.nodes?.[name] !== undefined,
    key,
    { timeout: t(10_000) },
  );
}

async function clickRect(page: Page, rect: Rect): Promise<void> {
  const [x, y, width, height] = rect;
  const canvas = await page.locator("#walk-game-canvas").boundingBox();
  expect(canvas).not.toBeNull();
  const pointX = canvas!.x + x + width / 2;
  const pointY = canvas!.y + y + height / 2;
  // A rect that does not fit the viewport is a coordinate-space defect, never a click to send.
  if (
    pointX < canvas!.x ||
    pointX >= canvas!.x + canvas!.width ||
    pointY < canvas!.y ||
    pointY >= canvas!.y + canvas!.height
  ) {
    throw new Error(
      `refusing a click outside the canvas: rect=${JSON.stringify(rect)} point=(${pointX},${pointY}) ` +
        `canvas=(${canvas!.x},${canvas!.y},${canvas!.width},${canvas!.height})`,
    );
  }
  await page.mouse.move(pointX, pointY);
  await page.waitForTimeout(t(120));
  await page.mouse.down();
  await page.waitForTimeout(t(120));
  await page.mouse.up();
}

/**
 * Brings a keyed control into the panel's visible band. The panel scrolls (it is a
 * `ScrollArea`); a control below the fold has a computed rectangle, but a pointer at that
 * rectangle lands outside the clip and is lost. Wheel over the panel's own gutter.
 */
async function ensureVisible(page: Page, key: string): Promise<Rect> {
  const canvas = await page.locator("#walk-game-canvas").boundingBox();
  expect(canvas).not.toBeNull();
  for (let attempt = 0; attempt < 12; attempt++) {
    const { rect, top: band } = await placement(page, key, { edge: 64, timeout: t(10_000) });
    const top = rect[1];
    const bottom = rect[1] + rect[3];
    if (top >= band && bottom <= canvas!.height - 8) return rect;
    const delta =
      bottom > canvas!.height - 8
        ? Math.min(bottom - (canvas!.height - 60), 360)
        : -Math.min(band - top + 40, 360);
    await page.mouse.move(canvas!.x + 40, canvas!.y + canvas!.height / 2);
    await page.mouse.wheel(0, delta);
    await page.waitForTimeout(t(120));
  }
  return waitForKey(page, key);
}

async function clickKey(page: Page, key: string): Promise<void> {
  let rect = await ensureVisible(page, key);
  // The re-laid panel republishes its rectangles for a frame or two; a rect read mid-relayout
  // is the P4/P5 lesson: hold the click until two consecutive reads agree.
  for (let attempt = 0; attempt < 8; attempt += 1) {
    await page.waitForTimeout(t(80));
    const next = await waitForKey(page, key);
    if (next.every((value, index) => value === rect[index])) break;
    rect = next;
  }
  await clickRect(page, rect);
}

/** Types into a keyed field (the widget's own editing contract). */
async function typeInto(page: Page, key: string, text: string): Promise<void> {
  await clickKey(page, key);
  await page.keyboard.type(text);
}

/** Opens a destination by the fragment the bridge listens to (as destinations.spec.ts does). */
async function openScreen(page: Page, hash: string, want: string): Promise<void> {
  await page.evaluate((target) => {
    window.location.hash = target;
  }, hash);
  await page.waitForFunction(
    (path) => window.__walkGame?.destinations?.()?.open === path,
    want,
    { timeout: t(20_000) },
  );
}

/** Waits for the screen's reads to settle (any terminal state) and returns the model. */
async function settle(page: Page, want: string, count: number): Promise<DestinationState> {
  await page.waitForFunction(
    ({ path, reads }) => {
      const state = window.__walkGame?.destinations?.();
      return (
        state !== undefined &&
        state.open === path &&
        state.reads.length === reads &&
        state.reads.every((read) => read.status !== "idle" && read.status !== "loading")
      );
    },
    { path: want, reads: count },
    { timeout: t(90_000) },
  );
  return destinationsState(page);
}

test("@verify=W2.2 lessons.propose describes and submits its form's input", async ({ page }) => {
  test.setTimeout(t(180_000));
  const recorded = record(page);
  await mockMe(page);
  await mockManifest(page, [...KNOWLEDGE_READS, "lessons.propose"]);
  await mockRead(page, "capabilities.list", [
    { id: "cap-1", key: "content", name: "Content", status: "active" },
  ]);
  await mockDescribe(page, {
    type: "object",
    properties: { title: { type: "string" } },
    required: ["title"],
  });
  await mockInvocation(page, "lessons.propose");

  await page.goto("/");
  await signedIn(page);
  await openScreen(page, KNOWLEDGE_HASH, KNOWLEDGE_PATH);
  await settle(page, KNOWLEDGE_PATH, readCount(KNOWLEDGE_PATH));

  await clickKey(page, "dest.action.lessons-propose");
  await waitForNode(page, "dest.action.lessons-propose.title");
  await page.waitForFunction(
    () => {
      const action = window.__walkGame?.destinations?.()?.action;
      return action?.action === "lessons.propose" && action.state === "ready";
    },
    undefined,
    { timeout: t(20_000) },
  );
  await typeInto(page, "dest.action.lessons-propose.title", "A learned lesson");
  await clickKey(page, "dest.action.lessons-propose.submit");

  // The form is described by the action contract under the action's own name.
  expect(
    recorded.some(
      (row) =>
        row.pathname === "/api/actions/actions.describe/invocations" &&
        (row.body ?? "").includes("lessons.propose"),
    ),
    "the form is described under the action's own name",
  ).toBe(true);
  await expect
    .poll(
      () => recorded.some((row) => row.pathname === "/api/actions/lessons.propose/invocations"),
      { timeout: t(20_000) },
    )
    .toBe(true);
  const sent = invocation(recorded, "lessons.propose");
  expect(sent, "the propose must reach the action contract").toBeTruthy();
  const body = bodyOf(sent!) as { input?: { title?: string } };
  expect(body.input?.title, "the form carries the typed lesson title").toBe("A learned lesson");
});

test("@verify=W2.3 an ungranted lesson action draws nothing", async ({ page }) => {
  test.setTimeout(t(180_000));
  // The manifest grants the read, lessons.propose and lessons.review — never lessons.promote.
  const recorded = record(page);
  await mockMe(page);
  await mockManifest(page, [...KNOWLEDGE_READS, "lessons.propose", "lessons.review"]);
  await mockRead(page, "capabilities.list", [
    { id: "cap-1", key: "content", name: "Content", status: "active" },
  ]);

  await page.goto("/");
  await signedIn(page);
  await openScreen(page, KNOWLEDGE_HASH, KNOWLEDGE_PATH);
  await settle(page, KNOWLEDGE_PATH, readCount(KNOWLEDGE_PATH));

  await waitForNode(page, "dest.action.lessons-propose");
  const nodes = await uiNodes(page);
  // The ungranted action's control is absent, not disabled: the manifest is the contract.
  expect(
    nodes["dest.action.lessons-promote"],
    "an ungranted action draws no control",
  ).toBeUndefined();
  // And it issues neither a describe nor an invoke — in the URL or in any request body.
  expect(
    recorded.some(
      (row) =>
        row.url.includes("lessons.promote") || (row.body ?? "").includes("lessons.promote"),
    ),
    "an ungranted action issues no describe/invoke",
  ).toBe(false);
});

test("@verify=W2.4 the signed-out demo refuses the lesson actions honestly", async ({ page }) => {
  test.setTimeout(t(180_000));
  // No mocks and a fresh context: a signed-out visitor's tour must never touch `/api`.
  const apiRequests: string[] = [];
  page.on("request", (request) => {
    if (request.url().includes("/api/")) apiRequests.push(request.url());
  });

  await page.goto("/");
  await page.waitForFunction(
    () => window.__walkGame?.platform?.()?.status === "signed-out",
    undefined,
    { timeout: t(20_000) },
  );
  await openScreen(page, KNOWLEDGE_HASH, KNOWLEDGE_PATH);
  await waitForNode(page, "dest.demo.label");
  await settle(page, KNOWLEDGE_PATH, readCount(KNOWLEDGE_PATH));

  // The demo models only job_releases.publish, decisions.create, decisions.update and
  // runs.create; none of the three lesson controls is drawn, and the tour stays off `/api`.
  const nodes = await uiNodes(page);
  for (const key of [
    "dest.action.lessons-propose",
    "dest.action.lessons-review",
    "dest.action.lessons-promote",
  ]) {
    expect(nodes[key], `the demo does not model ${key}`).toBeUndefined();
  }
  expect(apiRequests, "the signed-out demo never calls /api").toHaveLength(0);
});
