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

// Issue #2395 (wave 7 of the GEMBA-WALK rollout): the portfolio and project screens. The
// manifest is the contract — a granted action draws a control and an ungranted one draws
// nothing and calls nothing. The card's approval row action (approvals.decide) is keyed by the
// row's own id, prefilled into `approval_id`; it is a plain write, so no If-Match and no
// approval gate ride the invocation. The signed-out demo draws no portfolio action and stays
// off `/api`.
//
//   @verify=W7.2 approvals.decide sends the row's approval_id
//   @verify=W7.3 an ungranted plan action draws nothing
//   @verify=W7.4 the demo draws no portfolio action and stays off /api
//   @verify=W7.5 cards.update rides the card record's version as If-Match
//
// The harness is wave4.spec.ts's: the dev sign-in through the panel, `/api/me` and
// `/api/actions` answered here so the manifest can be produced exactly, a click sent only after
// the panel's rectangles settle, and a control scrolled into the panel's visible band before it
// is clicked. No request reaches the real server: every read and invocation the screen issues
// is mocked, and every request is recorded (with its headers, so If-Match is assertable).
//
// The detail routes are parameterised (`/card/:card_id`, `/projects/:project_id`). They are
// opened by their instance paths, as destinations.spec.ts opens `/runs/:run_id`: the fragment
// carries the concrete path and `destinations().open` reports that same instance.
//
// A literal `get: "/api/…"` read is fetched by `runtime::get_json`, which parses the response
// body directly — no `{"output": …}` envelope. The mock therefore answers with the record
// itself (and `screens::rows` draws a bare object as its one row).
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

// `/card/:card_id` is catalog level 5 and reads three blocks in this order: the card record by
// literal GET (0), runs.list (1), then approvals.list (2), whose rows offer approvals.decide.
const CARD_PATH = "/card/c-1";
const CARD_LEVEL = 5;
const CARD_READS = ["get /api/cards/c-1", "runs.list", "approvals.list"] as const;
const APPROVALS_READ_INDEX = 2;

// GET /api/cards/{id} answers `CardView { card: CardOut, labels, comments, task_lists,
// custom_field_values }` (crates/actions/src/board/views.rs): the columns, the prefills and the
// If-Match key all address the nested `card`.
const CARD_RECORD: Record<string, unknown> = {
  card: {
    id: "c-1",
    board_id: "b-1",
    list_id: "l-1",
    name: "Fix",
    card_type_code: "task",
    version: 7,
  },
  labels: [],
  comments: [],
  task_lists: [],
  custom_field_values: [],
};

// One pending approval row exactly as approvals.list answers it: the row's `id` fills the
// row action's `approval_id` through the catalog's `field: "id"`, `key: "approval_id"`.
const APPROVAL_ROW: Record<string, unknown> = {
  id: "apr-1",
  gate: "release",
  status: "pending",
  target: "card/c-1",
  version: 3,
};

// `/projects/:project_id` is catalog level 4 and reads three blocks in this order: the project
// by literal GET (0), programmes.list (1), then wbs.list (2). `wbs.create` is withheld.
const PROJECT_PATH = "/projects/p-1";
const PROJECT_LEVEL = 4;

// GET /api/projects/{id} answers `ProjectView { project: ProjectOut, boards }`
// (crates/actions/src/board/views.rs).
const PROJECT_RECORD: Record<string, unknown> = {
  project: {
    id: "p-1",
    key: "P",
    name: "Proj",
    status: "active",
    meta: { phase: "build" },
  },
  boards: [],
};

const PROJECT_ACTIONS = [
  "changes.request",
  "registers.create",
  "baselines.take",
] as const;
const WITHHELD_ACTION = "wbs.create";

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
          subject: "sub-wave7-projects",
          display_name: "Wave 7 Player",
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
 * Answers a literal GET read with the raw record itself: `runtime::get_json` parses the body
 * directly and keeps no action envelope.
 */
async function mockGet(
  page: Page,
  path: string,
  record: Record<string, unknown>,
): Promise<void> {
  await page.route(`**${path}`, async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(record),
    });
  });
}

