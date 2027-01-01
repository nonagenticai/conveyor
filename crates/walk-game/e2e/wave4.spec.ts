import { expect, test, type Page } from "@playwright/test";
import { readCount } from "./catalogue";
import { placement } from "./panel";
import { t } from "./timeouts";

// Issue #2392 (wave 4 of the GEMBA-WALK rollout): the Eval detail screen. The manifest is the
// contract — a granted action draws a control and an ungranted one draws nothing and calls
// nothing. A row action (eval_cases.delete) is keyed by the row's own id, prefills the
// `version_id` the server's input names from the row, and — being destructive — refuses a
// submit with no approval id before it sends anything. The case row carries no version, so the
// invocation sends no If-Match. The signed-out demo draws no action control and stays off
// `/api`.
//
//   @verify=W4.2 eval_cases.delete carries the row's id and version_id
//   @verify=W4.3 an ungranted eval action draws nothing
//   @verify=W4.4 the demo draws no eval control and stays off /api
//
// The harness is wave3.spec.ts's: the dev sign-in through the panel, `/api/me` and
// `/api/actions` answered here so the manifest can be produced exactly, a click sent only after
// the panel's rectangles settle, and a control scrolled into the panel's visible band before it
// is clicked. No request reaches the real server: every read and invocation the screen issues
// is mocked, and every request is recorded (with its headers, so If-Match is assertable).
//
// The detail route is parameterised (`/evals/:eval_id`). It is opened by its instance path, as
// destinations.spec.ts opens `/runs/:run_id` and `/evals/:eval_id/:tab`: the fragment carries
// the concrete path and `destinations().open` reports that same instance.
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

// `/evals/:eval_id` is catalog level 2 and reads two actions in this order: evals.get (0),
// then eval_cases.list (1), whose input is `@0:/current_version_id` — the version the first
// read reports. The cases table — the one that offers eval_cases.update — is read index 1.
const EVAL_PATH = "/evals/e-1";
const EVAL_LEVEL = 2;
const EVAL_READS = ["evals.get", "eval_cases.list"] as const;
const CASES_READ_INDEX = 1;

// The eight actions the detail screen draws when every one is granted. `evals.retire` is the
// one W4.3 withholds.
const DETAIL_ACTIONS = [
  "eval_versions.create",
  "evals.draw_split",
  "eval_climbs.start",
  "eval_signoffs.request",
  "eval_signoffs.decide",
  "evals.retire",
  "eval_cases.create",
  "eval_cases.import",
] as const;
const RETIRE_ACTION = "evals.retire";

// `evals.get` answers the record itself (not an `items` envelope): the dependent
// `@0:/current_version_id` pointer resolves against the output root, so a list envelope would
// hide the version and the cases read would be skipped.
const EVAL_RECORD: Record<string, unknown> = {
  id: "e-1",
  current_version_id: "v-3",
  status: "ready",
  name: "Smoke",
};

