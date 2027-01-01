import { expect, test, type Page } from "@playwright/test";
import { t } from "./timeouts";
import { sealApi } from "./fixture";

// #3677: the project wall on /projects/:project_id. The suite drives the real wasm app through
// `window.__walkGame.ui()` with `/api/me`, the action manifest, the literal project GET and
// every invocation answered from fixtures: the delivery timeline (WBS, baselines), the
// scenario-and-evidence rollup from one `cards.spec_get` per WBS card, the done-without-proof
// state, the closure state and the project-scoped organisation and RACI, with a denied or
// refused read shown honestly.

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
const PROJECT = "11111111-1111-4111-8111-111111111111";
const CARD_A = "aaaaaaaa-0000-7000-8000-000000000001";
const CARD_B = "bbbbbbbb-0000-7000-8000-000000000002";
const CARD_C = "cccccccc-0000-7000-8000-000000000003";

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

const ALL_PROJECT = [
  "programmes.list",
  "wbs.list",
  "baselines.list",
  "registers.list",
  "positions.chart",
  "raci.matrix",
  "cards.spec_get",
];

/**
 * Signs a page into a mocked dev tenant whose project reads answer from fixtures: one closed
 * project with a WBS tree, one approved baseline, one risk row, one held and one vacant seat,
 * one complete RACI row, and per-card specs — one with a proven and an unproven scenario, one
 * fully proven, and one whose read the server refuses.
 */
