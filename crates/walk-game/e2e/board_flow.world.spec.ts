import { expect, test, type Page } from "@playwright/test";
import { t } from "./timeouts";
import { sealApi } from "./fixture";

// #3676 — the Board flow panel on `/board/:board_id`:
//
//   BGG.22 — lane WIP policy (wip_limit against card_count, no invented limit), flow
//            summary from metrics.flow and blocked cards
//   BGG.23 — the board's coach queue items, an item opens /improve, and a denied or
//            refused read is shown honestly while the board stays usable
//
// The board and cards reads are the section's two GETs; the panel reads boards.get,
// metrics.flow, coach.list and messages.list through the action mock. The spec drives keyed
// controls through `window.__walkGame.ui()` and never a pixel.

type Rect = [number, number, number, number];
type ActionInput = Record<string, unknown>;

type Ui = {
  frame: number;
  nodes: Record<string, Rect>;
  texts: Record<string, string>;
};

type Platform = { status: string; manifestCount: number };

type Game = {
  ui: () => Ui;
  platform?: () => Platform;
};

type ActionCall = { action: string; input: ActionInput };

const TENANT = { tenant_id: "a1", slug: "board-flow", name: "Board flow", role: "member" };
const PRINCIPAL = { id: "p1", display_name: "Player", subject: "dev:player" };

const boardView = {
  board: { id: "b1", project_id: "p1", name: "Delivery board", version: 4 },
  lists: [
    {
      list: { id: "l1", board_id: "b1", name: "Active", kind: "active", position: 1, color: null, wip_limit: 1, version: 3 },
      card_count: 2,
    },
    {
      list: { id: "l2", board_id: "b1", name: "Waiting", kind: "waiting", position: 2, color: null, wip_limit: null, version: 2 },
      card_count: 1,
    },
    {
      list: { id: "l3", board_id: "b1", name: "Done", kind: "done", position: 3, color: null, wip_limit: 5, version: 1 },
      card_count: 1,
    },
  ],
  labels: [],
  fields: [],
  members: [],
};

const cardsPage = {
  items: [
    {
      id: "c1",
      board_id: "b1",
      list_id: "l1",
      name: "Draft spec",
      card_type_code: "task",
      status: "active",
      position: 1,
      version: 2,
      task_lists: [
        {
          id: "tl1",
          tasks: [
            { id: "t1", task_list_id: "tl1", name: "Read", status: "todo", done: false, position: 1, version: 1 },
            { id: "t2", task_list_id: "tl1", name: "Platform", status: "blocked", blocker: "waiting on platform", done: false, position: 2, version: 1 },
          ],
        },
      ],
    },
    {
      id: "c2",
      board_id: "b1",
      list_id: "l2",
      name: "Ship",
      card_type_code: "task",
      status: "active",
      position: 2,
      version: 1,
      task_lists: [
        {
          id: "tl2",
          tasks: [{ id: "t3", task_list_id: "tl2", name: "Deploy", status: "blocked", done: false, position: 1, version: 1 }],
        },
      ],
    },
    {
      id: "c3",
      board_id: "b1",
      list_id: "l3",
      name: "Notes",
      card_type_code: "task",
      status: "done",
      position: 3,
      version: 1,
      task_lists: [
        {
          id: "tl3",
          tasks: [{ id: "t4", task_list_id: "tl3", name: "Write", status: "done", done: true, position: 1, version: 1 }],
        },
      ],
    },
  ],
  next_cursor: null,
};

const flow = {
  wip: 3,
  throughput: 4,
  lead_time_seconds: 600.0,
  cycle_time_seconds: 300.0,
  queue_time_seconds: null,
  block_time_seconds: 120.0,
  flow_efficiency: 0.5,
  rework_count: 3,
  total_count: 6,
  rework_rate: 0.5,
  knowledge_pack_hit_rate: null,
  knowledge_lesson_promotion_rate: null,
  unavailable: [{ metric: "queue_time", reason: "no ledger yet" }],
};

