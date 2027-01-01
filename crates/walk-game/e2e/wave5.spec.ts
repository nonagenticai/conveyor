import { expect, test, type Page } from "@playwright/test";
import { readCount } from "./catalogue";
import { placement } from "./panel";
import { t } from "./timeouts";

// Issue #2393 (wave 5 of the GEMBA-WALK rollout): the Improve screen. The manifest is the
// contract — a granted action draws a control and an ungranted one draws nothing and calls
// nothing. The lesson rows offer Review and Promote, both declaring the row's `version` as
// If-Match; the coach queue offers Triage, Remedy and Escalate keyed by `interruption_id`.
// The signed-out demo models none of the improvement actions, so opening the floor draws no
// control and stays off `/api`.
//
//   @verify=W5.2 lessons.promote sends the row's If-Match
//   @verify=W5.3 an ungranted improvement action draws nothing
//   @verify=W5.4 the demo does not model improve
//
// The harness is wave4.spec.ts's: the dev sign-in through the panel, `/api/me` and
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

// `/improve` is catalog level 2 and reads two actions in this order: coach.list (0), then
// lessons.list (1). The lessons table — the one that offers lessons.promote — is read index 1.
const IMPROVE_PATH = "/improve";
const IMPROVE_LEVEL = 2;
const IMPROVE_READS = ["coach.list", "lessons.list"] as const;

// The twelve actions the improve screen draws when every one is granted (improve.js's order).
const IMPROVE_ACTIONS = [
  "kata.open",
  "lessons.propose",
  "coach.interrupt",
  "kata.observe",
  "kata.analyse",
  "kata.hypothesise",
  "kata.propose",
  "kata.measure",
  "kata.standardise",
  "kata.sustain",
  "kata.stretch",
  "kata.adopt",
] as const;

// One row exactly as `InterruptionOut` answers it (crates/actions/src/coach.rs): the coach
// row actions are keyed by `interruption_id`.
const COACH_ROW: Record<string, unknown> = {
  id: "int-1",
  state: "open",
  signature: "flow.stuck",
  triage_class: "none",
  remedy: null,
};

