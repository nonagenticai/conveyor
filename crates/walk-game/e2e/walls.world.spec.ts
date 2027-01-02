import { expect, test, type Page } from "@playwright/test";
import { mockBackgroundReads } from "./fixtures";
import { t } from "./timeouts";

// #3658: cross-wall navigation with scope. The suite drives the real wasm app through
// `window.__walkGame.ui()` (keyed nodes and text lines) with `/api/me`, the action manifest,
// `GET /api/projects` and every invocation answered from fixtures. The scope lives in the
// fragment, so switching walls carries it and a reload restores the same scoped screen.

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

const P1 = "11111111-1111-4111-8111-111111111111";
const P2 = "22222222-2222-4222-8222-222222222222";
const G1 = "33333333-3333-4333-8333-333333333333";
const M1 = "44444444-4444-4444-8444-444444444444";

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

/** Scrolls the modal's scroll area until the keyed node sits inside the viewport. */
async function bringIntoView(page: Page, key: string): Promise<void> {
  for (let attempt = 0; attempt < 14; attempt += 1) {
    const rect = await nodeRect(page, key);
    const y = rect[1] + rect[3] / 2;
    if (y >= 40 && y <= 690) return;
    await page.mouse.move(640, 400);
    await page.mouse.wheel(0, y > 690 ? 220 : -220);
    await page.waitForTimeout(260);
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

/**
 * Signs a page into a mocked dev tenant whose scope reads answer from fixtures: two valid
 * projects (plus one malformed id that must never be offered), one programme, one meeting and
 * one work-package run.
 */
async function wallsFixture(
  page: Page,
  options: { manifest?: string[] } = {},
): Promise<{ calls: ActionCall[] }> {
  const calls: ActionCall[] = [];
  const manifest = options.manifest ?? ["programmes.list", "meetings.list", "runs.list"];
  await page.context().addCookies([
    { name: "conveyor_dev", value: "walls-fixture", url: "http://127.0.0.1:8977" },
  ]);
  await mockBackgroundReads(page);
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
  // The project list and one project's own read. A glob's `*` stops at the next slash, so it would
  // leave `/api/projects/<id>` to the real server, whose 401 ends the session.
  const projectPaths = (url: URL) => /^\/api\/projects(\/[^/]+)?$/.test(url.pathname);
  await page.route(projectPaths, async (route) => {
    if (route.request().method() !== "GET") return route.fallback();
    const url = new URL(route.request().url());
    const path = url.pathname;
    if (path === "/api/projects") {
      await route.fulfill({
        json: {
          items: [
            { id: P1, key: "LAUNCH", name: "Launch", status: "active", meta: {} },
            { id: P2, key: "SECOND", name: "Second", status: "draft", meta: {} },
            { id: "../escape", key: "BAD", name: "Bad id", status: "draft", meta: {} },
          ],
          next_cursor: null,
        },
      });
      return;
    }
    if (path === `/api/projects/${P1}`) {
      await route.fulfill({
        json: {
          project: { id: P1, key: "LAUNCH", name: "Launch", status: "active", meta: {} },
          boards: [],
          repositories: [],
        },
      });
      return;
    }
    await route.fulfill({
      status: 404,
      json: { type: "not-found", title: "Not Found", status: 404, detail: "no such project" },
    });
  });
  await page.route("**/api/actions/*/invocations", async (route) => {
    const request = route.request();
    const action = new URL(request.url()).pathname.split("/")[3];
    const body = request.postDataJSON() as { input?: Record<string, unknown> } | null;
    const input = body?.input ?? {};
    calls.push({ action, input });
    let output: unknown = { items: [] };
    if (action === "programmes.list") {
      output = {
        items: [
          {
            id: G1,
            portfolio_id: "55555555-5555-4555-8555-555555555555",
            value_stream_id: "66666666-6666-4666-8666-666666666666",
            name: "Tranche one",
            status: "active",
            version: 1,
          },
        ],
        next_cursor: null,
      };
    } else if (action === "meetings.list") {
      output = {
        items: [
          {
            id: M1,
            card_id: "77777777-7777-4777-8777-777777777777",
            card_name: "Board sitting",
            meeting_type: "board",
            meeting_type_name: "Board",
            status: "open",
            version: 1,
          },
        ],
        next_cursor: null,
      };
    } else if (action === "runs.list") {
      output = {
        items: [
          {
            id: "88888888-8888-4888-8888-888888888888",
            project_id: P1,
            card_id: "WP-101",
            card_name: "Map the buyer interview evidence",
            status: "running",
            attempt: 1,
          },
        ],
        next_cursor: null,
      };
    }
    await route.fulfill({ json: { output } });
  });
  return { calls };
}

async function hash(page: Page): Promise<string> {
  return page.evaluate(() => window.__walkGame.platform().route?.hash ?? "");
}

test("the wall switcher carries a project scope across walls and a reload restores it", async ({
  page,
}) => {
  test.setTimeout(t(240_000));
  await wallsFixture(page);
  await openGame(page);
  await shellSignedIn(page);

  await waitNode(page, "hud.walls");
  await clickNode(page, "hud.walls");
  await waitNode(page, "walls.scope.projects.0");
  await waitNode(page, "walls.scope.programmes.0");
  await waitNode(page, "walls.scope.meetings.0");
  await waitNode(page, "walls.scope.work-packages.0");
  await expect.poll(async () => (await snapshot(page)).modal).toBe("walls");
  expect((await snapshot(page)).texts["walls.scope.current"]).toBe("Scope: none");
  // The malformed id is never offered.
  expect((await snapshot(page)).nodes["walls.scope.projects.2"]).toBeUndefined();

  await clickVisible(page, "walls.scope.projects.0");
  await expect
    .poll(async () => (await snapshot(page)).texts["walls.scope.current"])
    .toBe(`Scope: Project: ${P1}`);

  // Architecture opens its home destination carrying the scope in the fragment.
  await clickVisible(page, "walls.wall.0");
  await waitNode(page, "dest.screen");
  await expect
    .poll(async () => hash(page))
    .toContain(`/scope/project:${P1}`);
  await expect.poll(async () => hash(page)).toContain("/dest/design/adm");
  await expect.poll(async () => (await snapshot(page)).modal).toBeNull();

  // The wall switcher opens from inside the destination and keeps the scope.
  await clickVisible(page, "dest.walls");
  await waitNode(page, "walls.wall.4");
  await expect
    .poll(async () => (await snapshot(page)).texts["walls.scope.current"])
    .toBe(`Scope: Project: ${P1}`);
  await clickVisible(page, "walls.wall.4");
  await expect
    .poll(async () => hash(page))
    .toContain(`/dest/projects/${P1}`);
  await expect.poll(async () => hash(page)).toContain(`/scope/project:${P1}`);
  await expect
    .poll(async () => (await snapshot(page)).texts["dest.title"])
    .toBe("Project");
  // The line is drawn from the project's own read, so the session outlives that read.
  await expect
    .poll(async () => (await snapshot(page)).texts["pw.project"])
    .toBe("Project: LAUNCH Launch - active");
  expect(await page.evaluate(() => window.__walkGame.platform().status)).toBe("signed-in");

  // Portfolio has no scoped project route: it opens its home with the scope carried.
  await clickVisible(page, "dest.walls");
  await waitNode(page, "walls.wall.1");
  await clickVisible(page, "walls.wall.1");
  await expect.poll(async () => hash(page)).toContain("/dest/portfolio");
  await expect.poll(async () => hash(page)).toContain(`/scope/project:${P1}`);
  await expect
    .poll(async () => (await snapshot(page)).texts["dest.title"])
    .toBe("Portfolio");
  // Checked before the reload, which signs the page in again and would hide a lost session.
  expect(await page.evaluate(() => window.__walkGame.platform().status)).toBe("signed-in");

  // Reloading the fragment restores the same scoped screen and scope.
  await page.reload();
  await page.waitForFunction(() => {
    const game = window.__walkGame;
    return game !== undefined && game.ui !== undefined && game.ui().frame > 10;
  });
  await waitNode(page, "dest.screen");
  await expect
    .poll(async () => (await snapshot(page)).texts["dest.title"])
    .toBe("Portfolio");
  await expect.poll(async () => hash(page)).toContain(`/scope/project:${P1}`);
  await clickVisible(page, "dest.walls");
  await expect
    .poll(async () => (await snapshot(page)).texts["walls.scope.current"])
    .toBe(`Scope: Project: ${P1}`);
});

test("the wall switcher hides an ungranted scope group and refuses a malformed record id", async ({
  page,
}) => {
  test.setTimeout(t(180_000));
  await wallsFixture(page, { manifest: ["programmes.list"] });
  await openGame(page);
  await shellSignedIn(page);

  await waitNode(page, "hud.walls");
  await clickNode(page, "hud.walls");
  await waitNode(page, "walls.scope.projects.0");
  await waitNode(page, "walls.scope.programmes.0");
  await expect
    .poll(async () => (await snapshot(page)).texts["walls.scope.current"])
    .toBe("Scope: none");
  const ui = await snapshot(page);
  // Meetings and work packages are not granted: their groups are absent, never faked.
  expect(ui.nodes["walls.scope.meetings.0"]).toBeUndefined();
  expect(ui.nodes["walls.scope.work-packages.0"]).toBeUndefined();
  expect(ui.texts["walls.meetings.loading"]).toBeUndefined();
  expect(ui.texts["walls.work-packages.loading"]).toBeUndefined();
  // Two valid project ids only: the malformed one is dropped before any button is drawn.
  expect(ui.nodes["walls.scope.projects.0"]).toBeDefined();
  expect(ui.nodes["walls.scope.projects.1"]).toBeDefined();
  expect(ui.nodes["walls.scope.projects.2"]).toBeUndefined();
});
