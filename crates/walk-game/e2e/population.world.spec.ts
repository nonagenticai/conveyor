import { expect, test, type Page } from "@playwright/test";
import { mockBackgroundReads } from "./fixtures";
import { t } from "./timeouts";

// #3684: tenant-driven floor population. The suite drives the real wasm app through
// `window.__walkGame` with `/api/me`, the action manifest, `GET /api/projects` and every
// invocation answered from fixtures. One supported record (a project) reconciles into a
// building station with the stable id `project:<record_id>`, drawn once on the O2 projects
// floor in a free slot; the station's sheet opens the record's canonical deep link
// (`/projects/<record_id>`); and when the record is removed and the reads refresh the
// station disappears while the authored rooms remain unchanged.

type Rect = [number, number, number, number];

type Ui = {
  frame: number;
  modal: string | null;
  focus: string | null;
  texts: Record<string, string>;
  nodes: Record<string, Rect>;
  scrolls: Record<string, number>;
  directory: { open: boolean; floor: number; rooms: string[] };
};

type State = {
  floor: number;
  avatar: [number, number];
  selected: string | null;
  sheetOpen: boolean;
  frame: number;
};

type ShellPlatform = {
  status: string;
  manifestCount: number;
  route?: { hash?: string };
};

type Station = {
  room: string;
  kind: string;
  label: string;
  zone: string;
  colour: string;
  destination: string | null;
  device: boolean;
  x: number;
  z: number;
};

type Inventory = {
  floor: number;
  code: string;
  title: string;
  name: string;
  roomsOnFloor: number;
  stations: Station[];
  unplaced: string[];
  counts: Record<string, number>;
  fixtures: Record<string, boolean>;
  figures: number;
  people: { name: string; role: string; room: string }[];
};

type Destinations = {
  open: string | null;
  title: string | null;
  reads: { action: string; status: string }[];
};

declare global {
  interface Window {
    __walkGame: {
      state: () => State;
      ui: () => Ui;
      platform: () => ShellPlatform;
      inventory: () => Inventory;
      destinations: () => Destinations;
    };
  }
}

const PROJECT_ID = "11111111-1111-4111-8111-111111111111";
const PROGRAMME_ID = "22222222-2222-4222-8222-222222222222";
const PORTFOLIO_ID = "33333333-3333-4333-8333-333333333333";
const POSITION_ID = "44444444-4444-4444-8444-444444444444";
const CARD_ID = "card-1111-4111-8111-111111111111";
const STATION_ID = `project:${PROJECT_ID}`;
const PROJECT_FLOOR = 4;
const AUTHORED_ON_PROJECT_FLOOR = 10;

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

async function inventory(page: Page): Promise<Inventory> {
  return page.evaluate(() => window.__walkGame.inventory());
}

