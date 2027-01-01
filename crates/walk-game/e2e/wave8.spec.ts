import { expect, test, type Page } from "@playwright/test";
import { readCount } from "./catalogue";
import { placement } from "./panel";
import { t } from "./timeouts";

// Issue #2396 (wave 8 of the GEMBA-WALK rollout): the execution and settings floors. The
// manifest is the contract — a granted action draws a control and an ungranted one draws
// nothing and calls nothing. `runs.cancel` is state-guarded: the row action sends the run row's
// id and no `If-Match` (measured at origin/main: the handler never reads ctx.version), and it
// declares effect=write so no approval id is put on the envelope (the manifest's effect is the
// only gate). The signed-out demo models none of the execution actions, so opening `/execution`
// draws no control and stays off `/api`.
//
//   @verify=W8.2 runs.cancel sends the run row's id and no If-Match
//   @verify=W8.3 an ungranted settings action draws nothing
//   @verify=W8.4 the demo does not model the execution actions
//
// The harness is wave6.spec.ts's: the dev sign-in through the panel, `/api/me` and
// `/api/actions` answered here so the manifest can be produced exactly, a click sent only after
// the panel's rectangles settle, and a control scrolled into the panel's visible band before it
// is clicked. No request reaches the real server: every read and invocation the screen issues
// is mocked, and every request is recorded (with its headers, so If-Match is assertable).
//
// The action surface's keys (fixed by the renderer's contract):
//   screen action button       dest.action.<slug>
//   action field / submit      dest.action.<slug>.<field> / dest.action.<slug>.submit
//   table row-action button    dest.row.<read_index>.<cell_index>.<row_index>.<slug>
// where <slug> is the action with every non-alphanumeric character replaced by `-`, and the
// cell index is the drawn ordinal among the GRANTED row actions.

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

