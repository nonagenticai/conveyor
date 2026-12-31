import { expect, test, type Page } from "@playwright/test";
import { t } from "./timeouts";
import { pinned, sealApi } from "./fixture";

// #3665: the Architecture wall at /design/adm (Architecture Board station) and /architecture
// (EA desk station). The suite drives the real wasm app through `window.__walkGame.ui()` with
// `/api/me`, the action manifest and every invocation answered from fixtures: the settled
// architecture reads grouped into phases, artefacts, contracts and waivers, reviews,
// organisation context and board records, with a denied or refused read shown honestly.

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

// Each scenario describes only the browser bridge methods it uses.
declare const window: Window & {
  __walkGame: {
    state: () => State;
    ui: () => Ui;
    platform: () => ShellPlatform;
  };
};

const SHELL_TENANT = {
  tenant_id: "a1",
  slug: "nonagentic",
  name: "Nonagentic",
  role: "member",
};
const SHELL_PRINCIPAL = { id: "p1", display_name: "Alice", subject: "dev:alice" };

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

/** Scrolls the panel until the keyed node sits inside the viewport. */
async function bringIntoView(page: Page, key: string): Promise<void> {
  for (let attempt = 0; attempt < 16; attempt += 1) {
    const rect = await nodeRect(page, key);
    const y = rect[1] + rect[3] / 2;
    if ((y >= 40 || pinned(key)) && y <= 690) return;
    await page.mouse.move(640, 400);
    await page.mouse.wheel(0, y > 690 ? 240 : -240);
    await page.waitForTimeout(240);
  }
  throw new Error(`cannot bring ${key} into view: ${JSON.stringify(await nodeRect(page, key))}`);
}

