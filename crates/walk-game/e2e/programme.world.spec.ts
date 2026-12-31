import { expect, test, type Page } from "@playwright/test";
import { t } from "./timeouts";
import { sealApi } from "./fixture";

// #3672: the Portfolio dashboard at /portfolio and the Programme dashboard at
// /portfolio/:programme_id. The suite drives the real wasm app through `window.__walkGame.ui()`
// with `/api/me`, the action manifest and every invocation answered from fixtures: the settled
// portfolio reads grouped into the investment queue, budget and capacity, stakeholders and
// scoped organisation/RACI, and the settled programme reads grouped into the delivery timeline,
// benefits, metrics, streams, stakeholders and scoped RACI, with denied or refused reads shown
// honestly.

type Rect = [number, number, number, number];

type Ui = {
  frame: number;
  modal: string | null;
  texts: Record<string, string>;
  nodes: Record<string, Rect>;
  scrolls: Record<string, number>;
};

type State = {
  floor: number;
  avatar: [number, number];
  firstPerson: boolean;
  selected: string | null;
  sheetOpen: boolean;
  frame: number;
};

type ShellPlatform = {
  status: string;
  manifestCount: number;
  route?: { hash?: string };
};

declare global {
  interface Window {
    __walkGame: {
      state: () => State;
      ui: () => Ui;
      platform: () => ShellPlatform;
    };
  }
}

const SHELL_TENANT = {
  tenant_id: "a1",
  slug: "nonagentic",
  name: "Nonagentic",
  role: "member",
};
const SHELL_PRINCIPAL = { id: "p1", display_name: "Alice", subject: "dev:alice" };

const PROGRAMME_ID = "11111111-1111-4111-8111-111111111111";
const PROJECT_ID = "proj111111111111411181111111111111";
const STREAM_ID = "22222222-2222-4222-8222-222222222222";
const PORTFOLIO_HASH = "#/floor/2/dest/portfolio";
const PROGRAMME_HASH = `#/floor/2/dest/portfolio/${PROGRAMME_ID}`;

async function openGame(page: Page): Promise<void> {
  await page.goto("/");
  await page.waitForFunction(() => {
    const game = window.__walkGame;
    return game !== undefined && game.ui !== undefined && game.ui().frame > 10;
  });
  const canvas = await page.locator("#walk-game-canvas").boundingBox();
  expect(canvas).not.toBeNull();
  await page.mouse.click(canvas!.x + canvas!.width / 2, canvas!.y + canvas!.height - 40);
  await page.waitForTimeout(300);
}

async function snapshot(page: Page): Promise<Ui> {
  return page.evaluate(() => window.__walkGame.ui());
}

async function waitNode(page: Page, key: string): Promise<void> {
  await page.waitForFunction(
    (key) => {
      const game = window.__walkGame;
      return game !== undefined && game.ui !== undefined && key in game.ui().nodes;
    },
    key,
    { timeout: t(20_000) },
  );
}

async function nodeRect(page: Page, key: string): Promise<Rect> {
  const rect = await page.evaluate((key) => {
    const game = window.__walkGame;
    return game ? (game.ui().nodes[key] ?? null) : null;
  }, key);
  expect(rect, `node ${key} is on screen`).not.toBeNull();
  return rect as Rect;
}

async function clickNode(page: Page, key: string): Promise<void> {
  let rect = await nodeRect(page, key);
  for (let attempt = 0; attempt < 8; attempt += 1) {
    await page.waitForTimeout(80);
    const next = await nodeRect(page, key);
    if (next.every((value, index) => value === rect[index])) break;
    rect = next;
  }
  const x = rect[0] + rect[2] / 2;
  const y = rect[1] + rect[3] / 2;
  const canvas = await page.locator("#walk-game-canvas").boundingBox();
  expect(canvas).not.toBeNull();
  if (x < 0 || x >= canvas!.width || y < 0 || y >= canvas!.height) {
    throw new Error(
      `refusing a click outside the canvas: node=${key} rect=${JSON.stringify(rect)} point=(${x},${y})`,
    );
  }
  await page.mouse.move(canvas!.x + x, canvas!.y + y);
  await page.waitForTimeout(120);
  await page.mouse.down();
  await page.waitForTimeout(80);
  await page.mouse.up();
  await page.waitForTimeout(120);
}