const coachQueue = {
  items: [
    {
      id: "i1",
      coach_card_id: "cc1",
      interrupted_card_id: "c1",
      signature: "run.timeout|agent",
      triage_class: null,
      confidence: null,
      narrative: null,
      state: "open",
      approval_id: null,
      window_ends_at: "2026-12-26T00:00:00Z",
      escalated_at: null,
      created_at: "2026-12-25T00:00:00Z",
      remedy: null,
    },
    {
      id: "i2",
      coach_card_id: "cc2",
      interrupted_card_id: "c9",
      signature: "other.project",
      triage_class: null,
      state: "open",
      remedy: null,
    },
    {
      id: "i3",
      coach_card_id: "cc3",
      interrupted_card_id: "c2",
      signature: "gate.rejected|review",
      triage_class: "conveyor_defect",
      state: "remedied",
      remedy: { id: "r1", remedy_class: "retry", detail: {}, created_at: "2026-12-25T01:00:00Z" },
    },
  ],
};

const threads = {
  threads: [
    {
      id: "t1",
      subject_kind: "card",
      subject_id: "c1",
      position_id: "pos123456789",
      status: "open",
      meta: {},
      version: 1,
      created_at: "2026-12-25T00:00:00Z",
      updated_at: "2026-12-25T00:00:00Z",
    },
    {
      id: "t2",
      subject_kind: "card",
      subject_id: "c9",
      position_id: "pos2",
      status: "open",
      meta: {},
      version: 1,
      created_at: "2026-12-25T00:00:00Z",
      updated_at: "2026-12-25T00:00:00Z",
    },
  ],
  messages: [],
};

/** Signs a page into the mocked tenant with the given manifest and action outputs. */
async function fixture(
  page: Page,
  options: {
    manifest?: string[];
    refuse?: Record<string, { status: number; detail: string }>;
  } = {},
): Promise<ActionCall[]> {
  const calls: ActionCall[] = [];
  const manifest = options.manifest ?? ["boards.get", "metrics.flow", "coach.list", "messages.list"];
  const outputs: Record<string, unknown> = {
    "boards.get": boardView,
    "metrics.flow": flow,
    "coach.list": coachQueue,
    "messages.list": threads,
    "lessons.list": { items: [] },
    "kata.list": { items: [] },
  };
  const refuse = options.refuse ?? {};
  await sealApi(page);
  await page.context().addCookies([
    { name: "conveyor_dev", value: "board-flow-fixture", url: "http://127.0.0.1:8977" },
  ]);
  await page.route("**/config.json", (route) =>
    route.fulfill({ json: { client_id: "conveyor-game", dev_auth: true, issuer: "" } }),
  );
  await page.route("**/__dev/login", (route) => route.fulfill({ json: { ok: true } }));
  await page.route("**/api/me", (route) =>
    route.fulfill({
      json: { principal: PRINCIPAL, memberships: [TENANT], active_tenant: TENANT },
    }),
  );
  await page.route(/\/api\/boards\/b1\/cards(\?|$)/, (route) => route.fulfill({ json: cardsPage }));
  await page.route(/\/api\/boards\/b1$/, (route) => route.fulfill({ json: boardView }));
  await page.route("**/api/actions", (route) =>
    route.fulfill({
      json: { actions: manifest.map((name) => ({ name, idempotent: true })) },
    }),
  );
  await page.route("**/api/actions/*/invocations", async (route) => {
    const request = route.request();
    const action = new URL(request.url()).pathname.split("/")[3];
    const body = request.postDataJSON() as { input?: ActionInput } | null;
    calls.push({ action, input: body?.input ?? {} });
    const failure = refuse[action];
    if (failure) {
      await route.fulfill({
        status: failure.status,
        json: {
          type: "action-refused",
          title: "Forbidden",
          status: failure.status,
          detail: failure.detail,
          request_id: "req-1",
          instance: `/api/actions/${action}/invocations`,
        },
      });
      return;
    }
    await route.fulfill({ json: { output: outputs[action] ?? { items: [] } } });
  });
  return calls;
}

async function openGame(page: Page): Promise<void> {
  await page.goto("/");
  await page.waitForFunction(() => {
    const game = (window as unknown as { __walkGame?: Game }).__walkGame;
    return game !== undefined && game.ui !== undefined && game.ui().frame > 10;
  });
  const canvas = await page.locator("#walk-game-canvas").boundingBox();
  expect(canvas).not.toBeNull();
  await page.mouse.click(canvas!.x + canvas!.width / 2, canvas!.y + canvas!.height - 40);
  await page.waitForTimeout(300);
}