async function projectFixture(
  page: Page,
  options: { manifest?: string[]; phase_code?: string } = {},
): Promise<{ calls: ActionCall[] }> {
  const calls: ActionCall[] = [];
  const manifest = options.manifest ?? ALL_PROJECT;
  // `GET /api/projects/<id>` answers `{project, boards, repositories}`; a project carries its
  // delivery phase on `phase_code`, and one without a phase omits the key (#4772).
  const project = {
    id: PROJECT,
    key: "PRJ",
    name: "Conveyor delivery",
    description: "Fixture project",
    status: "closed",
    ...(options.phase_code === undefined ? {} : { phase_code: options.phase_code }),
    programme_id: null,
    portfolio_id: "pf1",
    meta: { close_reason: "scope delivered" },
    version: 3,
  };
  await sealApi(page);
  await page.context().addCookies([
    { name: "conveyor_dev", value: "project-wall-fixture", url: "http://127.0.0.1:8977" },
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
  await page.route("**/api/projects/11111111-1111-4111-8111-111111111111", (route) =>
    route.fulfill({
      json: {
        project,
        boards: [],
        repositories: [],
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
    if (action === "cards.spec_get" && input.card_id === CARD_C) {
      await route.fulfill({
        status: 403,
        json: {
          type: "forbidden",
          title: "Forbidden",
          status: 403,
          detail: "spec read refused for this card",
          request_id: "r1",
        },
      });
      return;
    }
    let output: unknown = { items: [] };
    if (action === "programmes.list") {
      output = { items: [], next_cursor: null };
    } else if (action === "wbs.list") {
      output = {
        items: [
          {
            id: "w1",
            project_id: PROJECT,
            kind: "deliverable",
            title: "Flow dashboard",
            status: "accepted",
          },
          {
            id: "w2",
            project_id: PROJECT,
            kind: "work_package",
            title: "Wall panel",
            status: "accepted",
            card_id: CARD_A,
          },
          {
            id: "w3",
            project_id: PROJECT,
            kind: "work_package",
            title: "Proven package",
            status: "accepted",
            card_id: CARD_B,
          },
          {
            id: "w4",
            project_id: PROJECT,
            kind: "work_package",
            title: "In flight work",
            status: "open",
            card_id: CARD_C,
          },
        ],
        next_cursor: null,
      };
    } else if (action === "baselines.list") {
      output = {
        items: [
          {
            id: "b1",
            project_id: PROJECT,
            kind: "scope",
            snapshot: {},
            taken_at: "2026-12-20T09:00:00Z",
            taken_by: "taker123456789",
            approved_by: "approver12345678",
            version: 1,
          },
        ],
        next_cursor: null,
      };
    } else if (action === "registers.list") {
      output = {
        items: [
          {
            id: "r1",
            project_id: PROJECT,
            kind: "risk",
            code: "R-01",
            title: "API latency",
            status: "open",
            severity: "high",
            review_at: "2027-01-15",
          },
        ],
        next_cursor: null,
      };
    } else if (action === "positions.chart") {
      output = {
        scope_kind: "project",
        scope_id: PROJECT,
        nodes: [
          {
            id: "s1",
            title: "Delivery lead",
            scope_kind: "project",
            status: "active",
            holder_user_id: "holder123456789",
          },
          {
            id: "s2",
            title: "Reviewer",
            scope_kind: "project",
            status: "open",
          },
        ],
        edges: [],
      };
    } else if (action === "raci.matrix") {
      output = {
        sole_holder: false,
        positions: [
          { position_id: "s1", title: "Delivery lead" },
          { position_id: "s2", title: "Reviewer" },
        ],
        rows: [
          {
            subject_kind: "project",
            subject_id: PROJECT,
            cells: [
              { position_id: "s1", letter: "A" },
              { position_id: "s2", letter: "R" },
            ],
            complete: true,
          },
        ],
      };
    } else if (action === "cards.spec_get") {
      if (input.card_id === CARD_A) {
        output = {
          spec: { card_id: CARD_A, version: 1 },
          scenarios: [
            { key: "P1.1", name: "the wall renders", verify: "BGG.24" },
            { key: "P1.2", name: "the wall denies", verify: "BGG.24b" },
          ],
          dod: [
            {
              scenario: "P1.1",
              verified: true,
              evidence: [{ run_id: "run-11111111" }],
            },
            { scenario: "P1.2", verified: false, evidence: [] },
          ],
        };
      } else if (input.card_id === CARD_B) {
        output = {
          spec: { card_id: CARD_B, version: 1 },
          scenarios: [{ key: "P2.1", name: "proven scenario", verify: "V1" }],
          dod: [
            {
              scenario: "P2.1",
              verified: true,
              evidence: [{ run_id: "run-22222222" }],
            },
          ],
        };
      }
    }
    await route.fulfill({ json: { output } });
  });
  return { calls };
}

async function openHash(page: Page, hash: string): Promise<void> {
  await page.evaluate((hash) => {
    window.location.hash = hash;
  }, hash);
}

test("the project wall shows the timeline, scenario and evidence rollup, done-without-proof, closure and scoped organisation", async ({
  page,
}) => {
  test.setTimeout(t(240_000));
  const fixture = await projectFixture(page);
  await openGame(page);
  await shellSignedIn(page);
  await openHash(page, `#/floor/4/dest/projects/${PROJECT}`);
  await waitNode(page, "pw.project");
  await expect.poll(async () => (await snapshot(page)).texts["dest.read.0.table.row.0.cell.0"]).toBe("Conveyor delivery");
  await expect
    .poll(async () => (await snapshot(page)).texts["pw.project"])
    .toBe("Project: PRJ Conveyor delivery - closed");
  // The delivery timeline: WBS rows then the approved baseline.
  await expect
    .poll(async () => (await snapshot(page)).texts["pw.wbs.0"])
    .toBe("Flow dashboard - deliverable - accepted");
  await expect
    .poll(async () => (await snapshot(page)).texts["pw.wbs.1"])
    .toBe("Wall panel - work_package - accepted - card aaaaaaaa");
  await expect
    .poll(async () => (await snapshot(page)).texts["pw.baseline.0"])
    .toBe("scope baseline: 2026-12-20 - approved by approver - taken by taker123");
  await expect
    .poll(async () => (await snapshot(page)).texts["pw.register.0"])
    .toBe("risk R-01: API latency - open - severity high - review 2027-01-15");
  // The evidence rollup: each card's scenarios with their DoD evidence, and the refused card
  // read shown verbatim.
  await expect
    .poll(async () => (await snapshot(page)).texts["pw.spec.0.0"])
    .toBe("card aaaaaaaa: P1.1 the wall renders - verified - run run-1111");
  await expect
    .poll(async () => (await snapshot(page)).texts["pw.spec.0.1"])
    .toBe("card aaaaaaaa: P1.2 the wall denies - not verified - no evidence recorded");
  await expect
    .poll(async () => (await snapshot(page)).texts["pw.spec.1.0"])
    .toBe("card bbbbbbbb: P2.1 proven scenario - verified - run run-2222");
  await expect
    .poll(async () => (await snapshot(page)).texts["pw.spec.2.0"] ?? "")
    .toContain("spec read refused for this card");
  await expect
    .poll(async () => (await snapshot(page)).texts["pw.spec.2.0"] ?? "")
    .toContain("card cccccccc - spec unavailable -");
  await page.screenshot({ path: test.info().outputPath("project.png") });
  // Done without proof: only the accepted package with an unproven scenario is listed.
  await expect
    .poll(async () => (await snapshot(page)).texts["pw.unproven.0"])
    .toBe(
      "Wall panel - accepted without proof - 1 of 2 scenarios lack evidenced sign-off on card aaaaaaaa",
    );
  expect((await snapshot(page)).nodes["pw.unproven.1"]).toBeUndefined();
  // Closure state and the project-scoped organisation and RACI.
  await expect
    .poll(async () => (await snapshot(page)).texts["pw.closure.0"])
    .toBe("Closure - status closed - close reason: scope delivered");
  await expect
    .poll(async () => (await snapshot(page)).texts["pw.seat.0"])
    .toBe("Delivery lead - project - active - holder holder12");
  await expect
    .poll(async () => (await snapshot(page)).texts["pw.seat.1"])
    .toBe("Reviewer - project - open - vacant");
  await expect
    .poll(async () => (await snapshot(page)).texts["pw.raci.0"])
    .toBe("RACI positions - Delivery lead, Reviewer");
  await expect
    .poll(async () => (await snapshot(page)).texts["pw.raci.1"])
    .toBe("project 11111111 - Delivery lead A, Reviewer R - complete");
  // Each project-scoped read carried the path's project id.
  const expected = [
    { action: "baselines.list", input: { project_id: PROJECT } },
    { action: "registers.list", input: { project_id: PROJECT } },
    { action: "positions.chart", input: { scope_kind: "project", scope_id: PROJECT } },
    { action: "raci.matrix", input: { subject_kind: "project", subject_id: PROJECT } },
  ];
  for (const call of expected) {
    expect(fixture.calls, JSON.stringify(call)).toContainEqual(call);
  }
  for (const card of [CARD_A, CARD_B, CARD_C]) {
    expect(fixture.calls).toContainEqual({ action: "cards.spec_get", input: { card_id: card } });
  }
  // The appended reads are drawn by the wall panel alone: the generic tables stay for the
  // pre-existing project, programme and WBS reads only (no duplicate Registers or raw RACI).
  const rendered = await snapshot(page);
  for (const index of [0, 1, 2]) {
    expect(rendered.nodes[`dest.read.${index}`], `generic read ${index} is drawn`).toBeDefined();
  }
  for (const index of [3, 4, 5, 6]) {
    expect(rendered.nodes[`dest.read.${index}`], `generic read ${index} is not drawn`).toBeUndefined();
  }
});

test("the project wall shows denied reads honestly and never fabricates evidence", async ({
  page,
}) => {
  test.setTimeout(t(180_000));
  await projectFixture(page, { manifest: ["programmes.list", "wbs.list", "positions.chart"] });
  await openGame(page);
  await shellSignedIn(page);
  await openHash(page, `#/floor/4/dest/projects/${PROJECT}`);
  await waitNode(page, "pw.project");
  await expect
    .poll(async () => (await snapshot(page)).texts["pw.project"])
    .toBe("Project: PRJ Conveyor delivery - closed");
  const ui = await snapshot(page);
  for (const key of [
    "pw.baseline.denied",
    "pw.register.denied",
    "pw.raci.denied",
    "pw.spec.denied",
    "pw.unproven.denied",
  ]) {
    expect(ui.texts[key], `${key} is drawn`).toContain("Not granted for this role.");
  }
  // The granted sections still render: the WBS rows, the seats and the project closure state.
  await expect
    .poll(async () => (await snapshot(page)).texts["pw.wbs.0"])
    .toBe("Flow dashboard - deliverable - accepted");
  await expect
    .poll(async () => (await snapshot(page)).texts["pw.seat.0"])
    .toBe("Delivery lead - project - active - holder holder12");
  await expect
    .poll(async () => (await snapshot(page)).texts["pw.closure.0"])
    .toBe("Closure - status closed - close reason: scope delivered");
  for (const key of ["pw.baseline.0", "pw.register.0", "pw.raci.0", "pw.spec.0.0", "pw.unproven.0"]) {
    expect((await snapshot(page)).nodes[key], `${key} is absent`).toBeUndefined();
  }
});

// ── #4772: the Project table reads the nested project and its delivery phase ─────────────────

test("@verify=PROJREAD.2 the_project_screen_shows_name_status_and_phase", async ({ page }) => {
  test.setTimeout(t(120_000));
  await projectFixture(page, { phase_code: "build" });
  await openGame(page);
  await shellSignedIn(page);
  await openHash(page, `#/floor/4/dest/projects/${PROJECT}`);
  await waitNode(page, "pw.project");
  const cell = async (index: number) =>
    (await snapshot(page)).texts[`dest.read.0.table.row.0.cell.${index}`];
  await expect.poll(async () => cell(0)).toBe("Conveyor delivery");
  await expect.poll(async () => cell(1)).toBe("closed");
  await expect.poll(async () => cell(2)).toBe("build");
});

test("@verify=PROJREAD.3 a_project_without_a_phase_shows_a_dash", async ({ page }) => {
  test.setTimeout(t(120_000));
  await projectFixture(page);
  await openGame(page);
  await shellSignedIn(page);
  await openHash(page, `#/floor/4/dest/projects/${PROJECT}`);
  await waitNode(page, "pw.project");
  const cell = async (index: number) =>
    (await snapshot(page)).texts[`dest.read.0.table.row.0.cell.${index}`];
  await expect.poll(async () => cell(0)).toBe("Conveyor delivery");
  await expect.poll(async () => cell(1)).toBe("closed");
  await expect.poll(async () => cell(2)).toBe("-");
});