async function shellSignedIn(page: Page): Promise<ShellPlatform> {
  const status = async () => page.evaluate(() => window.__walkGame.platform());
  if ((await status()).status !== "signed-in") {
    await clickNode(page, "platform.signin");
    await page.waitForFunction(
      () => {
        const bridge = (
          window as unknown as { __walkGame?: { platform?: () => ShellPlatform } }
        ).__walkGame?.platform?.();
        return bridge !== undefined && bridge.status === "signed-in" && bridge.manifestCount > 0;
      },
      undefined,
      { timeout: t(30_000) },
    );
  }
  return status();
}

type ActionCall = { action: string; input: Record<string, unknown> };
type Failure = { action: string; status: number; body: unknown };

const ALL_DASHBOARD = [
  "portfolios.list",
  "programmes.list",
  "portfolio.in_flight",
  "value_stream_budgets.list",
  "stakeholders.list",
  "metrics.flow",
  "positions.chart",
  "raci.matrix",
  "programmes.get",
  "benefits.list",
  "tranches.list",
  "metrics.programme",
  "programmes.stream_list",
];

/**
 * Signs a page into a mocked dev tenant whose portfolio and programme reads answer from
 * fixtures: one in-flight project and programme with derived progress, one value-stream budget,
 * one stakeholder, flow metrics with one unavailable figure, one tenant and one programme seat,
 * a RACI matrix, one benefit, one tranche, one programme metric set and one stream.
 */