async function clickVisible(page: Page, key: string): Promise<void> {
  await bringIntoView(page, key);
  await clickNode(page, key);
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

const ALL_ARCHITECTURE = [
  "models.list",
  "architecture.profile_get",
  "architecture.board_list",
  "architecture.contracts_list",
  "architecture.artifacts_list",
  "architecture.repository_search",
  "architecture.waivers_list",
  "architecture.reviews_list",
  "positions.chart",
  "departments.list",
];

/**
 * Signs a page into a mocked dev tenant whose architecture reads answer from fixtures: one
 * adopted profile, one board body, one contract, one artefact in the list and one in the
 * repository search, one active waiver, one review, one held seat and one department.
 */
async function architectureFixture(
  page: Page,
  options: { manifest?: string[]; models?: number } = {},
): Promise<{ calls: ActionCall[]; failNext: (failure: Failure) => void }> {
  const calls: ActionCall[] = [];
  const manifest = options.manifest ?? ALL_ARCHITECTURE;
  let failure: Failure | null = null;
  await sealApi(page);
  await page.context().addCookies([
    { name: "conveyor_dev", value: "architecture-fixture", url: "http://127.0.0.1:8977" },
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
    if (action === "models.list") {
      output = { items: Array.from({ length: options.models ?? 0 }, (_, i) => ({ title: `System ${i}`, language: "UML", internal: "hidden" })), next_cursor: null };
    } else if (action === "architecture.profile_get") {
      output = {
        profile: {
          id: "prof1",
          key: "conveyor_adm",
          name: "Conveyor ADM profile",
          status: "adopted",
          phase_set: ["Preliminary", "A", "B"],
          artifact_requirements: {},
          contract_kinds: { A: "architecture_contract", B: "delivery_contract" },
        },
        standard: [{ id: "t1", key: "architecture_vision" }, { id: "t2", key: "gap_analysis" }],
      };
    } else if (action === "architecture.board_list") {
      output = {
        items: [
          {
            id: "b1",
            kind: "architecture_board",
            key: "architecture_board",
            name: "Architecture Board",
            status: "constituted",
          },
        ],
        next_cursor: null,
      };
    } else if (action === "architecture.contracts_list") {
      output = {
        items: [
          {
            id: "c1",
            title: "Architecture contract",
            kind: "architecture_contract",
            phase_code: "A",
            status: "live",
          },
        ],
        next_cursor: null,
      };
    } else if (action === "architecture.artifacts_list") {
      output = {
        items: [
          {
            id: "a1",
            title: "Architecture vision",
            artifact_kind: "diagram",
            phase_code: "A",
            plateau: "hld",
            status: "published",
          },
        ],
        next_cursor: null,
      };
    } else if (action === "architecture.repository_search") {
      output = {
        items: [
          {
            id: "a2",
            title: "Gap analysis",
            artifact_kind: "register",
            phase_code: "B",
            plateau: "psa",
            status: "draft",
          },
        ],
        next_cursor: null,
      };
    } else if (action === "architecture.waivers_list") {
      output = {
        items: [
          {
            id: "w1",
            reason: "Legacy interface exemption",
            status: "active",
            reassessment_at: "2027-01-31",
            owner_user_id: "owner123456789",
          },
        ],
        next_cursor: null,
      };
    } else if (action === "architecture.reviews_list") {
      output = {
        items: [
          {
            id: "r1",
            level: "phase_b",
            reviewed_at: "2026-12-20T10:00:00Z",
            reviewed_by: "reviewer123456",
            outcome: "approved",
          },
        ],
        next_cursor: null,
      };
    } else if (action === "positions.chart") {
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
    } else if (action === "departments.list") {
      output = [{ id: "d1", name: "Architecture" }];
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

test("the Architecture wall groups phases, artefacts, contracts, waivers, reviews, organisation and boards", async ({
  page,
}) => {
  test.setTimeout(t(240_000));
  const fixture = await architectureFixture(page);
  await openGame(page);
  await shellSignedIn(page);
  fixture.failNext({
    action: "architecture.waivers_list",
    status: 403,
    body: {
      type: "forbidden",
      title: "Forbidden",
      status: 403,
      detail: "waivers read refused for this role",
      request_id: "r1",
    },
  });
  await openHash(page, "#/floor/1/dest/design/adm");
  await waitNode(page, "arch.phases.0");
  await expect
    .poll(async () => (await snapshot(page)).texts["arch.phases.0"])
    .toBe("Conveyor ADM profile - adopted - 3 phases - 2 artefact types - 2 contract kinds");
  await expect
    .poll(async () => (await snapshot(page)).texts["arch.artifact.0"])
    .toBe("Architecture vision - diagram - phase A - plateau hld - published");
  await expect
    .poll(async () => (await snapshot(page)).texts["arch.search.0"])
    .toBe("Gap analysis - register - phase B - plateau psa - draft");
  await expect
    .poll(async () => (await snapshot(page)).texts["arch.contract.0"])
    .toBe("Architecture contract - architecture_contract - phase A - live");
  await expect
    .poll(async () => (await snapshot(page)).texts["arch.review.0"])
    .toBe("phase_b review - reviewed 2026-12-20T10:00:00Z - by reviewer - approved");
  await expect
    .poll(async () => (await snapshot(page)).texts["arch.seat.0"])
    .toBe("Chief architect - tenant - active - holder holder12");
  await expect
    .poll(async () => (await snapshot(page)).texts["arch.department.0"])
    .toBe("Architecture - Department");
  await expect
    .poll(async () => (await snapshot(page)).texts["arch.board.0"])
    .toBe("Architecture Board - architecture_board - constituted");
  // The refused waiver read is shown verbatim; the granted sections above still rendered.
  await expect
    .poll(async () => (await snapshot(page)).texts["arch.waiver.problem"] ?? "")
    .toContain("waivers read refused for this role");
  expect((await snapshot(page)).nodes["arch.waiver.0"]).toBeUndefined();

  await clickVisible(page, "arch.phase.1");
  await expect.poll(async () => (await snapshot(page)).texts["arch.focus"]).toContain("Phase A");
  await expect.poll(async () => (await snapshot(page)).texts["arch.link.contract.0"]).toContain("Architecture contract");
  await page.screenshot({path:test.info().outputPath("phase-a.png")});

  // The EA desk screen (/architecture) draws the same grouped wall after its models read.
  await openHash(page, "#/floor/1/dest/architecture");
  await expect
    .poll(async () => (await snapshot(page)).texts["dest.title"])
    .toBe("System architecture");
  await waitNode(page, "arch.phases.0");
  await expect
    .poll(async () => (await snapshot(page)).texts["arch.phases.0"])
    .toBe("Conveyor ADM profile - adopted - 3 phases - 2 artefact types - 2 contract kinds");
  await expect
    .poll(async () => (await snapshot(page)).texts["arch.artifact.0"])
    .toBe("Architecture vision - diagram - phase A - plateau hld - published");
});

test("the EA desk and Architecture Board stations open the grouped Architecture wall", async ({
  page,
}) => {
  test.setTimeout(t(240_000));
  await architectureFixture(page);
  await openGame(page);
  await shellSignedIn(page);
  await openHash(page, "#/floor/1/room/ea");
  await waitNode(page, "world.architecture_wall");
  await expect
    .poll(async () => (await snapshot(page)).texts["world.architecture_wall"] ?? "")
    .toContain("Architecture wall");
  await waitNode(page, "world.workstation");
  await clickVisible(page, "world.workstation");
  await waitNode(page, "dest.screen");
  await expect
    .poll(async () => (await snapshot(page)).texts["dest.title"])
    .toBe("System architecture");
  await waitNode(page, "arch.phases.0");
  await expect
    .poll(async () => (await snapshot(page)).texts["arch.artifact.0"])
    .toBe("Architecture vision - diagram - phase A - plateau hld - published");

  // The Architecture Board station opens /design/adm with the same wall.
  await openHash(page, "#/floor/1/room/board");
  await waitNode(page, "world.architecture_wall");
  await waitNode(page, "world.workstation");
  await clickVisible(page, "world.workstation");
  await expect
    .poll(async () => (await snapshot(page)).texts["dest.title"])
    .toBe("ADM");
  await waitNode(page, "arch.phases.0");
  await expect
    .poll(async () => (await snapshot(page)).texts["arch.contract.0"])
    .toBe("Architecture contract - architecture_contract - phase A - live");
});

test("the Architecture wall shows denied reads honestly and never fabricates registers", async ({
  page,
}) => {
  test.setTimeout(t(180_000));
  await architectureFixture(page, { manifest: ["models.list"] });
  await openGame(page);
  await shellSignedIn(page);
  await openHash(page, "#/floor/1/dest/design/adm");
  await waitNode(page, "arch.phases.denied");
  await expect
    .poll(async () => (await snapshot(page)).texts["arch.phases.denied"] ?? "")
    .toContain("Not granted for this role.");
  const ui = await snapshot(page);
  for (const key of [
    "arch.artifact.denied",
    "arch.search.denied",
    "arch.contract.denied",
    "arch.waiver.denied",
    "arch.review.denied",
    "arch.seat.denied",
    "arch.department.denied",
    "arch.board.denied",
  ]) {
    expect(ui.texts[key], `${key} is drawn`).toContain("Not granted for this role.");
  }
  for (const key of ["hud.demo", "dest.demo.label", "dest.showcase", "showcase"]) {
    expect(ui.nodes[key], "Denied tenant reads must not switch to sample data").toBeUndefined();
  }
  expect(ui.nodes["arch.phases.0"]).toBeUndefined();
  expect(ui.nodes["arch.artifact.0"]).toBeUndefined();
  expect(ui.nodes["arch.contract.0"]).toBeUndefined();
});

test("Architecture searches loaded models beyond the preview using only displayed columns", async ({ page }, info) => {
  await architectureFixture(page, { manifest: ["models.list"], models: 68 });
  await openGame(page);
  await shellSignedIn(page);
  await openHash(page, "#/floor/1/dest/architecture");
  await waitNode(page, "dest.browse.0");
  await clickVisible(page, "dest.browse.0");
  await waitNode(page, "dest.jump.filter");
  await clickVisible(page, "dest.jump.filter");
  await page.keyboard.type("hidden");
  const count = () => expect.poll(async () => (await snapshot(page)).texts["dest.browse.count"]);
  await count().toContain("0 of 68 loaded");
  for (let i = 0; i < 6; i++) await page.keyboard.press("Backspace");
  await page.keyboard.type("system 67");
  await count().toContain("1 of 68 loaded");
  await expect.poll(async () => (await snapshot(page)).texts["dest.browse.cell.0.0"]).toBe("System 67");
  await page.screenshot({ path: info.outputPath("model-search.png") });
  await clickVisible(page, "dest.jump.cancel");
  // Sections stays pinned above the scrollable content at every scroll offset.
  await clickNode(page, "dest.sections");
  await clickVisible(page, "dest.jump.records");
  await count().toContain("68 of 68 loaded");
  await clickVisible(page, "dest.jump.filter");
  await page.keyboard.type("hidden");
  await count().toContain("0 of 68 loaded");
  for (let i = 0; i < 6; i++) await page.keyboard.press("Backspace");
  await page.keyboard.type("system 67");
  await count().toContain("1 of 68 loaded");
  await waitNode(page, "dest.browse.source.0");
  await page.screenshot({ path: info.outputPath("station-records.png") });
});
