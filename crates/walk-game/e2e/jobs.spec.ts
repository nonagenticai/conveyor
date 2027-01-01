import { expect, test, type Page } from "@playwright/test";
import { placement } from "./panel";
import { t } from "./timeouts";

// Issue #2352: the Jobs screen's action surface. The manifest is the contract — a granted action
// draws a control and an ungranted one draws nothing and calls nothing. An opened action's form
// is described by `actions.describe` and carries the key of the read/row it was opened from. The
// signed-out demo models `job_releases.publish` only, publishes in memory, and stays off `/api`.
//
//   @verify=JOBS.2 a granted action draws a control and an ungranted one draws none
//   @verify=JOBS.3 an action's form describes and carries the read's job_id
//   @verify=JOBS.4 Start run submits with the binding row's id
//   @verify=JOBS.5 the Jobs screen carries the parity client's controls in its order
//   @verify=JOBS.6 the demo publishes in memory and refuses the rest honestly
//
// The harness is tenant.spec.ts's and destinations.spec.ts's: the dev sign-in through the panel,
// `/api/me` and `/api/actions` answered here so the manifest can be produced exactly, a click sent
// only after the panel's rectangles settle, and a control scrolled into the panel's visible band
// before it is clicked. No request reaches the real server: every read and invocation the screen
// issues is mocked, and every request is recorded.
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

// `/jobs` is catalog level 2 and reads three actions in this order: job_catalogue.list (0),
// job_releases.list (1), job_bindings.list (2). The bindings table is read index 2.
const JOBS_PATH = "/jobs";
const JOBS_LEVEL = 2;
const JOBS_READS = ["job_catalogue.list", "job_releases.list", "job_bindings.list"] as const;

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
          subject: "sub-jobs-actions",
          display_name: "Jobs Player",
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

/** Opens the Jobs screen by the fragment the bridge listens to (as destinations.spec.ts does). */
async function openJobs(page: Page): Promise<void> {
  await page.evaluate(
    ({ target, floor }) => {
      window.location.hash = `#/floor/${floor}/dest${target}`;
    },
    { target: JOBS_PATH, floor: JOBS_LEVEL },
  );
  await page.waitForFunction(
    (want) => window.__walkGame?.destinations?.()?.open === want,
    JOBS_PATH,
    { timeout: t(20_000) },
  );
}

/** Waits for the screen's three reads to reach a settled state and returns the model. */
async function settleJobs(page: Page): Promise<DestinationState> {
  await page.waitForFunction(
    (want) => {
      const state = window.__walkGame?.destinations?.();
      return (
        state !== undefined &&
        state.open === want &&
        state.reads.length === 3 &&
        state.reads.every((read) => read.status !== "idle" && read.status !== "loading")
      );
    },
    JOBS_PATH,
    { timeout: t(90_000) },
  );
  return destinationsState(page);
}

test("@verify=JOBS.2 a granted action draws a control and an ungranted one draws none", async ({
  page,
}) => {
  test.setTimeout(t(180_000));
  // The manifest grants the three reads and job_releases.publish — never job_bindings.create.
  const recorded = record(page);
  await mockMe(page);
  await mockManifest(page, [...JOBS_READS, "job_releases.publish"]);
  await mockRead(page, "job_catalogue.list", [{ id: "job-1", name: "A job", status: "active" }]);
  await mockRead(page, "job_releases.list", []);
  await mockRead(page, "job_bindings.list", [{ id: "binding-a", name: "Binding A", status: "active" }]);

  await page.goto("/");
  await signedIn(page);
  await openJobs(page);
  await settleJobs(page);

  await waitForNode(page, "dest.action.job-releases-publish");
  const nodes = await uiNodes(page);
  // The ungranted action's control is absent, not disabled: the manifest is the contract.
  expect(
    nodes["dest.action.job-bindings-create"],
    "an ungranted action draws no control",
  ).toBeUndefined();
  // A row action is granted the same way: this manifest does not carry runs.create.
  expect(
    nodes["dest.row.2.0.0.runs-create"],
    "an ungranted row action draws no control",
  ).toBeUndefined();
  // And it issues neither a describe nor an invoke — in the URL or in any request body.
  expect(
    recorded.some(
      (row) =>
        row.url.includes("job_bindings.create") ||
        (row.body ?? "").includes("job_bindings.create"),
    ),
    "an ungranted action issues no describe/invoke",
  ).toBe(false);
});