async function dashboardFixture(
  page: Page,
  options: { manifest?: string[] } = {},
): Promise<{ calls: ActionCall[]; failNext: (failure: Failure) => void }> {
  const calls: ActionCall[] = [];
  const manifest = options.manifest ?? ALL_DASHBOARD;
  let failure: Failure | null = null;
  await sealApi(page);
  await page.context().addCookies([
    { name: "conveyor_dev", value: "programme-fixture", url: "http://127.0.0.1:8977" },
  ]);
  await page.route("**/config.json", (route) =>
    route.fulfill({ json: { client_id: "conveyor-game", dev_auth: true, issuer: "" } }),
  );
  await page.route("**/__dev/login", (route) => route.fulfill({ json: { ok: true } }));
  await page.route("**/api/me", (route) =>
    route.fulfill({
      json: {
        principal: SHELL_PRINCIPAL,
        memberships: [SHELL_TENANT],
        active_tenant: SHELL_TENANT,
      },
    }),
  );
  await page.route("**/api/actions", (route) =>
    route.fulfill({
      json: { actions: manifest.map((name) => ({ name, idempotent: true })) },
    }),
  );
  await page.route("**/api/actions/*/invocations", async (route) => {
    const request = route.request();
    const action = new URL(request.url()).pathname.split("/")[3];
    const body = request.postDataJSON() as { input?: Record<string, unknown> } | null;
    const input = body?.input ?? {};
    calls.push({ action, input });
    if (failure && failure.action === action) {
      const answer = failure;
      failure = null;
      await route.fulfill({ status: answer.status, json: answer.body });
      return;
    }
    let output: unknown = { items: [] };
    if (action === "portfolios.list") {
      output = {
        items: [{ id: "pf1", name: "Core portfolio", status: "active", version: 1 }],
        next_cursor: null,
      };
    } else if (action === "programmes.list") {
      output = {
        items: [
          {
            id: PROGRAMME_ID,
            name: "Platform programme",
            status: "active",
            owner_user_id: "owner123456",
            version: 2,
            updated_at: "2026-12-20T10:00:00Z",
          },
        ],
        next_cursor: null,
      };
    } else if (action === "portfolio.in_flight") {
      output = {
        items: [
          {
            id: PROJECT_ID,
            key: "PROJ-1",
            name: "Delivery pilot",
            status: "active",
            programme_id: PROGRAMME_ID,
            version: 3,
          },
        ],
        programmes: [
          { id: PROGRAMME_ID, name: "Platform programme", status: "active", version: 2 },
        ],
        progress: {
          portfolio: { done: 5, total: 12, state: "in_progress", unproven: 0, inconsistent: 0 },
          project: { [PROJECT_ID]: { done: 2, total: 4, state: "in_progress" } },
          programme: { [PROGRAMME_ID]: { done: 3, total: 5, state: "in_progress" } },
        },
        project_activity: {},
        next_cursor: null,
      };
    } else if (action === "value_stream_budgets.list") {
      output = {
        items: [
          {
            id: "vb1",
            value_stream_id: STREAM_ID,
            label: "Platform budget",
            amount_cents: 125000,
          },
        ],
      };
    } else if (action === "stakeholders.list") {
      output = {
        items: [
          {
            id: "sh1",
            project_id: PROJECT_ID,
            name: "Dana Stakeholder",
            role: "sponsor",
          },
        ],
        next_cursor: null,
      };
    } else if (action === "metrics.flow") {
      output = {
        wip: 3,
        throughput: 5,
        lead_time_seconds: 3600,
        rework_count: 1,
        total_count: 10,
        unavailable: [{ metric: "flow_efficiency", reason: "no stage ledger yet" }],
      };
    } else if (action === "positions.chart") {
      if (input.scope_kind === "programme") {
        output = {
          scope_kind: "programme",
          nodes: [
            {
              id: "s2",
              title: "Programme lead",
              scope_kind: "programme",
              status: "active",
              holder_user_id: "holder999999",
            },
          ],
          edges: [],
        };
      } else {
        output = {
          scope_kind: "tenant",
          nodes: [
            {
              id: "s1",
              title: "Chief architect",
              scope_kind: "tenant",
              status: "active",
              holder_user_id: "holder123456",
            },
          ],
          edges: [],
        };
      }
    } else if (action === "raci.matrix") {
      if (input.subject_kind === "programme") {
        output = {
          sole_holder: false,
          positions: [{ position_id: "pos1", title: "Sponsor" }],
          rows: [
            {
              subject_kind: "programme",
              subject_id: PROGRAMME_ID,
              cells: [{ position_id: "pos1", letter: "A" }],
              complete: true,
            },
          ],
        };
      } else {
        output = {
          sole_holder: false,
          positions: [
            { position_id: "pos1", title: "Sponsor" },
            { position_id: "pos2", title: "Delivery lead" },
          ],
          rows: [
            {
              subject_kind: "programme",
              subject_id: PROGRAMME_ID,
              cells: [
                { position_id: "pos1", letter: "A" },
                { position_id: "pos2", letter: "R" },
              ],
              complete: true,
            },
          ],
        };
      }
    } else if (action === "programmes.get") {
      output = {
        id: PROGRAMME_ID,
        name: "Platform programme",
        status: "active",
        owner_user_id: "owner123456",
        version: 2,
        updated_at: "2026-12-20T10:00:00Z",
      };
    } else if (action === "benefits.list") {
      output = {
        items: [
          {
            id: "b1",
            programme_id: PROGRAMME_ID,
            reference: "B1",
            description: "Faster flow",
            category: "efficiency",
            status: "active",
          },
        ],
        next_cursor: null,
      };
    } else if (action === "tranches.list") {
      output = {
        items: [
          {
            id: "t1",
            programme_id: PROGRAMME_ID,
            number: 1,
            name: "Inception",
            state: "active",
            review_at: "2026-11-30T00:00:00Z",
          },
        ],
        next_cursor: null,
      };
    } else if (action === "metrics.programme") {
      output = {
        realised: 1,
        planned: 2,
        benefit_ratio: 0.5,
        benefit_at_risk: [{ reference: "B2", via_project: PROJECT_ID }],
        risks: [{ id: "r1" }, { id: "r2" }],
        risks_overdue: 1,
        runs: 4,
        tokens: 1200,
        rework: {
          returned_units: 1,
          completed_units: 4,
          retried_units: 1,
          rework_per_100_completed_units: 25,
        },
      };
    } else if (action === "programmes.stream_list") {
      output = {
        items: [
          { id: "st1", programme_id: PROGRAMME_ID, code: "S1", title: "Delivery" },
        ],
        next_cursor: null,
      };
    }
    await route.fulfill({ json: { output } });
  });
  return {
    calls,
    failNext: (next) => {
      failure = next;
    },
  };
}

async function openHash(page: Page, hash: string): Promise<void> {
  await page.evaluate((hash) => {
    window.location.hash = hash;
  }, hash);
}