async function snapshot(page: Page): Promise<Ui> {
  return page.evaluate(() => (window as unknown as { __walkGame?: Game }).__walkGame!.ui());
}

async function waitNode(page: Page, key: string): Promise<void> {
  await page.waitForFunction(
    (key) => {
      const game = (window as unknown as { __walkGame?: Game }).__walkGame;
      return game !== undefined && game.ui !== undefined && key in game.ui().nodes;
    },
    key,
    { timeout: t(20_000) },
  );
}

async function text(page: Page, key: string, value: string): Promise<void> {
  await expect.poll(async () => (await snapshot(page)).texts[key]).toBe(value);
}

async function signedIn(page: Page): Promise<void> {
  const status = () =>
    page.evaluate(
      () =>
        (window as unknown as { __walkGame?: Game }).__walkGame?.platform?.() ?? {
          status: "missing",
          manifestCount: 0,
        },
    );
  if ((await status()).status !== "signed-in") {
    await clickVisible(page, "platform.signin");
    await page.waitForFunction(
      () => {
        const bridge = (window as unknown as { __walkGame?: Game }).__walkGame?.platform?.();
        return bridge !== undefined && bridge.status === "signed-in" && bridge.manifestCount > 0;
      },
      undefined,
      { timeout: t(30_000) },
    );
  }
}

/** Scrolls the destination panel until the keyed control is in the visible band, then clicks it. */
async function clickVisible(page: Page, key: string): Promise<void> {
  const canvas = (await page.locator("#walk-game-canvas").boundingBox())!;
  for (let attempt = 0; attempt < 16; attempt += 1) {
    await waitNode(page, key);
    const { nodes } = await snapshot(page);
    const [x, y, width, height] = nodes[key];
    // Sections is pinned in the header. Scrolling only moves the board beneath it.
    const header = nodes["dest.header"];
    const top = header && key !== "dest.sections" ? header[1] + header[3] : 0;
    if (width > 0 && height > 0 && y >= top && y + height <= canvas.height - 18) {
      await page.mouse.move(canvas.x + x + width / 2, canvas.y + y + height / 2);
      await page.waitForTimeout(120);
      await page.mouse.down();
      await page.waitForTimeout(120);
      await page.mouse.up();
      return;
    }
    await page.mouse.move(canvas.x + canvas.width / 2, canvas.y + canvas.height / 2);
    await page.mouse.wheel(0, y < top ? -320 : 320);
    await page.waitForTimeout(150);
  }
  throw new Error(`control is outside the visible panel: ${key}`);
}

async function openBoard(page: Page): Promise<void> {
  await openGame(page);
  await signedIn(page);
  await page.evaluate(() => {
    window.location.hash = "#/floor/4/dest/board/b1";
  });
}