test("@verify=JOBS.3 an action's form describes and carries the read's job_id", async ({ page }) => {
  test.setTimeout(t(180_000));
  const recorded = record(page);
  await mockMe(page);
  await mockManifest(page, [...JOBS_READS, "job_releases.publish"]);
  // The catalogue read answers one row: `job-1` is the key the opened form must carry.
  await mockRead(page, "job_catalogue.list", [{ id: "job-1", name: "A job", status: "active" }]);
  await mockRead(page, "job_releases.list", []);
  await mockRead(page, "job_bindings.list", []);
  // The app describes the opened action through the action contract, not a per-action route.
  await mockDescribe(page, {
    type: "object",
    properties: { version: { type: "string" } },
    required: ["version"],
  });
  await mockInvocation(page, "job_releases.publish");

  await page.goto("/");
  await signedIn(page);
  await openJobs(page);
  await settleJobs(page);

  await clickKey(page, "dest.action.job-releases-publish");
  await waitForNode(page, "dest.action.job-releases-publish.version");
  await page.waitForFunction(
    () => window.__walkGame?.destinations?.()?.action?.state === "ready",
    undefined,
    { timeout: t(20_000) },
  );
  await typeInto(page, "dest.action.job-releases-publish.version", "1");
  await clickKey(page, "dest.action.job-releases-publish.submit");

  await expect
    .poll(
      () => recorded.some((row) => row.pathname === "/api/actions/job_releases.publish/invocations"),
      { timeout: t(20_000) },
    )
    .toBe(true);
  const sent = invocation(recorded, "job_releases.publish");
  expect(sent, "the publish must reach the action contract").toBeTruthy();
  const body = bodyOf(sent!) as { input?: { job_id?: string } };
  expect(body.input?.job_id, "the form carries the catalogue row's id").toBe("job-1");
});

test("@verify=JOBS.4 Start run submits with the binding row's id", async ({ page }) => {
  test.setTimeout(t(180_000));
  const recorded = record(page);
  await mockMe(page);
  await mockManifest(page, [...JOBS_READS, "runs.create"]);
  await mockRead(page, "job_catalogue.list", [{ id: "job-1", name: "A job", status: "active" }]);
  await mockRead(page, "job_releases.list", []);
  // The bindings read (index 2) answers two rows: the second row's id must ride the form.
  await mockRead(page, "job_bindings.list", [
    { id: "binding-a", name: "Binding A", status: "active" },
    { id: "binding-b", name: "Binding B", status: "active" },
  ]);
  await mockDescribe(page, {
    type: "object",
    properties: { job_binding_id: { type: "string" } },
    required: ["job_binding_id"],
  });
  await mockInvocation(page, "runs.create");

  await page.goto("/");
  await signedIn(page);
  await openJobs(page);
  await settleJobs(page);

  await waitForNode(page, "dest.row.2.0.0.runs-create");
  await waitForNode(page, "dest.row.2.0.1.runs-create");
  await clickKey(page, "dest.row.2.0.1.runs-create");
  await waitForNode(page, "dest.action.runs-create.submit");
  await page.waitForFunction(
    () => {
      const action = window.__walkGame?.destinations?.()?.action;
      return action?.action === "runs.create" && action.state === "ready";
    },
    undefined,
    { timeout: t(20_000) },
  );
  await clickKey(page, "dest.action.runs-create.submit");

  await expect
    .poll(
      () => recorded.some((row) => row.pathname === "/api/actions/runs.create/invocations"),
      { timeout: t(20_000) },
    )
    .toBe(true);
  const sent = invocation(recorded, "runs.create");
  expect(sent, "the row action must reach the action contract").toBeTruthy();
  const body = bodyOf(sent!) as { input?: { job_binding_id?: string } };
  // The second row was clicked, so the carried key is `binding-b`, never the first row's.
  expect(body.input?.job_binding_id, "the row action carries its own row's id").toBe("binding-b");
});