test("the portfolio dashboard shows the investment queue, budget and capacity, stakeholders and scoped organisation", async ({
  page,
}) => {
  test.setTimeout(t(240_000));
  const fixture = await dashboardFixture(page);
  await openGame(page);
  await shellSignedIn(page);
  await openHash(page, PORTFOLIO_HASH);
  await waitNode(page, "pf.heading");
  await expect
    .poll(async () => (await snapshot(page)).texts["pf.heading"])
    .toBe("Portfolio dashboard");
  await expect
    .poll(async () => (await snapshot(page)).texts["pf.progress"])
    .toBe("Portfolio progress - 5 of 12 done - in_progress");
  await expect
    .poll(async () => (await snapshot(page)).texts["pf.queue.0"])
    .toBe("PROJ-1 Delivery pilot - active - programme 11111111 - 2/4 in_progress");
  await expect
    .poll(async () => (await snapshot(page)).texts["pf.programme.0"])
    .toBe("Platform programme - programme - active - 3/5 in_progress");
  // The budget summary is drawn from the granted value_stream_budgets.list read.
  await expect
    .poll(async () => (await snapshot(page)).texts["pf.budget.0"])
    .toBe("Platform budget - $1250.00 - value stream 22222222");
  await expect
    .poll(async () => (await snapshot(page)).texts["pf.flow.0"])
    .toBe("Flow - WIP 3 - throughput 5 - rework 1/10 - lead 3600.0s");
  await expect
    .poll(async () => (await snapshot(page)).texts["pf.flow.unavailable.0"])
    .toBe("flow_efficiency - unavailable - no stage ledger yet");
  await expect
    .poll(async () => (await snapshot(page)).texts["pf.stakeholder.0"])
    .toBe("Dana Stakeholder - sponsor - project proj1111");
  await expect
    .poll(async () => (await snapshot(page)).texts["pf.seat.0"])
    .toBe("Chief architect - tenant - active - holder holder12");
  await expect
    .poll(async () => (await snapshot(page)).texts["pf.raci.0"])
    .toBe("RACI - Sponsor, Delivery lead");
  await expect
    .poll(async () => (await snapshot(page)).texts["pf.raci.1"])
    .toBe("programme 11111111 - Sponsor:A, Delivery lead:R - complete");
  expect(fixture.calls.some((call) => call.action === "positions.chart" && call.input.scope_kind === "tenant")).toBe(true);
  expect(fixture.calls.some((call) => call.action === "raci.matrix")).toBe(true);
  expect(fixture.calls.some((call) => call.action === "value_stream_budgets.list")).toBe(true);

  await page.screenshot({ path: test.info().outputPath("portfolio.png") });
  // Reopen with value_stream_budgets.list refused: the refusal is shown verbatim and the
  // granted sections above still render.
  fixture.failNext({
    action: "value_stream_budgets.list",
    status: 403,
    body: {
      type: "forbidden",
      title: "Forbidden",
      status: 403,
      detail: "budget read refused for this role",
      request_id: "r1",
    },
  });
  await openHash(page, "#/floor/2/dest/programme");
  await expect
    .poll(async () => (await snapshot(page)).texts["dest.title"] ?? "")
    .toBe("Programme");
  await openHash(page, PORTFOLIO_HASH);
  await waitNode(page, "pf.budget.problem");
  await expect
    .poll(async () => (await snapshot(page)).texts["pf.budget.problem"] ?? "")
    .toContain("budget read refused for this role");
  expect((await snapshot(page)).nodes["pf.budget.0"]).toBeUndefined();
  await expect
    .poll(async () => (await snapshot(page)).texts["pf.queue.0"])
    .toBe("PROJ-1 Delivery pilot - active - programme 11111111 - 2/4 in_progress");
  await expect
    .poll(async () => (await snapshot(page)).texts["pf.raci.1"])
    .toBe("programme 11111111 - Sponsor:A, Delivery lead:R - complete");
});