/** One issued request, recorded before any route answered it, with its headers. */
type Recorded = {
  method: string;
  url: string;
  pathname: string;
  body: string | null;
  headers: Record<string, string>;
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

// `/runs` is catalog level 3 and reads one action: runs.list (0).
const RUNS_PATH = "/runs";
const RUNS_LEVEL = 3;
const RUNS_READS = ["runs.list"] as const;

// `/settings/members` is catalog level 3 and reads one action: members.list (0).
const MEMBERS_PATH = "/settings/members";
const MEMBERS_LEVEL = 3;
const MEMBERS_READS = ["members.list"] as const;

// `/execution` is catalog level 3; its reads are counted from the catalogue.
const EXECUTION_PATH = "/execution";
const EXECUTION_LEVEL = 3;

// One row of the runs queue: `runs.cancel` is keyed by the row's own `id`.
const RUN_ROW: Record<string, unknown> = {
  id: "r-1",
  card_id: "c-1",
  attempt: 2,
  status: "running",
  created_at: "2026-12-14T10:00:00Z",
  version: 4,
};

// One row of the members list: `members.remove` is keyed by `user_id` and the membership
// carries the `version` that `members.set_role` compares If-Match against.
const MEMBER_ROW: Record<string, unknown> = {
  user_id: "u-1",
  display_name: "Ada Lovelace",
  email: "ada@example.test",
  label: "Ada Lovelace",
  role: "member",
  status: "active",
  version: 3,
};

const TENANT = {
  id: "11111111-1111-4111-8111-111111111111",
  slug: "nonagentic",
  name: "Nonagentic",
  role: "owner",
};

/** The renderer's slug: every non-alphanumeric character becomes `-`. */
function actionSlug(action: string): string {
  return action.replace(/[^a-zA-Z0-9]/g, "-");
}

/** Records every request the page issues, whatever route answers it. */
function record(page: Page): Recorded[] {
  const rows: Recorded[] = [];
  page.on("request", (request) => {
    rows.push({
      method: request.method(),
      url: request.url(),
      pathname: new URL(request.url()).pathname,
      body: request.postData(),
      headers: request.headers(),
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
          subject: "sub-wave8-execution",
          display_name: "Wave 8 Player",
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

/**
 * Answers one read invocation with the given output. A list read carries `{ items: [...] }`;
 * a single-record read carries the record itself, because a dependent `@<index>:<pointer>`
 * input is resolved against the raw output root, never through the row helper.
 */
async function mockRead(
  page: Page,
  action: string,
  output: Record<string, unknown>,
): Promise<void> {
  await page.route(`**/api/actions/${action}/invocations`, async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output }),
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
  return recorded.find(
    (row) => row.method === "POST" && row.pathname === `/api/actions/${action}/invocations`,
  );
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

/** Opens a screen by the fragment the bridge listens to (as destinations.spec.ts does). */
async function openScreen(page: Page, path: string, level: number): Promise<void> {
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

/** Waits for the screen's `count` reads to reach a settled state and returns the model. */
async function settleScreen(
  page: Page,
  path: string,
  count: number,
): Promise<DestinationState> {
  await page.waitForFunction(
    ({ want, reads }) => {
      const state = window.__walkGame?.destinations?.();
      return (
        state !== undefined &&
        state.open === want &&
        state.reads.length === reads &&
        state.reads.every((read) => read.status !== "idle" && read.status !== "loading")
      );
    },
    { want: path, reads: count },
    { timeout: t(90_000) },
  );
  return destinationsState(page);
}

test("@verify=W8.2 runs.cancel sends the run row's id and no If-Match", async ({ page }) => {
  test.setTimeout(t(180_000));
  const recorded = record(page);
  await mockMe(page);
  // Grant the queue read and the cancel row action: the manifest is the contract.
  await mockManifest(page, [...RUNS_READS, "runs.cancel"]);
  await mockRead(page, "runs.list", { items: [RUN_ROW] });
  await mockDescribe(page, {
    type: "object",
    properties: { id: { type: "string" } },
    required: ["id"],
  });
  await mockInvocation(page, "runs.cancel");

  await page.goto("/");
  await signedIn(page);
  await openScreen(page, RUNS_PATH, RUNS_LEVEL);
  await settleScreen(page, RUNS_PATH, readCount(RUNS_PATH));

  // The queue row offers Cancel run (`runs.cancel`), and only that row action is drawn.
  const rowKey = "dest.row.0.0.0.runs-cancel";
  await waitForNode(page, rowKey);
  await clickKey(page, rowKey);
  await waitForNode(page, "dest.action.runs-cancel.submit");
  await page.waitForFunction(
    () => {
      const action = window.__walkGame?.destinations?.()?.action;
      return action?.action === "runs.cancel" && action.state === "ready";
    },
    undefined,
    { timeout: t(20_000) },
  );
  // runs.cancel declares effect=write with confirm=none: the form asks for no approval id and
  // the run row's version is not the precondition either.
  const formNodes = await uiNodes(page);
  expect(
    formNodes["dest.action.runs-cancel.approval_id"],
    "a write with no server gate draws no approval-id field",
  ).toBeUndefined();
  await clickKey(page, "dest.action.runs-cancel.submit");

  await expect
    .poll(
      () =>
        recorded.some(
          (row) =>
            row.method === "POST" &&
            row.pathname === "/api/actions/runs.cancel/invocations",
        ),
      { timeout: t(20_000) },
    )
    .toBe(true);
  const sent = invocation(recorded, "runs.cancel");
  expect(sent, "the cancel must reach the action contract").toBeTruthy();
  expect(
    sent!.headers["if-match"],
    "runs.cancel is state-guarded and takes no precondition",
  ).toBeUndefined();
  const body = bodyOf(sent!) as { input?: Record<string, unknown>; approval_id?: string };
  expect(body.input?.id, "the row's own id fills runs.cancel's id").toBe("r-1");
  expect(
    body.approval_id,
    "runs.cancel is effect=write: no approval id is put on the envelope",
  ).toBeUndefined();
});

test("@verify=W8.3 an ungranted settings action draws nothing", async ({ page }) => {
  test.setTimeout(t(180_000));
  const recorded = record(page);
  await mockMe(page);
  // Grant the members read, the two invites controls and the write; withhold invites.revoke.
  await mockManifest(page, [
    ...MEMBERS_READS,
    "invites.create",
    "invites.list",
    "members.set_role",
  ]);
  await mockRead(page, "members.list", { items: [MEMBER_ROW] });
  // The granted write (members.set_role) is described on open; keep that request mocked too.
  await mockDescribe(page, { type: "object", properties: {}, required: [] });

  await page.goto("/");
  await signedIn(page);
  await openScreen(page, MEMBERS_PATH, MEMBERS_LEVEL);
  await settleScreen(page, MEMBERS_PATH, readCount(MEMBERS_PATH));

  // The granted screen actions draw their controls, and the granted row action its cell.
  await waitForNode(page, "dest.action.invites-create");
  await waitForNode(page, "dest.action.invites-list");
  await waitForNode(page, "dest.row.0.0.0.members-set-role");
  const nodes = await uiNodes(page);
  const controls = Object.keys(nodes)
    .filter((key) => key.startsWith("dest.action."))
    .sort();
  expect(controls, "exactly the granted screen actions draw controls").toEqual([
    "dest.action.invites-create",
    "dest.action.invites-list",
  ]);

  // The withheld action draws nothing — neither a button nor a row-action cell.
  expect(
    nodes["dest.action.invites-revoke"],
    "an ungranted action draws no control",
  ).toBeUndefined();
  expect(
    Object.keys(nodes).filter((key) => key.includes("invites-revoke")),
    "an ungranted action draws no control",
  ).toHaveLength(0);
  // And nothing is issued against it — neither a describe nor an invoke.
  expect(
    recorded.some(
      (row) =>
        row.pathname.startsWith("/api/actions/invites.revoke/") ||
        (row.body ?? "").includes("invites.revoke"),
    ),
    "an ungranted action issues no describe/invoke",
  ).toBe(false);
});

test("@verify=W8.4 the demo does not model the execution actions", async ({ page }) => {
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
  await openScreen(page, EXECUTION_PATH, EXECUTION_LEVEL);
  await waitForNode(page, "dest.demo.label");
  await settleScreen(page, EXECUTION_PATH, readCount(EXECUTION_PATH));

  // The demo models none of the execution actions; no control is drawn and the tour stays
  // off `/api`.
  const nodes = await uiNodes(page);
  expect(
    Object.keys(nodes).filter((key) => key.startsWith("dest.action.")),
    "the demo models no execution action, so none is drawn",
  ).toHaveLength(0);
  expect(
    Object.keys(nodes).filter((key) => key.startsWith("dest.row.")),
    "the demo draws no row action cell",
  ).toHaveLength(0);
  expect(apiRequests, "the signed-out demo never calls /api").toHaveLength(0);
});