// One row exactly as `LessonView` answers it (crates/actions/src/lesson.rs): `version` is the
// row field the lesson row actions declare as `if_match_key`.
const LESSON_ROW: Record<string, unknown> = {
  id: "lesson-1",
  statement: "Lessons carry their evidence",
  evidence: [],
  independent_count: 2,
  state: "reviewed",
  source: "propose",
  version: 2,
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
          subject: "sub-wave5-improve",
          display_name: "Wave 5 Player",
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
 * the screen's reads are `coach.list` and `lessons.list`, both list envelopes.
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

test("@verify=W5.2 lessons.promote sends the row's If-Match", async ({ page }) => {
  test.setTimeout(t(180_000));
  const recorded = record(page);
  await mockMe(page);
  // Grant the two reads and lessons.promote; the promote is the only granted lesson row action,
  // so it is the lessons table's drawn cell 0 (its catalog sibling, review, is ungranted).
  await mockManifest(page, [...IMPROVE_READS, "lessons.promote"]);
  await mockRead(page, "coach.list", { items: [COACH_ROW] });
  await mockRead(page, "lessons.list", { items: [LESSON_ROW] });
  await mockDescribe(page, { type: "object", properties: {}, required: [] });
  await mockInvocation(page, "lessons.promote");

  await page.goto("/");
  await signedIn(page);
  await openScreen(page, IMPROVE_PATH, IMPROVE_LEVEL);
  await settleScreen(page, IMPROVE_PATH, readCount(IMPROVE_PATH));

  const rowKey = "dest.row.1.0.0.lessons-promote";
  await waitForNode(page, rowKey);
  await clickKey(page, rowKey);
  await waitForNode(page, "dest.action.lessons-promote.submit");
  await page.waitForFunction(
    () => {
      const action = window.__walkGame?.destinations?.()?.action;
      return action?.action === "lessons.promote" && action.state === "ready";
    },
    undefined,
    { timeout: t(20_000) },
  );
  await clickKey(page, "dest.action.lessons-promote.submit");

  await expect
    .poll(
      () =>
        recorded.some(
          (row) =>
            row.method === "POST" &&
            row.pathname === "/api/actions/lessons.promote/invocations",
        ),
      { timeout: t(20_000) },
    )
    .toBe(true);
  const sent = invocation(recorded, "lessons.promote");
  expect(sent, "the promote must reach the action contract").toBeTruthy();
  expect(sent!.headers["if-match"], "the row's version rides If-Match").toBe("2");
  const body = bodyOf(sent!) as { input?: Record<string, unknown> };
  expect(body.input?.lesson_id, "the row's own id fills the lesson id").toBe("lesson-1");
});

test("@verify=W5.3 an ungranted improvement action draws nothing", async ({ page }) => {
  test.setTimeout(t(180_000));
  const recorded = record(page);
  await mockMe(page);
  // Grant the two reads, the twelve screen actions and every row action except coach.escalate.
  await mockManifest(page, [
    ...IMPROVE_READS,
    ...IMPROVE_ACTIONS,
    "coach.triage",
    "coach.remedy",
    "lessons.review",
    "lessons.promote",
  ]);
  await mockRead(page, "coach.list", { items: [COACH_ROW] });
  await mockRead(page, "lessons.list", { items: [LESSON_ROW] });
  // The granted write (kata.open) is described on open; keep that request mocked too.
  await mockDescribe(page, { type: "object", properties: {}, required: [] });

  await page.goto("/");
  await signedIn(page);
  await openScreen(page, IMPROVE_PATH, IMPROVE_LEVEL);
  await settleScreen(page, IMPROVE_PATH, readCount(IMPROVE_PATH));

  // The twelve granted screen actions each draw a control.
  const drawn = IMPROVE_ACTIONS.map((action) => `dest.action.${actionSlug(action)}`);
  for (const key of drawn) {
    await waitForNode(page, key);
  }
  // The granted row actions draw their cells: triage and remedy on the coach queue (cell 0 and
  // 1, since escalate is filtered out), review and promote on the lessons.
  for (const key of [
    "dest.row.0.0.0.coach-triage",
    "dest.row.0.1.0.coach-remedy",
    "dest.row.1.0.0.lessons-review",
    "dest.row.1.1.0.lessons-promote",
  ]) {
    await waitForNode(page, key);
  }
  const nodes = await uiNodes(page);
  const controls = Object.keys(nodes)
    .filter((key) => key.startsWith("dest.action."))
    .sort();
  expect(controls, "exactly the twelve granted actions draw a control").toEqual([...drawn].sort());

  // The withheld action draws nothing at all — neither a button nor a row-action cell.
  expect(
    nodes["dest.action.coach-escalate"],
    "an ungranted action draws no control",
  ).toBeUndefined();
  expect(
    Object.keys(nodes).filter((key) => key.includes("coach-escalate")),
    "an ungranted row action draws no cell",
  ).toHaveLength(0);
  // And nothing is issued against it — neither a describe nor an invoke.
  expect(
    recorded.some(
      (row) =>
        row.pathname.startsWith("/api/actions/coach.escalate/") ||
        (row.body ?? "").includes("coach.escalate"),
    ),
    "an ungranted action issues no describe/invoke",
  ).toBe(false);
});

test("@verify=W5.4 the demo does not model improve", async ({ page }) => {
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
  await openScreen(page, IMPROVE_PATH, IMPROVE_LEVEL);
  await waitForNode(page, "dest.demo.label");
  await settleScreen(page, IMPROVE_PATH, readCount(IMPROVE_PATH));

  // The demo models none of the improvement actions; no control is drawn and the tour stays
  // off `/api`.
  const nodes = await uiNodes(page);
  for (const action of IMPROVE_ACTIONS) {
    const key = `dest.action.${actionSlug(action)}`;
    expect(nodes[key], `the demo does not model ${action}`).toBeUndefined();
  }
  expect(
    Object.keys(nodes).filter((key) => key.startsWith("dest.row.")),
    "the demo draws no row action cell",
  ).toHaveLength(0);
  expect(apiRequests, "the signed-out demo never calls /api").toHaveLength(0);
});