test("the programme dashboard shows the benefits, tranches, metrics, streams, stakeholders and scoped RACI for the programme", async ({
  page,
}) => {
  test.setTimeout(t(240_000));
  const fixture = await dashboardFixture(page);
  await openGame(page);
  await shellSignedIn(page);
  await openHash(page, PROGRAMME_HASH);
  await waitNode(page, "pr.heading");
  await expect
    .poll(async () => (await snapshot(page)).texts["pr.heading"])
    .toBe("Programme dashboard");
  await expect
    .poll(async () => (await snapshot(page)).texts["pr.programme"])
    .toBe("Programme: Platform programme - active");
  await expect
    .poll(async () => (await snapshot(page)).texts["pr.tranche.0"])
    .toBe("Tranche 1: Inception - active - review 2026-11-30");
  await expect
    .poll(async () => (await snapshot(page)).texts["pr.benefit.0"])
    .toBe("B1: Faster flow - active - efficiency");
  await expect
    .poll(async () => (await snapshot(page)).texts["pr.metric.0"])
    .toBe("Benefits - realised 1 of 2 - 50% - 1 at risk");
  await expect
    .poll(async () => (await snapshot(page)).texts["pr.metric.1"])
    .toBe("Risks - 2 registered - 1 overdue");
  await expect
    .poll(async () => (await snapshot(page)).texts["pr.metric.2"])
    .toBe("Execution - 4 runs - 1200 tokens");
  await expect
    .poll(async () => (await snapshot(page)).texts["pr.metric.3"])
    .toBe("Rework - 1 of 4 units returned - 1 retried - 25.0 per 100");
  await expect
    .poll(async () => (await snapshot(page)).texts["pr.stream.0"])
    .toBe("S1: Delivery - stream");
  await expect
    .poll(async () => (await snapshot(page)).texts["pr.stakeholder.0"])
    .toBe("Dana Stakeholder - sponsor - project proj1111");
  await expect
    .poll(async () => (await snapshot(page)).texts["pr.seat.0"])
    .toBe("Programme lead - programme - active - holder holder99");
  await expect
    .poll(async () => (await snapshot(page)).texts["pr.raci.0"])
    .toBe("RACI - Sponsor");
  await expect
    .poll(async () => (await snapshot(page)).texts["pr.raci.1"])
    .toBe("programme 11111111 - Sponsor:A - complete");
  await page.screenshot({ path: test.info().outputPath("programme.png") });
  expect(fixture.calls.some((call) => call.action === "positions.chart" && call.input.scope_kind === "programme")).toBe(true);
  expect(fixture.calls.some((call) => call.action === "raci.matrix" && call.input.subject_kind === "programme")).toBe(true);
  expect(fixture.calls.some((call) => call.action === "benefits.list" && call.input.programme_id === PROGRAMME_ID)).toBe(true);

  // A refused read on reopening shows its verbatim refusal while the granted sections render.
  fixture.failNext({
    action: "tranches.list",
    status: 403,
    body: {
      type: "forbidden",
      title: "Forbidden",
      status: 403,
      detail: "tranches read refused for this role",
      request_id: "r2",
    },
  });
  await openHash(page, PORTFOLIO_HASH);
  await waitNode(page, "pf.heading");
  await openHash(page, PROGRAMME_HASH);
  await waitNode(page, "pr.tranche.problem");
  await expect
    .poll(async () => (await snapshot(page)).texts["pr.tranche.problem"] ?? "")
    .toContain("tranches read refused for this role");
  expect((await snapshot(page)).nodes["pr.tranche.0"]).toBeUndefined();
  await expect
    .poll(async () => (await snapshot(page)).texts["pr.benefit.0"])
    .toBe("B1: Faster flow - active - efficiency");
  await expect
    .poll(async () => (await snapshot(page)).texts["pr.programme"])
    .toBe("Programme: Platform programme - active");
});

test("the portfolio and programme dashboards show denied reads honestly and never fabricate rows", async ({
  page,
}) => {
  test.setTimeout(t(180_000));
  await dashboardFixture(page, {
    manifest: [
      "portfolios.list",
      "programmes.list",
      "portfolio.in_flight",
      "programmes.get",
      "benefits.list",
    ],
  });
  await openGame(page);
  await shellSignedIn(page);
  await openHash(page, PORTFOLIO_HASH);
  await waitNode(page, "pf.queue.0");
  await expect
    .poll(async () => (await snapshot(page)).texts["pf.queue.0"])
    .toBe("PROJ-1 Delivery pilot - active - programme 11111111 - 2/4 in_progress");
  let ui = await snapshot(page);
  for (const key of [
    "pf.budget.denied",
    "pf.flow.denied",
    "pf.stakeholder.denied",
    "pf.seat.denied",
    "pf.raci.denied",
  ]) {
    expect(ui.texts[key], `${key} is drawn`).toContain("Not granted for this role.");
  }
  expect(ui.nodes["pf.budget.0"]).toBeUndefined();
  expect(ui.nodes["pf.raci.0"]).toBeUndefined();

  await openHash(page, PROGRAMME_HASH);
  await waitNode(page, "pr.benefit.0");
  await expect
    .poll(async () => (await snapshot(page)).texts["pr.programme"])
    .toBe("Programme: Platform programme - active");
  ui = await snapshot(page);
  for (const key of [
    "pr.tranche.denied",
    "pr.metric.denied",
    "pr.stream.denied",
    "pr.stakeholder.denied",
    "pr.seat.denied",
    "pr.raci.denied",
  ]) {
    expect(ui.texts[key], `${key} is drawn`).toContain("Not granted for this role.");
  }
  expect(ui.nodes["pr.tranche.0"]).toBeUndefined();
  expect(ui.nodes["pr.raci.0"]).toBeUndefined();
});
