import { readFileSync } from "node:fs";
import { expect, test, type Page } from "@playwright/test";
import { t } from "./timeouts";
import { pinned } from "./fixture";

/** How many reads the shipped catalog declares for a screen (`data/screens.json`). */
function catalogReads(path: string): number {
  const { screens } = JSON.parse(
    readFileSync(new URL("../data/screens.json", import.meta.url), "utf8"),
  ) as { screens: { path: string; reads: unknown[] }[] };
  return screens.find((screen) => screen.path === path)!.reads.length;
}

// Issue #2381: the design room's action surface (GEMBA-WALK wave 1). The manifest is the
// contract — a granted action draws a control and an ungranted one draws nothing and calls
// nothing. A detail route's control carries its path parameter, and the model-views read's
// per-row Generate carries the view row's own id. The signed-out demo models none of the design
// actions, so opening the room draws no design control and stays off `/api`.
//
//   @verify=W1.2 models.validate submits with the route's model id
//   @verify=W1.3 model_views.generate carries the view row's id
//   @verify=W1.4 an ungranted design action draws nothing
//   @verify=W1.5 the signed-out demo refuses the design actions honestly
//
// The harness is jobs.spec.ts's: the dev sign-in through the panel, `/api/me` and `/api/actions`
// answered here so the manifest can be produced exactly, a click sent only after the panel's
// rectangles settle, and a control scrolled into the panel's visible band before it is clicked.
// No request reaches the real server: every read and invocation the screen issues is mocked,
// and every request is recorded.
//
// The action surface's keys (fixed by the renderer's contract):
//   screen action button       dest.action.<slug>
//   action field / submit      dest.action.<slug>.<field> / dest.action.<slug>.submit
//   table row-action button    dest.row.<read_index>.<cell_index>.<row_index>.<slug>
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
type Recorded = {
  method: string;
  url: string;
  pathname: string;
  body: string | null;
  ifMatch: string | null;
};

declare global {
  interface Window {
    __walkGame: {
      platform: () => Platform;
      destinations: () => DestinationState;
      ui: () => { nodes: Record<string, Rect> };
    };
  }
}

// `/design/models/:model_id` is catalog level 1 and reads two actions in this order:
// models.get (0), model_views.list (1). The views table is read index 1. The destinations state
// publishes the INSTANCE path (`/design/models/m-1`), not the catalog pattern.
const MODEL_PATH = "/design/models/m-1";
const MODEL_HASH = "#/floor/1/dest/design/models/m-1";
const MODEL_READS = ["models.get", "model_views.list"] as const;
const ADM_PATH = "/design/adm";
const ADM_HASH = "#/floor/1/dest/design/adm";
const ADM_READS = [
  "architecture.profile_get",
  "architecture.board_list",
  "architecture.contracts_list",
] as const;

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
      ifMatch: request.headers()["if-match"] ?? null,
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
          subject: "sub-wave1-actions",
          display_name: "Design Player",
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
    const rect = await waitForKey(page, key);
    const top = rect[1];
    const bottom = rect[1] + rect[3];
    if ((top >= 64 || pinned(key)) && bottom <= canvas!.height - 8) return rect;
    const delta =
      bottom > canvas!.height - 8
        ? Math.min(bottom - (canvas!.height - 60), 360)
        : -Math.min(64 - top + 40, 360);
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

test("@verify=W1.2 models.validate submits with the route's model id", async ({ page }) => {
  test.setTimeout(t(180_000));
  const recorded = record(page);
  await mockMe(page);
  await mockManifest(page, [...MODEL_READS, "models.validate"]);
  await mockRead(page, "models.get", [
    {
      id: "m-1",
      title: "Payments",
      language: "archimate",
      language_version: "3.2",
      head_revision: "r1",
      version: 3,
      updated_at: "2026-12-12T00:00:00Z",
    },
  ]);
  await mockRead(page, "model_views.list", []);
  // The validate form has no editable field: its id rides the resolved prefill.
  await mockDescribe(page, { type: "object", properties: {}, required: [] });
  await mockInvocation(page, "models.validate");

  await page.goto("/");
  await signedIn(page);
  await openScreen(page, MODEL_HASH, MODEL_PATH);
  await settle(page, MODEL_PATH, 2);

  await clickKey(page, "dest.action.models-validate");
  await waitForNode(page, "dest.action.models-validate.submit");
  await page.waitForFunction(
    () => {
      const action = window.__walkGame?.destinations?.()?.action;
      return action?.action === "models.validate" && action.state === "ready";
    },
    undefined,
    { timeout: t(20_000) },
  );
  await clickKey(page, "dest.action.models-validate.submit");

  // The form is described by the action contract under the action's own name.
  expect(
    recorded.some(
      (row) =>
        row.pathname === "/api/actions/actions.describe/invocations" &&
        (row.body ?? "").includes("models.validate"),
    ),
    "the form is described under the action's own name",
  ).toBe(true);
  await expect
    .poll(
      () => recorded.some((row) => row.pathname === "/api/actions/models.validate/invocations"),
      { timeout: t(20_000) },
    )
    .toBe(true);
  const sent = invocation(recorded, "models.validate");
  expect(sent, "the validate must reach the action contract").toBeTruthy();
  const body = bodyOf(sent!) as { input?: { id?: string } };
  expect(body.input?.id, "the form carries the route's model id").toBe("m-1");
  expect(sent!.ifMatch, "validate carries no precondition").toBeNull();
});

