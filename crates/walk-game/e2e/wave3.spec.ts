import { expect, test, type Page } from "@playwright/test";
import { readCount } from "./catalogue";
import { placement } from "./panel";
import { t } from "./timeouts";

// Issue #2391 (wave 3 of the GEMBA-WALK rollout): the Tools screen's destructive row action and
// the Organisation screen's grant surface. The manifest is the contract — a granted action draws
// a control and an ungranted one draws nothing and calls nothing. A destructive row action
// carries an approval id (the confirmation gate): a submit without one is refused locally, never
// sent, and the second submit rides the row's held version as If-Match plus the approval id. The
// signed-out demo draws no action control and stays off `/api`.
//
//   @verify=W3.3 tool_bindings.retire refuses without the approval id
//   @verify=W3.4 an ungranted organisation action draws nothing
//
// The harness is jobs.spec.ts's: the dev sign-in through the panel, `/api/me` and `/api/actions`
// answered here so the manifest can be produced exactly, a click sent only after the panel's
// rectangles settle, and a control scrolled into the panel's visible band before it is clicked.
// No request reaches the real server: every read and invocation the screen issues is mocked, and
// every request is recorded (with its headers, so If-Match is assertable).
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

// `/tools` is catalog level 2 and reads three actions in this order: tools.list (0),
// tool_bindings.list (1), toolkits.list (2). The bindings table — the one that offers
// tool_bindings.retire — is read index 1.
const TOOLS_PATH = "/tools";
const TOOLS_LEVEL = 2;
const TOOLS_READS = ["tools.list", "tool_bindings.list", "toolkits.list"] as const;
const BINDINGS_READ_INDEX = 1;

// `/organisation` is catalog level 2 and reads industries.list (0), departments.list (1),
// job_catalogue.list (2).
const ORG_PATH = "/organisation";
const ORG_LEVEL = 2;
const ORG_READS = ["industries.list", "departments.list", "job_catalogue.list"] as const;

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
          subject: "sub-wave3-actions",
          display_name: "Wave 3 Player",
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

test("@verify=W3.3 tool_bindings.retire refuses without the approval id", async ({ page }) => {
  test.setTimeout(t(180_000));
  const recorded = record(page);
  await mockMe(page);
  // Grant the three tools reads and tool_bindings.retire; tool_bindings.update stays ungranted.
  await mockManifest(page, [...TOOLS_READS, "tool_bindings.retire"]);
  await mockRead(page, "tools.list", []);
  // The bindings read answers one row: its id and held version ride the opened form.
  await mockRead(page, "tool_bindings.list", [{ id: "binding-a", version: 4 }]);
  await mockRead(page, "toolkits.list", []);
  // The action's own schema; the destructive confirmation gate adds the approval id field.
  await mockDescribe(page, { type: "object", properties: {}, required: [] });
  await mockInvocation(page, "tool_bindings.retire");

  await page.goto("/");
  await signedIn(page);
  await openScreen(page, TOOLS_PATH, TOOLS_LEVEL);
  await settleScreen(page, TOOLS_PATH, readCount(TOOLS_PATH));

  const rowKey = `dest.row.${BINDINGS_READ_INDEX}.0.0.tool-bindings-retire`;
  await waitForNode(page, rowKey);
  await clickKey(page, rowKey);
  await waitForNode(page, "dest.action.tool-bindings-retire.submit");
  await page.waitForFunction(
    () => {
      const action = window.__walkGame?.destinations?.()?.action;
      return action?.action === "tool_bindings.retire" && action.state !== "loading";
    },
    undefined,
    { timeout: t(20_000) },
  );

  // Submit without the approval id: the destructive gate refuses locally, nothing is sent.
  await clickKey(page, "dest.action.tool-bindings-retire.submit");
  // The refusal is the JS shell's own words (`shell.js` throws exactly this sentence), never an
  // error code: the outcome line is what a player reads, so it is asserted verbatim.
  await page.waitForFunction(
    () =>
      window.__walkGame?.destinations?.()?.action?.outcome ===
      "an approval id is required for a destructive action",
    undefined,
    { timeout: t(20_000) },
  );
  expect(
    recorded.filter(
      (row) => row.pathname === "/api/actions/tool_bindings.retire/invocations",
    ),
    "an approval-less submit sends no invocation",
  ).toHaveLength(0);

  // Provide the approval id and submit again: now the invocation rides If-Match and the id.
  await typeInto(page, "dest.action.tool-bindings-retire.approval_id", "apr-1");
  await clickKey(page, "dest.action.tool-bindings-retire.submit");

  await expect
    .poll(
      () =>
        recorded.some(
          (row) => row.pathname === "/api/actions/tool_bindings.retire/invocations",
        ),
      { timeout: t(20_000) },
    )
    .toBe(true);
  const sent = invocation(recorded, "tool_bindings.retire");
  expect(sent, "the retire must reach the action contract").toBeTruthy();
  expect(sent!.headers["if-match"], "the row's held version rides If-Match").toBe("4");
  const body = bodyOf(sent!) as { approval_id?: string; input?: Record<string, unknown> };
  // The id must ride the invocation's top-level `approval_id`, never inside the input.
  expect(body.approval_id, "the approval id is the invocation's own field").toBe("apr-1");
  expect(body.input?.approval_id, "the id is stripped out of the input").toBeUndefined();
});

test("@verify=W3.4 an ungranted organisation action draws nothing", async ({ page }) => {
  test.setTimeout(t(180_000));
  const recorded = record(page);
  await mockMe(page);
  // Grant the three organisation reads and two of the three actions; withhold approval_policies.set.
  await mockManifest(page, [...ORG_READS, "departments.create", "job_catalogue.create"]);
  await mockRead(page, "industries.list", []);
  await mockRead(page, "departments.list", []);
  await mockRead(page, "job_catalogue.list", []);

  await page.goto("/");
  await signedIn(page);
  await openScreen(page, ORG_PATH, ORG_LEVEL);
  await settleScreen(page, ORG_PATH, readCount(ORG_PATH));

  // A granted action draws its control; the withheld one draws nothing at all.
  await waitForNode(page, "dest.action.departments-create");
  const nodes = await uiNodes(page);
  expect(
    nodes["dest.action.approval-policies-set"],
    "an ungranted action draws no control",
  ).toBeUndefined();
  // And it issues neither a describe nor an invoke — in the URL or in any request body.
  expect(
    recorded.some(
      (row) =>
        row.url.includes("approval_policies.set") ||
        (row.body ?? "").includes("approval_policies.set"),
    ),
    "an ungranted action issues no describe/invoke",
  ).toBe(false);
});