// One row exactly as `CaseView` answers it (crates/actions/src/eval/mod.rs): no version field —
// the delete's precondition is the row's `version_id`, which the catalog prefills, not If-Match.
const CASE_ROW: Record<string, unknown> = {
  id: "case-1",
  version_id: "v-3",
  ordinal: 1,
  input: "Add",
  tags: [],
  attachments: [],
  split: "train",
  source: "handwritten",
  gold_provenance: "human_written",
  gold_model: null,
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
          subject: "sub-wave4-evals",
          display_name: "Wave 4 Player",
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

test("@verify=W4.2 eval_cases.delete carries the row's id and version_id", async ({ page }) => {
  test.setTimeout(t(180_000));
  const recorded = record(page);
  await mockMe(page);
  // Grant the two detail reads and eval_cases.delete; the delete is the only granted row action,
  // so it is the cases table's drawn cell 0 (its catalog sibling, update, is ungranted).
  await mockManifest(page, [...EVAL_READS, "eval_cases.delete"]);
  await mockRead(page, "evals.get", EVAL_RECORD);
  await mockRead(page, "eval_cases.list", { items: [CASE_ROW] });
  await mockDescribe(page, { type: "object", properties: {}, required: [] });
  await mockInvocation(page, "eval_cases.delete");

  await page.goto("/");
  await signedIn(page);
  await openScreen(page, EVAL_PATH, EVAL_LEVEL);
  await settleScreen(page, EVAL_PATH, readCount("/evals/:eval_id"));

  const rowKey = `dest.row.${CASES_READ_INDEX}.0.0.eval-cases-delete`;
  await waitForNode(page, rowKey);
  await clickKey(page, rowKey);
  await waitForNode(page, "dest.action.eval-cases-delete.submit");
  await page.waitForFunction(
    () => {
      const action = window.__walkGame?.destinations?.()?.action;
      return action?.action === "eval_cases.delete" && action.state === "ready";
    },
    undefined,
    { timeout: t(20_000) },
  );

  // Destructive: an approval-less submit is refused in the shell's own words, nothing sent.
  await clickKey(page, "dest.action.eval-cases-delete.submit");
  await page.waitForFunction(
    () =>
      window.__walkGame?.destinations?.()?.action?.outcome ===
      "an approval id is required for a destructive action",
    undefined,
    { timeout: t(20_000) },
  );
  expect(
    recorded.filter(
      (row) => row.pathname === "/api/actions/eval_cases.delete/invocations",
    ),
    "an approval-less submit sends no invocation",
  ).toHaveLength(0);

  await typeInto(page, "dest.action.eval-cases-delete.approval_id", "apr-1");
  await clickKey(page, "dest.action.eval-cases-delete.submit");

  await expect
    .poll(
      () =>
        recorded.some(
          (row) =>
            row.method === "POST" &&
            row.pathname === "/api/actions/eval_cases.delete/invocations",
        ),
      { timeout: t(20_000) },
    )
    .toBe(true);
  const sent = invocation(recorded, "eval_cases.delete");
  expect(sent, "the delete must reach the action contract").toBeTruthy();
  // The case row carries no version: nothing rides If-Match, and the catalog must not claim it.
  expect(sent!.headers["if-match"], "a case row has no version to send").toBeUndefined();
  const body = bodyOf(sent!) as {
    approval_id?: string;
    input?: Record<string, unknown>;
  };
  expect(body.approval_id, "the approval id is the invocation's own field").toBe("apr-1");
  expect(body.input?.id, "the row's own id keys the delete").toBe("case-1");
  expect(body.input?.version_id, "the row's version_id is prefilled").toBe("v-3");
  expect(body.input?.approval_id, "the id is stripped out of the input").toBeUndefined();
});

test("@verify=W4.3 an ungranted eval action draws nothing", async ({ page }) => {
  test.setTimeout(t(180_000));
  const recorded = record(page);
  await mockMe(page);
  // Grant the two detail reads and every detail action except evals.retire.
  await mockManifest(page, [
    ...EVAL_READS,
    ...DETAIL_ACTIONS.filter((action) => action !== RETIRE_ACTION),
  ]);
  await mockRead(page, "evals.get", EVAL_RECORD);
  await mockRead(page, "eval_cases.list", { items: [] });
  // The granted write (eval_cases.create) is described on open; keep that request mocked too.
  await mockDescribe(page, { type: "object", properties: {}, required: [] });

  await page.goto("/");
  await signedIn(page);
  await openScreen(page, EVAL_PATH, EVAL_LEVEL);
  await settleScreen(page, EVAL_PATH, readCount("/evals/:eval_id"));

  // The seven granted actions each draw a control.
  const drawn = DETAIL_ACTIONS.filter((action) => action !== RETIRE_ACTION).map(
    (action) => `dest.action.${actionSlug(action)}`,
  );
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
  expect(controls, "exactly the seven granted actions draw a control").toEqual([...drawn].sort());

  // The withheld action draws nothing at all.
  expect(
    nodes[`dest.action.${actionSlug(RETIRE_ACTION)}`],
    "an ungranted action draws no control",
  ).toBeUndefined();
  // And nothing is issued against it — neither a describe nor an invoke.
  expect(
    recorded.some((row) => row.pathname.startsWith(`/api/actions/${RETIRE_ACTION}/`)),
    "an ungranted action issues no describe/invoke",
  ).toBe(false);
});

test("@verify=W4.4 the demo draws no eval control and stays off /api", async ({ page }) => {
  test.setTimeout(t(180_000));
  // The signed-out boot (demo.destinations.spec.ts): a fresh context holds no dev cookie.
  const recorded = record(page);
  await page.goto("/");
  await waitForBridge(page);
  expect((await platform(page)).status).toBe("signed-out");

  await openScreen(page, "/evals", EVAL_LEVEL);
  await waitForNode(page, "dest.demo.label");
  // The demo answers the screen's reads from its store (or says it has no rows for one); the
  // screen is settled once every one reaches a terminal state.
  await settleScreen(page, "/evals", readCount("/evals"));

  const nodes = await uiNodes(page);
  expect(nodes["dest.demo.label"], "the demo label marks the signed-out screen").toBeDefined();
  expect(
    Object.keys(nodes).filter((key) => key.startsWith("dest.action.")),
    "the demo models no eval action, so none is drawn",
  ).toHaveLength(0);
  expect(
    recorded.filter((row) => row.pathname.startsWith("/api/")),
    "the demo must never call /api",
  ).toHaveLength(0);
});