test("@verify=W1.3 model_views.generate carries the view row's id", async ({ page }) => {
  test.setTimeout(t(180_000));
  const recorded = record(page);
  await mockMe(page);
  await mockManifest(page, [...MODEL_READS, "model_views.generate"]);
  await mockRead(page, "models.get", [
    { id: "m-1", language: "archimate", version: 3 },
  ]);
  // The views read (index 1) answers two rows: the second row's id and version must ride the
  // form (the action is version-guarded, so the clicked row's version is the If-Match).
  await mockRead(page, "model_views.list", [
    { id: "view-a", name: "Context", kind: "dependency", status: "draft", version: 3 },
    { id: "view-b", name: "Layered", kind: "layered", status: "draft", version: 7 },
  ]);
  await mockDescribe(page, {
    type: "object",
    properties: { view_id: { type: "string" } },
    required: ["view_id"],
  });
  await mockInvocation(page, "model_views.generate");

  await page.goto("/");
  await signedIn(page);
  await openScreen(page, MODEL_HASH, MODEL_PATH);
  await settle(page, MODEL_PATH, 2);

  await waitForNode(page, "dest.row.1.0.1.model-views-generate");
  await clickKey(page, "dest.row.1.0.1.model-views-generate");
  await waitForNode(page, "dest.action.model-views-generate.submit");
  await page.waitForFunction(
    () => {
      const action = window.__walkGame?.destinations?.()?.action;
      return action?.action === "model_views.generate" && action.state === "ready";
    },
    undefined,
    { timeout: t(20_000) },
  );
  await clickKey(page, "dest.action.model-views-generate.submit");

  // The form is described by the action contract under the action's own name.
  expect(
    recorded.some(
      (row) =>
        row.pathname === "/api/actions/actions.describe/invocations" &&
        (row.body ?? "").includes("model_views.generate"),
    ),
    "the form is described under the action's own name",
  ).toBe(true);
  await expect
    .poll(
      () =>
        recorded.some(
          (row) => row.pathname === "/api/actions/model_views.generate/invocations",
        ),
      { timeout: t(20_000) },
    )
    .toBe(true);
  const sent = invocation(recorded, "model_views.generate");
  expect(sent, "the row action must reach the action contract").toBeTruthy();
  const body = bodyOf(sent!) as { input?: { view_id?: string } };
  // The second row was clicked, so the carried key is `view-b`, never the first row's.
  expect(body.input?.view_id, "the row action carries its own row's id").toBe("view-b");
  expect(sent!.ifMatch, "generate sends the clicked view's held version").toBe("7");
});

test("@verify=W1.4 an ungranted design action draws nothing", async ({ page }) => {
  test.setTimeout(t(180_000));
  // The manifest grants the three ADM reads and six of the seven architecture controls —
  // never architecture.profile_tailor.
  const recorded = record(page);
  await mockMe(page);
  await mockManifest(page, [
    ...ADM_READS,
    "architecture.phases_advance",
    "architecture.artifacts_create",
    "architecture.contracts_request",
    "architecture.reviews_record",
    "architecture.board_open",
    "architecture.maturity_assess",
  ]);
  await mockRead(page, "architecture.profile_get", [
    { key: "togaf", name: "TOGAF", status: "adopted", adopted_at: "2026-12-01T00:00:00Z" },
  ]);
  await mockRead(page, "architecture.board_list", []);
  await mockRead(page, "architecture.contracts_list", []);

  await page.goto("/");
  await signedIn(page);
  await openScreen(page, ADM_HASH, ADM_PATH);
  await settle(page, ADM_PATH, catalogReads(ADM_PATH));

  await waitForNode(page, "dest.action.architecture-phases-advance");
  const nodes = await uiNodes(page);
  // The ungranted action's control is absent, not disabled: the manifest is the contract.
  expect(
    nodes["dest.action.architecture-profile-tailor"],
    "an ungranted action draws no control",
  ).toBeUndefined();
  // And it issues neither a describe nor an invoke — in the URL or in any request body.
  expect(
    recorded.some(
      (row) =>
        row.url.includes("architecture.profile_tailor") ||
        (row.body ?? "").includes("architecture.profile_tailor"),
    ),
    "an ungranted action issues no describe/invoke",
  ).toBe(false);
});

test("@verify=W1.5 the signed-out demo refuses the design actions honestly", async ({ page }) => {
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
  await openScreen(page, ADM_HASH, ADM_PATH);
  await waitForNode(page, "dest.demo.label");
  await settle(page, ADM_PATH, catalogReads(ADM_PATH));

  // The demo models only job_releases.publish, decisions.create, decisions.update and
  // runs.create; none of the design room's seven controls is drawn, and the tour stays off `/api`.
  const nodes = await uiNodes(page);
  for (const key of [
    "dest.action.architecture-phases-advance",
    "dest.action.architecture-artifacts-create",
    "dest.action.architecture-contracts-request",
    "dest.action.architecture-reviews-record",
    "dest.action.architecture-board-open",
    "dest.action.architecture-maturity-assess",
    "dest.action.architecture-profile-tailor",
  ]) {
    expect(nodes[key], `the demo does not model ${key}`).toBeUndefined();
  }
  expect(apiRequests, "the signed-out demo never calls /api").toHaveLength(0);
});