/**
 * Answers one read invocation with the given output. A list read carries `{ items: [...] }`; a
 * single-record read carries the record itself, because a dependent `@<index>:<pointer>` input
 * is resolved against the raw output root, never through the row helper.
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

/** Types into a keyed field (the widget's own editing contract). */
async function typeInto(page: Page, key: string, text: string): Promise<void> {
  await clickKey(page, key);
  await page.keyboard.type(text);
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

test("@verify=W7.2 approvals.decide sends the row's approval_id", async ({ page }) => {
  test.setTimeout(t(180_000));
  const recorded = record(page);
  await mockMe(page);
  // Grant the two action reads and the approval row action; the card GET is a literal read
  // and needs no manifest entry.
  await mockManifest(page, ["runs.list", "approvals.list", "approvals.decide"]);
  await mockGet(page, "/api/cards/c-1", CARD_RECORD);
  await mockRead(page, "runs.list", { items: [] });
  await mockRead(page, "approvals.list", { items: [APPROVAL_ROW] });
  await mockDescribe(page, {
    type: "object",
    properties: {
      approval_id: { type: "string" },
      decision: { type: "string" },
    },
    required: ["decision"],
  });
  await mockInvocation(page, "approvals.decide");

  await page.goto("/");
  await signedIn(page);
  await openScreen(page, CARD_PATH, CARD_LEVEL);
  await settleScreen(page, CARD_PATH, CARD_READS.length);

  // approvals.list is read index 2; approvals.decide is its only row action, cell 0.
  const rowKey = `dest.row.${APPROVALS_READ_INDEX}.0.0.approvals-decide`;
  await waitForNode(page, rowKey);
  await clickKey(page, rowKey);
  await waitForNode(page, "dest.action.approvals-decide.submit");
  await page.waitForFunction(
    () => {
      const action = window.__walkGame?.destinations?.()?.action;
      return action?.action === "approvals.decide" && action.state === "ready";
    },
    undefined,
    { timeout: t(20_000) },
  );

  await typeInto(page, "dest.action.approvals-decide.decision", "approve");
  await clickKey(page, "dest.action.approvals-decide.submit");

  await expect
    .poll(
      () =>
        recorded.some(
          (row) =>
            row.method === "POST" &&
            row.pathname === "/api/actions/approvals.decide/invocations",
        ),
      { timeout: t(20_000) },
    )
    .toBe(true);
  const sent = invocation(recorded, "approvals.decide");
  expect(sent, "the decision must reach the action contract").toBeTruthy();
  expect(sent!.headers["if-match"], "approvals.decide takes no precondition").toBeUndefined();
  const body = bodyOf(sent!) as {
    approval_id?: string;
    input?: Record<string, unknown>;
  };
  expect(body.input?.approval_id, "the row's own id fills approval_id").toBe("apr-1");
  expect(body.input?.decision, "the typed decision rides the input").toBe("approve");
  expect(body.approval_id, "the id stays in the input, not top-level").toBeUndefined();
});

test("@verify=W7.3 an ungranted plan action draws nothing", async ({ page }) => {
  test.setTimeout(t(180_000));
  const recorded = record(page);
  await mockMe(page);
  // Grant the two action reads and three of the four plan actions; withhold wbs.create.
  await mockManifest(page, ["programmes.list", "wbs.list", ...PROJECT_ACTIONS]);
  await mockGet(page, "/api/projects/p-1", PROJECT_RECORD);
  await mockRead(page, "programmes.list", { items: [] });
  await mockRead(page, "wbs.list", { items: [] });
  await mockDescribe(page, { type: "object", properties: {}, required: [] });

  await page.goto("/");
  await signedIn(page);
  await openScreen(page, PROJECT_PATH, PROJECT_LEVEL);
  await settleScreen(page, PROJECT_PATH, catalogReads("/projects/:project_id"));

  const drawn = PROJECT_ACTIONS.map((action) => `dest.action.${actionSlug(action)}`);
  for (const key of drawn) {
    await waitForNode(page, key);
  }
  await page.waitForFunction(
    (keys) => keys.every((key) => window.__walkGame?.ui?.()?.nodes?.[key] !== undefined),
    drawn,
    { timeout: t(10_000) },
  );
  const nodes = await uiNodes(page);
  const controls = Object.keys(nodes)
    .filter((key) => key.startsWith("dest.action."))
    .sort();
  expect(controls, "exactly the three granted actions draw a control").toEqual([...drawn].sort());

  // The withheld action draws nothing at all.
  expect(
    nodes[`dest.action.${actionSlug(WITHHELD_ACTION)}`],
    "an ungranted action draws no control",
  ).toBeUndefined();
  // And nothing is issued against it — neither a describe nor an invoke.
  expect(
    recorded.some((row) => row.pathname.startsWith(`/api/actions/${WITHHELD_ACTION}/`)),
    "an ungranted action issues no describe/invoke",
  ).toBe(false);
});

test("@verify=W7.4 the demo draws no portfolio action and stays off /api", async ({ page }) => {
  test.setTimeout(t(180_000));
  // The signed-out boot (demo.destinations.spec.ts): a fresh context holds no dev cookie.
  const recorded = record(page);
  await page.goto("/");
  await waitForBridge(page);
  expect((await platform(page)).status).toBe("signed-out");

  await openScreen(page, "/portfolio", 2);
  await waitForNode(page, "dest.demo.label");
  // The demo answers the screen's two reads from its store (or says it has no rows for one);
  // the screen is settled once both reach a terminal state.
  await settleScreen(page, "/portfolio", catalogReads("/portfolio"));

  const nodes = await uiNodes(page);
  expect(nodes["dest.demo.label"], "the demo label marks the signed-out screen").toBeDefined();
  expect(
    Object.keys(nodes).filter((key) => key.startsWith("dest.action.")),
    "the demo models no portfolio action, so none is drawn",
  ).toHaveLength(0);
  expect(
    recorded.filter((row) => row.pathname.startsWith("/api/")),
    "the demo must never call /api",
  ).toHaveLength(0);
});

test("@verify=W7.5 cards.update rides the card record's version as If-Match", async ({ page }) => {
  test.setTimeout(t(180_000));
  const recorded = record(page);
  await mockMe(page);
  // Grant the two action reads and cards.update; the card GET is a literal read of CardView.
  await mockManifest(page, ["runs.list", "approvals.list", "cards.update"]);
  await mockGet(page, "/api/cards/c-1", CARD_RECORD);
  await mockRead(page, "runs.list", { items: [] });
  await mockRead(page, "approvals.list", { items: [] });
  await mockDescribe(page, {
    type: "object",
    properties: {
      id: { type: "string" },
      name: { type: "string" },
    },
    required: ["id"],
  });
  await mockInvocation(page, "cards.update");

  await page.goto("/");
  await signedIn(page);
  await openScreen(page, CARD_PATH, CARD_LEVEL);
  await settleScreen(page, CARD_PATH, CARD_READS.length);

  await waitForNode(page, "dest.action.cards-update");
  await clickKey(page, "dest.action.cards-update");
  await waitForNode(page, "dest.action.cards-update.submit");
  await page.waitForFunction(
    () => {
      const action = window.__walkGame?.destinations?.()?.action;
      return action?.action === "cards.update" && action.state === "ready";
    },
    undefined,
    { timeout: t(20_000) },
  );
  await clickKey(page, "dest.action.cards-update.submit");

  await expect
    .poll(
      () =>
        recorded.some(
          (row) =>
            row.method === "POST" &&
            row.pathname === "/api/actions/cards.update/invocations",
        ),
      { timeout: t(20_000) },
    )
    .toBe(true);
  const sent = invocation(recorded, "cards.update");
  expect(sent, "the edit must reach the action contract").toBeTruthy();
  expect(sent!.headers["if-match"], "the card record's version is the If-Match").toBe("7");
  const body = bodyOf(sent!) as { input?: Record<string, unknown> };
  expect(body.input?.id, "the card's id is prefilled from card.id").toBe("c-1");
  expect(body.input?.name, "the card's name is prefilled from card.name").toBe("Fix");
});