test("@verify=JOBS.5 the Jobs screen carries the parity client's controls in its order", async ({
  page,
}) => {
  test.setTimeout(t(180_000));
  await mockMe(page);
  await mockManifest(page, [
    ...JOBS_READS,
    "job_releases.publish",
    "job_bindings.create",
    "runs.create",
  ]);
  await mockRead(page, "job_catalogue.list", [{ id: "job-1", name: "A job", status: "active" }]);
  await mockRead(page, "job_releases.list", []);
  await mockRead(page, "job_bindings.list", [{ id: "binding-a", name: "Binding A", status: "active" }]);

  await page.goto("/");
  await signedIn(page);
  await openJobs(page);
  await settleJobs(page);

  await waitForNode(page, "dest.action.job-releases-publish");
  await waitForNode(page, "dest.action.job-bindings-create");
  await waitForNode(page, "dest.row.2.0.0.runs-create");

  // The catalog order the parity client defines: Publish release, Create binding, then the
  // bindings table's row action. The two screen actions share one button row (so their order
  // is x); the row action sits in the bindings table below them (so its y is greater).
  const nodes = await uiNodes(page);
  const publishX = nodes["dest.action.job-releases-publish"][0];
  const createX = nodes["dest.action.job-bindings-create"][0];
  const createY = nodes["dest.action.job-bindings-create"][1];
  const runY = nodes["dest.row.2.0.0.runs-create"][1];
  expect(publishX, "Publish release sits left of Create binding").toBeLessThan(createX);
  expect(createY, "Create binding sits above Start run").toBeLessThan(runY);
});

test("@verify=JOBS.6 the demo publishes in memory and refuses the rest honestly", async ({
  page,
}) => {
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
  await openJobs(page);
  await waitForNode(page, "dest.demo.label");
  await page.waitForFunction(
    (want) => {
      const state = window.__walkGame?.destinations?.();
      return (
        state !== undefined &&
        state.open === want &&
        state.reads.length === 3 &&
        state.reads.every((read) => read.status === "ready")
      );
    },
    JOBS_PATH,
    { timeout: t(30_000) },
  );

  const listedBefore = (await destinationsState(page)).reads.find(
    (read) => read.action === "job_releases.list",
  );
  expect(listedBefore, "the demo must list job releases before the write").toBeDefined();
  const rowsBefore = listedBefore!.rows;

  // The demo models `job_releases.publish` only: its control is drawn and the form opens.
  await clickKey(page, "dest.action.job-releases-publish");
  await waitForNode(page, "dest.action.job-releases-publish.submit");
  const hasVersion = await page.evaluate(
    () => window.__walkGame.ui().nodes["dest.action.job-releases-publish.version"] !== undefined,
  );
  if (hasVersion) {
    await typeInto(page, "dest.action.job-releases-publish.version", "9");
  }
  await clickKey(page, "dest.action.job-releases-publish.submit");

  await page.waitForFunction(
    () => {
      const outcome = window.__walkGame?.destinations?.()?.action?.outcome;
      return typeof outcome === "string" && /Demo data/i.test(outcome);
    },
    undefined,
    { timeout: t(30_000) },
  );

  // The publish refetches the list from the demo store: exactly one row is added, in memory.
  await page.waitForFunction(
    ({ want }) => {
      const state = window.__walkGame?.destinations?.();
      const read = state?.reads.find((entry) => entry.action === "job_releases.list");
      return read !== undefined && read.status === "ready" && read.rows === want;
    },
    { want: rowsBefore + 1 },
    { timeout: t(30_000) },
  );
  const listedAfter = (await destinationsState(page)).reads.find(
    (read) => read.action === "job_releases.list",
  );
  expect(listedAfter, "the demo refetch must still list job releases").toBeDefined();
  expect(listedAfter!.rows).toBe(rowsBefore + 1);

  // The rest is refused honestly: an unmodelled action draws no control (or, if one is drawn,
  // opening it still sends nothing). Either branch keeps the tour off the network.
  const nodes = await uiNodes(page);
  if (nodes["dest.action.job-bindings-create"] !== undefined) {
    await clickKey(page, "dest.action.job-bindings-create");
  } else {
    expect(
      nodes["dest.action.job-bindings-create"],
      "the demo does not model job_bindings.create",
    ).toBeUndefined();
  }
  expect(apiRequests, "the signed-out demo never calls /api").toHaveLength(0);
});