test("the board shows each lane's WIP limit against its card count and the flow and blocked summary", async ({ page }) => {
  test.setTimeout(t(150_000));
  const calls = await fixture(page);
  await openBoard(page);
  await waitNode(page, "board.policy.0");
  // A collapsed caption can push the whole board below the fold.
  await expect.poll(async () => {
    const rect = (await snapshot(page)).nodes["dest.sources"];
    return rect && rect[3] > 0 && rect[2] > rect[3];
  }).toBe(true);
  await text(page, "board.policy.0", "Active - 2 cards - WIP limit 1 - over limit");
  await text(page, "board.policy.1", "Waiting - 1 card - no WIP limit");
  await text(page, "board.policy.2", "Done - 1 card - WIP limit 5");
  await text(page, "board.flow.0", "WIP - 3");
  await text(page, "board.flow.1", "Throughput - 4");
  await text(page, "board.flow.2", "Blocked time - 120s");
  await text(page, "board.flow.3", "Lead time - 600s");
  await text(page, "board.flow.4", "Flow efficiency - 50%");
  await text(page, "board.flow.5", "Rework - 3 of 6 runs - 50%");
  await text(page, "board.flow.6", "queue_time - not computed - no ledger yet");
  await text(page, "board.blocked.0", "Draft spec - blocked - waiting on platform");
  await text(page, "board.blocked.1", "Ship - blocked");
  // The metrics.flow pointer resolves against the board view's project_id.
  expect(calls.find((call) => call.action === "metrics.flow")?.input).toEqual({
    project_id: "p1",
  });
  await waitNode(page, "dest.board.lane.l1");
  await waitNode(page, "dest.board.lane.l2");
  await page.screenshot({path:test.info().outputPath("kanban.png")});
  await expect.poll(async () => (await snapshot(page)).texts["dest.board.checklists"]).toContain("1/4 tasks complete");
  await clickVisible(page, "dest.board.filter.unfinished");
  await expect.poll(async () => (await snapshot(page)).nodes["dest.board.lane.l3"]?.[2] ?? 0).toBe(0);
  await expect.poll(async () => (await snapshot(page)).nodes["dest.board.lane.l2"]?.[2]).toBeGreaterThan(0);
  await clickVisible(page, "dest.board.filter.over");
  await expect.poll(async () => (await snapshot(page)).nodes["dest.board.lane.l2"]?.[2] ?? 0).toBe(0);
  await clickVisible(page, "dest.board.filter.all");
  await expect.poll(async () => (await snapshot(page)).nodes["dest.board.lane.l2"]?.[2]).toBeGreaterThan(0);
  await clickVisible(page, "dest.sections");
  await clickVisible(page, "dest.jump.board.flow.0");
  await expect.poll(async () => (await snapshot(page)).nodes["board.flow.0"]?.[1]).toBeLessThan(600);
  await page.screenshot({path:test.info().outputPath("flow.png")});
});

test("the board shows its coach queue and opens an item at the Improve screen", async ({ page }) => {
  test.setTimeout(t(150_000));
  await fixture(page);
  await openBoard(page);
  await waitNode(page, "board.coach.0");
  await text(page, "board.coach.0", "run.timeout|agent - open - untriaged - no remedy recorded");
  await text(page, "board.coach.1", "gate.rejected|review - remedied - conveyor_defect - retry");
  expect((await snapshot(page)).texts["board.coach.2"]).toBeUndefined();
  await text(page, "board.collab.0", "Draft spec - open - card thread - seat pos12345");
  await clickVisible(page, "board.coach.open.1");
  await expect.poll(async () => page.url(), { timeout: t(20_000) }).toContain("/dest/improve");
  await expect
    .poll(async () => (await snapshot(page)).texts["dest.title"], { timeout: t(20_000) })
    .toBe("Improve");
});

test("the board shows a refused coach read verbatim and keeps its cards usable", async ({ page }) => {
  test.setTimeout(t(150_000));
  await fixture(page, {
    refuse: { "coach.list": { status: 403, detail: "coach.list refused for this role" } },
  });
  await openBoard(page);
  await waitNode(page, "board.coach.problem");
  await expect
    .poll(async () => (await snapshot(page)).texts["board.coach.problem"] ?? "")
    .toContain("coach.list refused for this role");
  await text(page, "board.policy.0", "Active - 2 cards - WIP limit 1 - over limit");
  await text(page, "board.flow.0", "WIP - 3");
  await text(page, "board.blocked.0", "Draft spec - blocked - waiting on platform");
  await waitNode(page, "dest.board.lane.l1");
});

test("the board shows an ungranted flow and coach read as denied", async ({ page }) => {
  test.setTimeout(t(150_000));
  await fixture(page, { manifest: ["boards.get"] });
  await openBoard(page);
  await waitNode(page, "board.flow.denied");
  await text(page, "board.flow.denied", "Not granted for this role.");
  await text(page, "board.coach.denied", "Not granted for this role.");
  await text(page, "board.collab.denied", "Not granted for this role.");
  expect((await snapshot(page)).texts["board.flow.0"]).toBeUndefined();
  expect((await snapshot(page)).texts["board.coach.0"]).toBeUndefined();
  await text(page, "board.policy.0", "Active - 2 cards - WIP limit 1 - over limit");
  await text(page, "board.blocked.0", "Draft spec - blocked - waiting on platform");
});