async function state(page: Page): Promise<State> {
  return page.evaluate(() => window.__walkGame.state());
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
  // Wait for the boot to settle: the platform starts `booting` (no sign-in control exists
  // yet) and reaches `signed-out` or `signed-in` once `/api/me` has answered.
  await page.waitForFunction(
    () => {
      const bridge = (
        window as unknown as { __walkGame?: { platform?: () => ShellPlatform } }
      ).__walkGame?.platform?.();
      return bridge !== undefined && bridge.status !== "booting";
    },
    undefined,
    { timeout: t(30_000) },
  );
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

/** Restores DOM keyboard focus to the canvas (winit's key listener lives on it); Chromium
 * resets focus to the body after a reload. Bevy's own UI focus is untouched. */
async function focusCanvas(page: Page): Promise<void> {
  await page.locator("#walk-game-canvas").waitFor();
  await page.locator("#walk-game-canvas").focus();
}

type ActionCall = { action: string; input: Record<string, unknown> };

/**
 * Signs a page into a mocked dev tenant whose population reads answer from fixtures: one
 * project (on `GET /api/projects`), one programme, one portfolio, one active position and one
 * work-package WBS row. `setRemoved(true)` empties the project page and every WBS tree so the
 * refreshed reads name no record.
 */
async function populationFixture(
  page: Page,
): Promise<{ calls: ActionCall[]; setRemoved: (value: boolean) => void; projectReads: () => number }> {
  const calls: ActionCall[] = [];
  let removed = false;
  let projectReads = 0;
  const manifest = ["programmes.list", "portfolios.list", "positions.list", "wbs.list"];
  await page.context().addCookies([
    { name: "conveyor_dev", value: "population-fixture", url: "http://127.0.0.1:8977" },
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
  const project = {
    id: PROJECT_ID,
    key: "P1",
    name: "Alpha project",
    status: "active",
    programme_id: PROGRAMME_ID,
    portfolio_id: PORTFOLIO_ID,
    version: 1,
  };
  // The project list and one project's own read. A glob's `*` stops at the next slash, so it would
  // leave `/api/projects/<id>` to the real server, whose 401 ends the session.
  const projectPaths = (url: URL) => /^\/api\/projects(\/[^/]+)?$/.test(url.pathname);
  await page.route(projectPaths, async (route) => {
    if (route.request().method() !== "GET") return route.fallback();
    const url = new URL(route.request().url());
    if (url.pathname === "/api/projects") {
      projectReads += 1;
      await route.fulfill({
        json: { items: removed ? [] : [project], next_cursor: null },
      });
      return;
    }
    if (url.pathname === `/api/projects/${PROJECT_ID}`) {
      await route.fulfill({
        json: { project, boards: [], repositories: [] },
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
            id: PROGRAMME_ID,
            name: "Platform programme",
            status: "active",
            version: 1,
          },
        ],
        next_cursor: null,
      };
    } else if (action === "portfolios.list") {
      output = {
        items: [{ id: PORTFOLIO_ID, name: "Core portfolio", status: "active", version: 1 }],
        next_cursor: null,
      };
    } else if (action === "positions.list") {
      // The seat map (world/input.rs refresh_seats) and the role roster call positions.list
      // with `{}` once per session; the population fetch sends `{status:"active"}`. Both are
      // fulfilled alike, and the input is checked against the one shape each caller sends.
      if ("status" in input) expect(input).toEqual({ status: "active" });
      else expect(input).toEqual({});
      output = [{ id: POSITION_ID, title: "Delivery lead", status: "active" }];
    } else if (action === "wbs.list") {
      output = {
        items: removed
          ? []
          : [
              {
                id: "w1",
                project_id: PROJECT_ID,
                kind: "work_package",
                title: "Package one",
                status: "in_progress",
                card_id: CARD_ID,
              },
            ],
        next_cursor: null,
      };
    }
    await route.fulfill({ json: { output } });
  });
  return {
    calls,
    setRemoved: (value) => {
      removed = value;
    },
    projectReads: () => projectReads,
  };
}

async function hash(page: Page): Promise<string> {
  return page.evaluate(() => window.__walkGame.platform().route?.hash ?? "");
}

test("a tenant record's station appears on the floor, opens its deep link and disappears when the record is removed", async ({
  page,
}) => {
  test.setTimeout(t(240_000));
  const fixture = await populationFixture(page);
  await openGame(page);
  await shellSignedIn(page);

  // The population fetch runs on sign-in: the project page is read and the granted
  // programme, portfolio, position and WBS reads are invoked.
  await expect.poll(async () => fixture.projectReads(), { timeout: t(30_000) }).toBeGreaterThanOrEqual(1);
  await expect
    .poll(
      async () =>
        fixture.calls.some(
          (call) => call.action === "wbs.list" && call.input.project_id === PROJECT_ID,
        ),
      { timeout: t(30_000) },
    )
    .toBe(true);
  // The population fetch is the caller that sends `{status:"active"}`; the seat map's `{}`
  // call may also land in the same window and must never carry the status filter.
  await expect
    .poll(
      async () =>
        fixture.calls.some(
          (call) => call.action === "positions.list" && call.input.status === "active",
        ),
      { timeout: t(30_000) },
    )
    .toBe(true);
  expect(
    fixture.calls
      .filter((call) => call.action === "positions.list")
      .every((call) => call.input.status === undefined || call.input.status === "active"),
  ).toBe(true);

  // Walk up one storey from O1 to O2 (the projects floor) and wait for the reconciled station.
  await focusCanvas(page);
  await page.keyboard.press("PageUp");
  await expect.poll(async () => (await state(page)).floor, { timeout: t(30_000) }).toBe(PROJECT_FLOOR);
  await expect
    .poll(
      async () => (await inventory(page)).stations.filter((station) => station.room === STATION_ID).length,
      { timeout: t(30_000) },
    )
    .toBe(1);

  const floor = await inventory(page);
  expect(floor.floor).toBe(PROJECT_FLOOR);
  expect(floor.code).toBe("O2");
  expect(floor.roomsOnFloor).toBe(AUTHORED_ON_PROJECT_FLOOR + 1);
  const authored = floor.stations
    .map((station) => station.room)
    .filter((room) => !room.includes(":"));
  expect(authored.length).toBe(AUTHORED_ON_PROJECT_FLOOR);
  expect(authored).toEqual(expect.arrayContaining(["project0", "project1", "it0"]));
  const station = floor.stations.find((row) => row.room === STATION_ID)!;
  expect(station.label).toBe("P1 Alpha project");
  expect(station.kind).toBe("desk");
  expect(station.zone).toBe("ops");
  expect(floor.unplaced).toEqual([]);

  // Open the reconciled station through the directory (F3 -> floors -> Tab to rooms -> its
  // row -> Enter): it is listed once and opens the sheet on the canonical deep link.
  await focusCanvas(page);
  await page.keyboard.press("F3");
  await expect.poll(async () => (await snapshot(page)).focus).toBe("directory.floors");
  await expect
    .poll(async () => (await snapshot(page)).directory)
    .toMatchObject({ open: true, floor: PROJECT_FLOOR });
  const rooms = (await snapshot(page)).directory.rooms;
  const index = rooms.indexOf(STATION_ID);
  expect(index).toBeGreaterThanOrEqual(0);
  expect(rooms.lastIndexOf(STATION_ID)).toBe(index);
  expect(rooms.filter((room) => !room.includes(":")).length).toBe(AUTHORED_ON_PROJECT_FLOOR);
  await page.keyboard.press("Tab");
  await expect.poll(async () => (await snapshot(page)).focus).toBe("directory.rooms");
  for (let step = 0; step < index; step += 1) {
    await page.keyboard.press("ArrowDown");
    await page.waitForTimeout(45);
  }
  await page.keyboard.press("Enter");
  await expect.poll(async () => (await state(page)).selected).toBe(STATION_ID);
  await expect.poll(async () => (await state(page)).sheetOpen).toBe(true);
  await expect.poll(async () => (await snapshot(page)).focus).toBe("world.workstation");

  // The selected dynamic station's id (`project:<uuid>`) round-trips in the fragment's room
  // segment, and a reload restores the same sheet on the same floor with the station present.
  const roomHash = `#/floor/${PROJECT_FLOOR}/room/${STATION_ID}`;
  await expect.poll(async () => hash(page)).toBe(roomHash);

  // Reload with the dynamic room's sheet in the fragment: the room id round-trips, the same
  // floor is restored with the station present, and the sheet opens on the restored room.
  await page.reload();
  await page.waitForFunction(() => {
    const game = window.__walkGame;
    return game !== undefined && game.ui !== undefined && game.ui().frame > 10;
  });
  await shellSignedIn(page);
  await expect.poll(async () => (await state(page)).floor, { timeout: t(30_000) }).toBe(PROJECT_FLOOR);
  await expect.poll(async () => (await state(page)).selected, { timeout: t(30_000) }).toBe(STATION_ID);
  await expect.poll(async () => (await state(page)).sheetOpen, { timeout: t(30_000) }).toBe(true);
  await expect.poll(async () => hash(page)).toBe(roomHash);
  await expect
    .poll(
      async () => (await inventory(page)).stations.filter((row) => row.room === STATION_ID).length,
      { timeout: t(30_000) },
    )
    .toBe(1);
  await expect.poll(async () => (await snapshot(page)).focus).toBe("world.workstation");

  // With DOM focus restored on the canvas, Enter on the focused workstation button opens the
  // record's canonical deep link.
  await focusCanvas(page);
  await page.keyboard.press("Enter");
  await page.waitForFunction(
    (want) => window.__walkGame.destinations().open === want,
    `/projects/${PROJECT_ID}`,
    { timeout: t(30_000) },
  );
  await expect.poll(async () => (await snapshot(page)).texts["dest.title"]).toBe("Project");
  expect(await hash(page)).toContain(`/dest/projects/${PROJECT_ID}`);
  // The line is drawn from the project's own read, so the session outlives that read. Checked
  // before the reload below, which signs the page in again and would hide a lost session.
  await expect
    .poll(async () => (await snapshot(page)).texts["pw.project"])
    .toBe("Project: P1 Alpha project - active");
  expect(await page.evaluate(() => window.__walkGame.platform().status)).toBe("signed-in");

  // Remove the record; the reads refresh (a reload reboots the session and fetches again),
  // and only that station disappears while the authored rooms remain on the floor.
  fixture.setRemoved(true);
  await page.reload();
  await page.waitForFunction(() => {
    const game = window.__walkGame;
    return game !== undefined && game.ui !== undefined && game.ui().frame > 10;
  });
  await shellSignedIn(page);
  await expect
    .poll(async () => fixture.projectReads(), { timeout: t(30_000) })
    .toBeGreaterThanOrEqual(2);
  await expect.poll(async () => (await inventory(page)).floor, { timeout: t(30_000) }).toBe(PROJECT_FLOOR);
  await expect
    .poll(
      async () => (await inventory(page)).stations.some((row) => row.room === STATION_ID),
      { timeout: t(30_000) },
    )
    .toBe(false);
  const after = await inventory(page);
  expect(after.roomsOnFloor).toBe(AUTHORED_ON_PROJECT_FLOOR);
  const remaining = after.stations.map((row) => row.room);
  expect(remaining.length).toBe(AUTHORED_ON_PROJECT_FLOOR);
  expect(remaining).not.toContain(STATION_ID);
  expect(remaining).toEqual(expect.arrayContaining(["project0", "project1", "it0"]));
});
