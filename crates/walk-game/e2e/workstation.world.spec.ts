import { readFileSync } from "node:fs";
import { expect, test, type Page, type Response, type TestInfo } from "@playwright/test";
import { t } from "./timeouts";
import { sealApi } from "./fixture";

const CANVAS = "#walk-game-canvas";
const ROOM = "op9";
const COLLEAGUE = "Lily Banks";
const COLLEAGUE_ROLE = "Solution design agent";
const COLLEAGUE_TASK = "Process solution design cases and submit operational evidence.";
const TODAY_URL = /#\/floor\/5\/dest\/$/;
const ROOM_URL = /#\/floor\/5\/room\/op9$/;
const WORKSTATION = "world.workstation";
const PORTFOLIOS = "portfolios.list";
const PROGRAMMES = "programmes.list";
const CREATE = "programmes.create";
// The seat and the zone filter (#2147 G1970.P2.1/P2.2): the spec drives these keyed controls and
// reads their keyed facts through `window.__walkGame.ui()`, and never a pixel.
const SEAT_TAKE = "world.seat.take";
const SEAT_STAND = "world.seat.stand";
const SEAT_ROLE = "world.seat.role";
const ZONES = ["ops", "change", "kata", "strategy", "arch", "runtime"] as const;

type Rect = [number, number, number, number];
type Tenant = { id: string; slug: string };
type Read = { action: string; status: string };
type Portfolio = { id: string; name: string; status: string; version: number };
type Game = {
  state: () => {
    floor: number;
    avatar: [number, number];
    speed: number;
    avatarY: number;
    floorBase: number;
    yaw: number;
    verticalFov: number;
    firstPerson: boolean;
    prompt: string;
    dialogue: string;
    speakingRoom: string | null;
    greetingRoom: string | null;
    colleagues: Record<string, [number, number]>;
    devices: Record<string, [number, number]>;
    selected: string | null;
    sheetOpen: boolean;
    look: { gltf: boolean; graph: boolean; targets: number; wired: number };
  };
  inventory: () => {
    code: string;
    people: { room: string; name: string; role: string; x: number; z: number }[];
    stations: { room: string }[];
  };
  platform: () => {
    status: string;
    authMode: string;
    manifestCount: number;
    tenant: Tenant | null;
  };
  ui: () => {
    focus: string | null;
    nodes: Record<string, Rect>;
    texts: Record<string, string>;
    values: Record<string, string>;
    directory: { open: boolean; floor: number; rooms: string[] };
    palette: { open: boolean; query: string; results: string[] };
  };
  destinations: () => {
    title: string | null;
    open: string | null;
    reads: Read[];
    write: { action: string; state: string } | null;
  };
};

function inspect<K extends keyof Game>(page: Page, key: K): Promise<ReturnType<Game[K]>> {
  return page.evaluate((name) => {
    const game = (window as unknown as { __walkGame: Game }).__walkGame;
    return game[name]();
  }, key) as Promise<ReturnType<Game[K]>>;
}

async function clickNode(page: Page, key: string) {
  // A control in a closed panel is already listed, at zero size. Aim once it is laid out and still.
  let last = "";
  await expect.poll(async () => {
    const rect = (await inspect(page, "ui")).nodes?.[key];
    const now = JSON.stringify(rect);
    const still = !!rect && rect[2] > 0 && rect[3] > 0 && now === last;
    last = now;
    return still;
  }, { timeout: t(10_000), intervals: [60], message: `${key} is laid out and still` }).toBe(true);
  const [x, y, width, height] = (await inspect(page, "ui")).nodes[key];
  const canvas = (await page.locator(CANVAS).boundingBox())!;
  await page.mouse.move(canvas.x + x + width / 2, canvas.y + y + height / 2);
  // Give the canvas renderer separate frames for the move, down and up events.
  await page.waitForTimeout(120);
  await page.mouse.down();
  await page.waitForTimeout(120);
  await page.mouse.up();
}

async function clickWorldTarget(page: Page, kind: "colleagues" | "devices", room: string) {
  await expect.poll(async () => (await inspect(page, "state"))[kind][room]).toBeDefined();
  const [x, y] = (await inspect(page, "state"))[kind][room];
  const canvas = (await page.locator(CANVAS).boundingBox())!;
  expect(x).toBeGreaterThan(0);
  expect(x).toBeLessThan(canvas.width);
  expect(y).toBeGreaterThan(0);
  expect(y).toBeLessThan(canvas.height);
  await page.mouse.move(canvas.x + x, canvas.y + y);
  await page.waitForTimeout(120);
  await page.mouse.down();
  await page.waitForTimeout(120);
  await page.mouse.up();
}

async function signIn(page: Page): Promise<Tenant> {
  await page.goto("/");
  await page.waitForFunction(() => {
    const game = (window as unknown as { __walkGame?: Game }).__walkGame;
    return game?.platform().status === "signed-out";
  }, undefined, { timeout: t(25_000) });
  await clickNode(page, "platform.signin");
  await page.waitForFunction(() => {
    const game = (window as unknown as { __walkGame?: Game }).__walkGame;
    const platform = game?.platform();
    return platform?.status === "signed-in" && platform.manifestCount > 0;
  }, undefined, { timeout: t(25_000) });
  const platform = await inspect(page, "platform");
  expect(platform.authMode).toBe("dev");
  expect(platform.tenant?.slug).toBe("dev-a");
  expect(platform.tenant?.id).toBeTruthy();
  await page.locator(CANVAS).focus();
  return platform.tenant!;
}

async function walkUntil(
  page: Page,
  key: string,
  reached: (state: ReturnType<Game["state"]>) => boolean,
) {
  await page.keyboard.down(key);
  try {
    await expect.poll(async () => reached(await inspect(page, "state")), {
      intervals: [35, 40, 50],
      // The walk is ~1-2 m at WALK_SPEED 1.62, so ~1 s of game time. This budget
      // exists for frame degradation under CPU contention; CI's x6 scale already
      // covers the slow runner.
      timeout: t(30_000),
    }).toBe(true);
  } finally {
    await page.keyboard.up(key);
  }
}

async function expectRoomSheet(page: Page, room = ROOM, floor = 5) {
  await expect(page).toHaveURL(room === ROOM ? ROOM_URL : new RegExp(`#/floor/${floor}/room/${room}$`));
  await expect.poll(async () => {
    const state = await inspect(page, "state");
    return { selected: state.selected, sheetOpen: state.sheetOpen };
  }).toEqual({ selected: room, sheetOpen: true });
}

// Staff are seated when the floor opens. The aisle beside the desk ends 1.35 m from the chair,
// inside the 1.45 m conversation range; the chair's own lane is walled off from the lobby.
const DESK_AISLE = 1.38;

async function walkNearColleague(page: Page) {
  await expect.poll(async () => {
    const look = (await inspect(page, "state")).look;
    return !!look?.gltf && look.graph && look.targets > 0 && look.targets === look.wired;
  }, { timeout: t(35_000) }).toBe(true);
  const inventory = await inspect(page, "inventory");
  expect(inventory.code).toBe("O1");
  const colleague = inventory.people.find((person) => person.room === ROOM);
  expect(colleague).toMatchObject({ name: COLLEAGUE, role: COLLEAGUE_ROLE });
  const x = colleague!.x;
  await walkUntil(page, "KeyA", ({ avatar }) => avatar[0] - x < DESK_AISLE);
  await walkUntil(page, "KeyW", ({ prompt }) => prompt.includes(`Talk to ${COLLEAGUE}`));
}

// The seat offer and the conversation prompt are two different ranges of the same walk: the
// offer needs a role-bearing station within SEAT_RANGE 4.5 (`building/scene.rs`), while
// `Talk to <colleague>` needs 1.45 (`world/input.rs`). The offer is therefore reached EARLIER.
// A test that only needs the seat walks to the offer and stops there: it never drives on to the
// tighter conversation range, which on a slow or cold renderer the avatar can stall against
// (measured: the KeyW hold to 1.45 timed out at 360 s on the CI runner while the 4.5 m offer was
// already on screen). Stopping at the offer is both sufficient and the robust target.
async function walkIntoSeatReach(page: Page) {
  await expect.poll(async () => {
    const look = (await inspect(page, "state")).look;
    return !!look?.gltf && look.graph && look.targets > 0 && look.targets === look.wired;
  }, { timeout: t(35_000) }).toBe(true);
  const inventory = await inspect(page, "inventory");
  expect(inventory.code).toBe("O1");
  const colleague = inventory.people.find((person) => person.room === ROOM);
  expect(colleague).toMatchObject({ name: COLLEAGUE, role: COLLEAGUE_ROLE });
  const x = colleague!.x;
  await walkUntil(page, "KeyA", ({ avatar }) => avatar[0] - x < DESK_AISLE);
  // Forward until the floor offers the seat; the key is released the moment it does, so the
  // hold ends at the 4.5 m offer rather than at the 1.45 m conversation range.
  await page.keyboard.down("KeyW");
  try {
    await expect
      .poll(async () => (await inspect(page, "ui")).nodes?.[SEAT_TAKE], {
        timeout: t(45_000),
      })
      .toBeDefined();
  } finally {
    await page.keyboard.up("KeyW");
  }
}

async function expectColleagueContext(page: Page) {
  await expect.poll(async () => (await inspect(page, "state")).speakingRoom).toBe(ROOM);
  const { dialogue } = await inspect(page, "state");
  expect(dialogue).toContain(`${COLLEAGUE} · ${COLLEAGUE_ROLE}`);
  expect(dialogue).toContain(COLLEAGUE_TASK);
}

async function approachColleague(page: Page) {
  await walkNearColleague(page);
  await page.keyboard.press("KeyE");
  await expectColleagueContext(page);
  await page.keyboard.press("KeyE");
  await expectRoomSheet(page);
}

async function expectFocus(page: Page, key: string) {
  await expect.poll(async () => (await inspect(page, "ui")).focus).toBe(key);
}

async function openRoomFromDirectory(page: Page, room = ROOM) {
  await page.keyboard.press("F3");
  await expectFocus(page, "directory.floors");
  await expect.poll(async () => (await inspect(page, "ui")).directory)
    .toMatchObject({ open: true, floor: 5, rooms: expect.arrayContaining([room]) });
  const index = (await inspect(page, "ui")).directory.rooms.indexOf(room);
  await page.keyboard.press("Tab");
  await expectFocus(page, "directory.rooms");
  for (let step = 0; step < index; step += 1) {
    // The list initializes with its first row active on focus.
    await page.keyboard.press("ArrowDown");
    await page.waitForTimeout(45);
  }
  await page.keyboard.press("Enter");
  await expectRoomSheet(page, room);
  await expectFocus(page, WORKSTATION);
}

async function openFromPalette(page: Page) {
  await page.keyboard.press("Control+Shift+P");
  await expectFocus(page, "palette.search");
  await page.keyboard.type("today");
  await expect.poll(async () => (await inspect(page, "ui")).palette)
    .toMatchObject({ open: true, query: "today", results: ["dest:/"] });
  await page.keyboard.press("Enter");
}

function actionPath(action: string) {
  return `/api/actions/${action}/invocations`;
}

function watchRead(page: Page, action: string): Promise<Response> {
  return page.waitForResponse(
    (response) =>
      new URL(response.url()).pathname === actionPath(action) &&
      response.request().method() === "POST",
    { timeout: t(35_000) },
  );
}

async function openToday(page: Page, open: () => Promise<unknown>) {
  const [portfolio, programme] = await Promise.all([
    watchRead(page, PORTFOLIOS),
    watchRead(page, PROGRAMMES),
    open(),
  ]);
  await expect(page).toHaveURL(TODAY_URL);
  return { portfolio, programme };
}

async function expectReads(page: Page, programmeStatus: "ready" | "error") {
  await expect.poll(() => inspect(page, "destinations")).toMatchObject({
    open: "/",
    title: "Today",
    reads: [
      { action: PORTFOLIOS, status: "ready" },
      { action: PROGRAMMES, status: programmeStatus },
    ],
  });
}

async function expectProgrammesReady(response: Response, tenant: Tenant) {
  expect(response.status()).toBe(200);
  expect(await response.request().headerValue("x-active-tenant")).toBe(tenant.id);
  const body = await response.json();
  expect(Array.isArray(body.output.items)).toBe(true);
}

async function expectPortfolioRow(page: Page, response: Response, tenant: Tenant) {
  expect(response.status()).toBe(200);
  expect(await response.request().headerValue("x-active-tenant")).toBe(tenant.id);
  const { output: { items } } = await response.json() as { output: { items: Portfolio[] } };
  const index = items.findIndex((row) => row.name === "Default portfolio");
  expect(index).toBeGreaterThanOrEqual(0);
  const row = items[index];
  const key = `dest.read.0.table.row.${index}.cell`;
  await expect.poll(async () => {
    const { texts } = await inspect(page, "ui");
    return [texts?.[`${key}.0`], texts?.[`${key}.1`], texts?.[`${key}.2`]];
  }).toEqual([row.name, row.status, String(row.version)]);
  return { row, nameCell: `${key}.0` };
}

async function attachToday(page: Page, testInfo: TestInfo, name: string, keys: string[]) {
  const bounds = async () => {
    const { nodes } = await inspect(page, "ui");
    const screen = nodes["dest.screen"];
    const top = Math.min(...keys.map((key) => nodes[key][1]));
    const bottom = Math.max(...keys.map((key) => nodes[key][1] + nodes[key][3]));
    return { screen, top, bottom };
  };
  const { screen: [x, y, , height], top, bottom } = await bounds();
  const screenBottom = y + height;
  if (top < y || bottom > screenBottom) {
    const canvas = (await page.locator(CANVAS).boundingBox())!;
    await page.mouse.move(canvas.x + x + 16, canvas.y + y + height / 2);
    await page.mouse.wheel(0, top < y ? top - y - 16 : bottom - screenBottom + 16);
  }
  await expect.poll(async () => {
    const visible = await bounds();
    return visible.top >= y && visible.bottom <= screenBottom;
  }).toBe(true);
  await testInfo.attach(name, {
    body: await page.locator(CANVAS).screenshot(),
    contentType: "image/png",
  });
}

test("@verify=WALK-O1.1 Lily Banks's O1 workstation renders the selected tenant's real portfolio", async ({ page }, testInfo) => {
  test.setTimeout(t(100_000));
  const tenant = await signIn(page);
  await approachColleague(page);
  const { portfolio, programme } = await openToday(page, () => clickNode(page, WORKSTATION));
  await expectReads(page, "ready");
  await expectProgrammesReady(programme, tenant);
  const { nameCell } = await expectPortfolioRow(page, portfolio, tenant);
  await attachToday(page, testInfo, "Today from Lily Banks's workstation", [nameCell]);
});

test("@verify=WALK-O1.2 the directory, Back, palette and reload keep the authenticated Today usable", async ({ page }, testInfo) => {
  test.setTimeout(t(120_000));
  const tenant = await signIn(page);
  await openRoomFromDirectory(page);
  const fromDirectory = await openToday(page, () => page.keyboard.press("Enter"));
  await expectReads(page, "ready");
  await expectProgrammesReady(fromDirectory.programme, tenant);
  const { row } = await expectPortfolioRow(page, fromDirectory.portfolio, tenant);

  await page.goBack();
  await expectRoomSheet(page);
  await expect.poll(async () => (await inspect(page, "destinations")).open).toBeNull();
  await expectFocus(page, WORKSTATION);

  const fromPalette = await openToday(page, () => openFromPalette(page));
  await expectReads(page, "ready");
  await expectProgrammesReady(fromPalette.programme, tenant);
  expect((await expectPortfolioRow(page, fromPalette.portfolio, tenant)).row).toEqual(row);

  const fromReload = await openToday(page, () => page.reload());
  await expectReads(page, "ready");
  await expectProgrammesReady(fromReload.programme, tenant);
  const reloaded = await expectPortfolioRow(page, fromReload.portfolio, tenant);
  expect(reloaded.row).toEqual(row);
  expect((await inspect(page, "platform")).tenant).toEqual(tenant);
  await expect.poll(async () => (await inspect(page, "ui")).nodes["dest.-.write.submit"])
    .toBeDefined();
  await attachToday(page, testInfo, "Today after reloading the palette route", [reloaded.nameCell]);

  await page.locator(CANVAS).focus();
  await page.keyboard.press("Escape");
  await expect(page).toHaveURL(/#\/floor\/5$/);
  await expect.poll(async () => (await inspect(page, "destinations")).open).toBeNull();
  const start = (await inspect(page, "state")).avatar;
  await walkUntil(page, "KeyS", ({ avatar }) => avatar[1] > start[1] + 0.25);
});

test("@verify=WALK-O1.3 Today hides an ungranted write and shows a controlled programme refusal alongside real data", async ({ page }, testInfo) => {
  test.setTimeout(t(95_000));
  const problem = {
    type: "action-forbidden",
    status: 403,
    title: "Forbidden",
    detail: "The selected tenant does not grant this programme read.",
    request_id: "walk-o1-programmes-refusal",
  };
  // Keep the real dev sign-in and portfolio response. Control only the create grant
  // and the programme refusal, since both reads share a grant on the seeded server.
  await page.route("**/api/actions", async (route) => {
    const response = await route.fetch();
    const body = await response.json() as { actions: { name: string }[] };
    body.actions = body.actions.filter((action) => action.name !== CREATE);
    await route.fulfill({ response, json: body });
  });
  await page.route(`**${actionPath(PROGRAMMES)}`, (route) => route.fulfill({
    status: problem.status,
    contentType: "application/problem+json",
    json: problem,
  }));
  const createRequests: string[] = [];
  page.on("request", (request) => {
    const path = new URL(request.url()).pathname;
    if (path === actionPath(CREATE) ||
      (path === actionPath("actions.describe") && request.postDataJSON()?.input?.name === CREATE)
    ) {
      createRequests.push(path);
    }
  });

  const tenant = await signIn(page);
  const { portfolio, programme } = await openToday(page, () => openFromPalette(page));
  expect(programme.status()).toBe(problem.status);
  expect(await programme.request().headerValue("x-active-tenant")).toBe(tenant.id);
  await expectReads(page, "error");
  const { nameCell } = await expectPortfolioRow(page, portfolio, tenant);
  const problemNode = "dest.read.1.problem";
  await expect.poll(async () => (await inspect(page, "ui")).texts[problemNode])
    .toContain(`${problem.type} - ${problem.detail}`);
  expect((await inspect(page, "destinations")).write).toBeNull();
  expect((await inspect(page, "ui")).nodes["dest.-.write.submit"]).toBeUndefined();
  expect(createRequests).toEqual([]);
  await attachToday(page, testInfo, "Today with the controlled programme refusal", [nameCell, problemNode]);
});

test("@verify=WALK-O1.4 a signed-out operator is not served Today's tenant data", async ({ page }) => {
  test.setTimeout(t(120_000));
  // A fresh context carries no dev cookie: this is the signed-out state the game boots from.
  // The game has no sign-out control, so the negative starts where a stranger does.
  const apiRequests: string[] = [];
  page.on("request", (request) => {
    const path = new URL(request.url()).pathname;
    if (path === "/api" || path.startsWith("/api/")) apiRequests.push(path);
  });
  await page.goto("/");
  await page.waitForFunction(() => {
    const game = (window as unknown as { __walkGame?: Game }).__walkGame;
    return game?.platform().status === "signed-out";
  }, undefined, { timeout: t(25_000) });
  // Signed out, Today uses the shipped demo store. Verify its provenance
  // alongside the network check, including the programme table below the fold.
  await approachColleague(page);
  await clickNode(page, WORKSTATION);
  await expect(page).toHaveURL(TODAY_URL);
  await expect.poll(async () => {
    const { reads } = await inspect(page, "destinations");
    return (reads ?? []).map((read) => [read.action, read.status]);
  }).toEqual([[PORTFOLIOS, "ready"], [PROGRAMMES, "ready"]]);
  await expect.poll(async () => (await inspect(page, "ui")).nodes["dest.demo.label"]).toBeDefined();
  const { texts } = await inspect(page, "ui");
  for (const [index, action] of [PORTFOLIOS, PROGRAMMES].entries()) {
    const file = new URL(`../data/demo/${action}.json`, import.meta.url);
    const rows: { name: string }[] = JSON.parse(readFileSync(file, "utf8")).output.items;
    const prefix = `dest.read.${index}.table.row.`;
    const names = Object.keys(texts).filter(key => key.startsWith(prefix) && key.endsWith(".cell.0"));
    expect(names).toHaveLength(rows.length);
    for (const [i, row] of rows.entries()) {
      expect(texts[`${prefix}${i}.cell.0`]).toBe(row.name);
    }
  }
  expect((await inspect(page, "platform")).status).toBe("signed-out");
  // Signed out, the game sends no action traffic at all: the demo spec's contract.
  expect(apiRequests).toEqual([]);
});

test("@verify=WALK-STATIONS.1 a physical colleague and their monitor open different interactions", async ({ page }, testInfo) => {
  test.setTimeout(t(100_000));
  const tenant = await signIn(page);
  await walkNearColleague(page);
  await clickWorldTarget(page, "colleagues", ROOM);
  await expectColleagueContext(page);
  expect((await inspect(page, "state")).sheetOpen).toBe(false);
  expect((await inspect(page, "destinations")).open).toBeNull();

  await page.keyboard.press("Escape");
  await expect.poll(async () => (await inspect(page, "state")).speakingRoom).toBeNull();
  // The avatar, the figure and its monitor stand collinear in x (diagnosed trace: avatar
  // -8.27, figure -8.2356, station -8.9556), so the figure's silhouette covers the monitor's
  // projected point and the device click hit the figure instead. A player steps aside —
  // strafe off the figure's x, far enough that the projected monitor is unoccluded but still
  // inside DEVICE_RANGE (4.5 m).
  const strafeInventory = await inspect(page, "inventory");
  const figureX = strafeInventory.people.find((person) => person.room === ROOM)!.x;
  const beforeStrafe = (await inspect(page, "state")).avatar[0];
  await page.keyboard.down("KeyD");
  await page.waitForTimeout(350);
  await page.keyboard.up("KeyD");
  const afterStrafe = (await inspect(page, "state")).avatar[0];
  const strafeKey =
    Math.abs(afterStrafe - figureX) > Math.abs(beforeStrafe - figureX) ? "KeyD" : "KeyA";
  // 0.6 m left the figure's silhouette over the monitor's projected point (the failure the
  // trace showed: the card reopened on the device click). The figure stands 1.6 m in front of
  // the monitor, so the sight line clears her volume only at a real lateral offset — at 2.5 m
  // the ray from camera to monitor passes behind her, while the avatar stays inside
  // DEVICE_RANGE (~3.3 m from the monitor), so the click acts instead of saying "walk closer".
  await walkUntil(
    page,
    strafeKey,
    ({ avatar }) => Math.abs(avatar[0] - figureX) > 2.5,
  );
  // The camera trails the avatar: wait for the monitor's projection to settle before aiming,
  // or the click lands where the monitor was mid-drift and the ray answers silence (measured).
  // "Settled" is the body at rest with three identical projections — a projection that agrees
  // with itself once while the avatar still decelerates is not settled (measured 2026-12-11:
  // two runs clicked a mid-drift point and the read never fired).
  let settlePoint = "";
  let still = 0;
  for (let i = 0; i < 40; i++) {
    const view = await inspect(page, "state");
    const point = view.devices[ROOM]?.join(",") ?? "";
    still = point !== "" && point === settlePoint && view.speed < 0.05 ? still + 1 : 0;
    if (still >= 2) break;
    settlePoint = point;
    await page.waitForTimeout(150);
  }
  const { portfolio, programme } = await openToday(page, () => clickWorldTarget(page, "devices", ROOM));
  await expectReads(page, "ready");
  await expectProgrammesReady(programme, tenant);
  const { nameCell } = await expectPortfolioRow(page, portfolio, tenant);
  await attachToday(page, testInfo, "Today from Lily Banks's monitor", [nameCell]);
});

test("@verify=W1970.P3.3 a click that cannot act says why", async ({ page }) => {
  test.setTimeout(t(100_000));
  await signIn(page);
  await expect
    .poll(async () => {
      const look = (await inspect(page, "state")).look;
      return !!look?.gltf && look.graph && look.targets > 0 && look.targets === look.wired;
    }, { timeout: t(35_000) })
    .toBe(true);
  await page.locator(CANVAS).focus();
  const state0 = (await inspect(page, "state"));
  const inventory = await inspect(page, "inventory");
  const canvas = (await page.locator(CANVAS).boundingBox())!;
  // The device of the room whose colleague stands farthest from the avatar, among devices
  // that project on screen. The colleague stands at the room's station, so the device's
  // world distance is at least |Δx| — above DEVICE_RANGE (4.5 m) the click cannot act, and
  // the game must say why instead of swallowing it (#1970 P3.3; the same far click on a
  // board's own device face is what P5.3 traces showed).
  // One clear step aside first: from the spawn view the far monitors' projected points sit
  // behind scene geometry and the ray answers silence — measured across every candidate at
  // the spawn point, while a 1.5 m step cleared it (the WALK-STATIONS.1 strafe proved the
  // same clearance). The step keeps the far cluster on screen; a collision fallback tries
  // the other way.
  const stepFrom = (await inspect(page, "state")).avatar[0];
  await page.keyboard.down("KeyD");
  await page.waitForTimeout(400);
  await page.keyboard.up("KeyD");
  let stepped = (await inspect(page, "state")).avatar[0];
  if (Math.abs(stepped - stepFrom) < 0.3) {
    await page.keyboard.down("KeyA");
    await page.waitForTimeout(400);
    await page.keyboard.up("KeyA");
    stepped = (await inspect(page, "state")).avatar[0];
  }
  // The camera trails the avatar: read the projections only once it has settled, or the
  // candidates are aimed at where the devices were mid-drift (measured: an aim that was
  // on screen at the read was off the edge by the click).
  await page.waitForTimeout(600);
  const state1 = await inspect(page, "state");
  // Candidates: devices far enough that the click cannot act, projected on screen. A single
  // aim is still not trustworthy, so try them farthest first: a silent aim has no side
  // effect, and the first aim that lands must say why.
  const candidates: { room: string; dx: number }[] = [];
  for (const person of inventory.people) {
    const dx = Math.abs(person.x - state1.avatar[0]);
    if (dx <= 4.75) continue;
    const point = state1.devices[person.room];
    if (!point) continue;
    const [x, y] = point;
    if (x <= 0 || x >= canvas.width || y <= 110 || y >= canvas.height) continue;
    candidates.push({ room: person.room, dx });
  }
  candidates.sort((a, b) => b.dx - a.dx);
  expect(candidates.length, "a device far enough that the click cannot act").not.toEqual([]);
  let after = await inspect(page, "state");
  let tried: string | null = null;
  for (const candidate of candidates) {
    tried = candidate.room;
    // The far cluster stays behind scene geometry from any single vantage; the clearance that
    // measured (WALK-STATIONS.1): step laterally away from the room's own figure until the aim
    // clears it, then click. Only the far candidates need it; nearer ones are in view already.
    if (candidate.dx > 7) {
      const figureX = inventory.people.find((person) => person.room === candidate.room)?.x;
      if (figureX !== undefined) {
        const from = (await inspect(page, "state")).avatar[0];
        await page.keyboard.down("KeyD");
        await page.waitForTimeout(350);
        await page.keyboard.up("KeyD");
        const to = (await inspect(page, "state")).avatar[0];
        const key = Math.abs(to - figureX) > Math.abs(from - figureX) ? "KeyD" : "KeyA";
        await walkUntil(page, key, ({ avatar }) => Math.abs(avatar[0] - figureX) > 1.5);
        // Wait for the camera to settle before re-reading the projection (the click aims at
        // where the monitor is, not where it was mid-drift).
        let settlePoint = "";
        for (let i = 0; i < 20; i++) {
          const point = (await inspect(page, "state")).devices[candidate.room]?.join(",") ?? "";
          if (point !== "" && point === settlePoint) break;
          settlePoint = point;
          await page.waitForTimeout(150);
        }
      }
    }
    const point = (await inspect(page, "state")).devices[candidate.room];
    if (
      !point ||
      point[0] <= 0 ||
      point[0] >= canvas.width ||
      point[1] <= 110 ||
      point[1] >= canvas.height
    ) {
      continue;
    }
    await clickWorldTarget(page, "devices", candidate.room);
    // The answer is drawn a frame or two after the release.
    for (let i = 0; i < 10; i++) {
      after = await inspect(page, "state");
      if (after.dialogue !== "") break;
      await page.waitForTimeout(50);
    }
    if (after.dialogue.includes("Walk closer")) break;
    // A silent aim hit geometry with no observer, or a colleague answered with its card:
    // close anything open and try the next candidate.
    await page.keyboard.press("Escape");
    await page.waitForTimeout(200);
  }
  expect(after.dialogue, `a click on ${tried} that cannot act says why`).toContain("Walk closer");
  // The click still selected the room — it was not swallowed (P5.3's wait).
  expect(after.selected).toBe(tried);
  // Selecting a room opens its sheet by design (P5.3 restores the room and its sheet); what a
  // click that cannot act must not do is open the workstation destination an in-range click
  // opens — that would be acting, and the scenario is that the click says why instead.
  expect((await inspect(page, "destinations")).open).toBeNull();
});

test("@verify=WALK-STATIONS.2 an O1 workstation opens its own destination on O1", async ({ page }) => {
  await page.route("**/config.json", route => route.fulfill({ json: {} }));
  await page.goto("/");
  await page.waitForFunction(() => {
    const game = (window as unknown as { __walkGame?: Game }).__walkGame;
    return game?.platform().status === "signed-out";
  }, undefined, { timeout: t(25_000) });
  await page.locator(CANVAS).focus();
  await openRoomFromDirectory(page, "op8");
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/#\/floor\/5\/dest\/design\/models$/);
  expect((await inspect(page, "state")).floor).toBe(5);
  await expect.poll(async () => (await inspect(page, "destinations")).open).toBe("/design/models");
  await page.goBack();
  await expectRoomSheet(page, "op8");
});

async function zoneStates(page: Page) {
  const { texts } = await inspect(page, "ui");
  return Object.fromEntries(
    ZONES.map((zone) => [zone, texts?.[`floor.zone.${zone}.state`] ?? null]),
  );
}

function allZones(value: string) {
  return Object.fromEntries(ZONES.map((zone) => [zone, value]));
}

function zonesExcept(active: string) {
  return Object.fromEntries(
    ZONES.map((zone) => [zone, zone === active ? "on" : "off"]),
  );
}

test("@verify=G1970.P2.1 a player sits at a station and takes its role", async ({ page }) => {
  test.setTimeout(t(100_000));
  await signIn(page);
  // The walk stops at the seat offer, so the offer is already proven by the time it returns —
  // no second poll is needed between the walk and the click.
  await walkIntoSeatReach(page);
  await clickNode(page, SEAT_TAKE);

  // Sitting walks the player to the chair; only an occupying player is offered the stand
  // control, and only then does the keyed line name the role the seat carries. The walk to
  // the chair is the same frame-degradation budget as the offer above: in a long batch the
  // warm browser slows it past a 20 s poll (measured: P2.1 reds on SEAT_STAND in the batch,
  // green in 14 s in isolation).
  await expect
    .poll(async () => (await inspect(page, "ui")).nodes?.[SEAT_STAND], {
      timeout: t(45_000),
    })
    .toBeDefined();
  await expect
    .poll(async () => (await inspect(page, "ui")).texts?.[SEAT_ROLE] ?? "", {
      timeout: t(45_000),
    })
    .toMatch(/^You are seated as .+$/);

  // The keys are held for the whole of the sit: the seat the player ends in is the seat the
  // model says it is, never a position they steered to by accident.
  const before = (await inspect(page, "state")).avatar;
  await page.keyboard.down("KeyW");
  await page.waitForTimeout(700);
  await page.keyboard.up("KeyW");
  const after = (await inspect(page, "state")).avatar;
  expect(Math.abs(after[0] - before[0])).toBeLessThan(0.05);
  expect(Math.abs(after[1] - before[1])).toBeLessThan(0.05);

  // Giving the seat back clears the role line and offers the seat again: the machine runs both
  // ways, and the stand control is never offered to a player who is not occupying the chair.
  await clickNode(page, SEAT_STAND);
  await expect
    .poll(async () => (await inspect(page, "ui")).nodes?.[SEAT_ROLE], {
      timeout: t(45_000),
    })
    .toBeUndefined();

  // Standing gives the walk back — the Gherkin's last clause: the keys that were held for the
  // whole sit move the player again once the seat is released.
  const standing = (await inspect(page, "state")).avatar;
  await page.keyboard.down("KeyW");
  await page.waitForTimeout(700);
  await page.keyboard.up("KeyW");
  const walked = (await inspect(page, "state")).avatar;
  expect(
    Math.abs(walked[0] - standing[0]) + Math.abs(walked[1] - standing[1]),
    "standing restores walking",
  ).toBeGreaterThan(0.05);
});

test("@verify=G1970.P2.2 a zone chip filters the floor view", async ({ page }) => {
  test.setTimeout(t(100_000));
  await signIn(page);
  await clickNode(page, "hud.zones");

  // One chip per zone in the palette's order, each keyed by the zone's own id, and each carrying
  // the keyed state line the filter publishes.
  await expect
    .poll(
      async () => {
        const { nodes } = await inspect(page, "ui");
        return ZONES.every((zone) => nodes?.[`floor.zone.${zone}`] !== undefined);
      },
      { timeout: t(30_000) },
    )
    .toBe(true);
  await expect.poll(() => zoneStates(page), { timeout: t(10_000) }).toEqual(
    allZones("off"),
  );

  // Toggling a chip narrows the floor to that zone and leaves every other zone unfiltered.
  await clickNode(page, "floor.zone.ops");
  await expect.poll(() => zoneStates(page), { timeout: t(10_000) }).toEqual(
    zonesExcept("ops"),
  );

  // Toggling it again restores the full floor.
  await clickNode(page, "floor.zone.ops");
  await expect.poll(() => zoneStates(page), { timeout: t(10_000) }).toEqual(
    allZones("off"),
  );

  // Moving to another zone moves the filter; two zones are never narrowed to at once.
  await clickNode(page, "floor.zone.kata");
  await expect.poll(() => zoneStates(page), { timeout: t(10_000) }).toEqual(
    zonesExcept("kata"),
  );
});

test("colleagues walk the aisle and return between station duties", async ({ page }, testInfo) => {
  test.setTimeout(t(60_000));
  await page.route("**/config.json", route => route.fulfill({ json: {} }));
  await page.goto("/");
  await page.waitForFunction(() => (window as unknown as {__walkGame?: Game}).__walkGame?.platform().status === "signed-out");
  const initial = (await inspect(page, "inventory")).people;
  // A normal desk transition travels 1.35 m. Follow one longer excursion
  // all the way back instead of counting two unrelated movements.
  let room: string | undefined;
  await expect.poll(async () => {
    const current = (await inspect(page, "inventory")).people;
    room = initial.find(start => current.some(person => person.room === start.room &&
      Math.hypot(person.x - start.x, person.z - start.z) > 2.1))?.room;
    return room;
  }, { timeout: t(20_000) }).toBeDefined();
  await page.screenshot({path: testInfo.outputPath("aisle.png")});
  const start = initial.find(person => person.room === room)!;
  await expect.poll(async () => {
    const person = (await inspect(page, "inventory")).people.find(person => person.room === room)!;
    return Math.hypot(person.x - start.x, person.z - start.z);
  }, { intervals: [150, 300], timeout: t(20_000) }).toBeLessThan(0.25);
});

test("office routines continue while a conversation partner stays in place", async ({ page }, testInfo) => {
  test.setTimeout(t(90_000));
  await page.route("**/config.json", route => route.fulfill({ json: {} }));
  await page.goto("/#/floor/5/room/op9");
  await page.waitForFunction(() => (window as unknown as {__walkGame?: Game}).__walkGame?.platform().status === "signed-out");
  await expectRoomSheet(page);
  await clickNode(page, "world.sheet.visit");
  await expect.poll(async () => (await inspect(page, "state")).greetingRoom, {
    intervals: [40, 60, 80], timeout: t(20_000),
  }).toBe(ROOM);
  await page.screenshot({path: testInfo.outputPath("greeting.png")});
  await expectColleagueContext(page);
  expect((await inspect(page, "state")).greetingRoom).toBeNull();
  const initial = (await inspect(page, "inventory")).people;
  const partner = initial.find(person => person.room === ROOM);
  expect(partner).toBeDefined();
  await expect.poll(async () => {
    const current = (await inspect(page, "inventory")).people;
    return current.filter(person => {
      const start = initial.find(other => other.room === person.room);
      return start && person.room !== ROOM && Math.hypot(person.x - start.x, person.z - start.z) > 0.6;
    }).length;
  }, { timeout: t(30_000) }).toBeGreaterThanOrEqual(2);
  expect((await inspect(page, "inventory")).people.find(person => person.room === ROOM)).toEqual(partner);
  await expectColleagueContext(page);
  await page.screenshot({ path: testInfo.outputPath("office.png") });
});

test("agent visit from search walks to the named colleague and opens related work", async ({ page }, testInfo) => {
  await page.route("**/config.json", route => route.fulfill({ json: {} }));
  const calls: string[] = [];
  page.on("request", request => {
    if (request.url().includes("/invocations")) calls.push(request.url());
  });
  await page.goto("/");
  await page.waitForFunction(() => (window as unknown as {__walkGame?: Game}).__walkGame?.platform().status === "signed-out");
  await page.locator(CANVAS).focus();
  await page.keyboard.press("Control+Shift+P");
  await expectFocus(page, "palette.search");
  await page.keyboard.type("lily banks");
  await expect.poll(async () => (await inspect(page, "ui")).palette.results).toEqual(["room:5:op9"]);
  await page.keyboard.press("Enter");
  await expectRoomSheet(page);
  await page.screenshot({ path: testInfo.outputPath("station.png") });
  await clickNode(page, "world.sheet.visit");
  await expect.poll(async () => (await inspect(page, "state")).prompt).toContain("Walking to Lily Banks");
  await page.waitForTimeout(1000);
  await page.screenshot({ path: testInfo.outputPath("guided-walk.png") });
  await expectColleagueContext(page);
  // Let the shoulder camera settle into the conversation.
  await page.waitForTimeout(1000);
  await page.screenshot({ path: testInfo.outputPath("arrival.png") });
  const arrival = await inspect(page, "state");
  const lens = () => expect.poll(async () => (await inspect(page, "state")).verticalFov);
  await page.keyboard.down("KeyZ");
  await lens().toBeLessThan(arrival.verticalFov * 0.8);
  await expectColleagueContext(page);
  await page.waitForTimeout(600);
  await page.screenshot({ path: testInfo.outputPath("portrait.png") });
  await page.keyboard.up("KeyZ");
  await lens().toBeCloseTo(arrival.verticalFov, 0);
  expect((await inspect(page, "state")).avatar).toEqual(arrival.avatar);
  await page.keyboard.press("KeyO");
  await expect.poll(async () => (await inspect(page, "ui")).texts["world.notebook.entry"]).toContain("Sign in");
  await clickNode(page, "world.notebook.close");
  await expect.poll(async () => (await inspect(page, "ui")).nodes["hud.prompt.O"]).toBeDefined();
  expect((await inspect(page, "state")).speakingRoom).toBe(ROOM);
  await page.keyboard.press("KeyT");
  await expect.poll(async () => (await inspect(page, "ui")).texts["world.toolkits"]).toContain("Sign in");
  await clickNode(page, "world.toolbox.close");
  await expect.poll(async () => (await inspect(page, "ui")).nodes["hud.prompt.T"]).toBeDefined();
  expect((await inspect(page, "state")).speakingRoom).toBe(ROOM);
  await page.keyboard.press("KeyE");
  await expectRoomSheet(page);
  await clickNode(page, "world.sheet.ask");
  await expect.poll(async () => (await inspect(page, "ui")).texts["world.colleague.thread"]).toContain("Sign in");
  await clickNode(page, "world.colleague.close");
  await expect.poll(async () => (await inspect(page, "ui")).nodes["world.colleague.thread"]).toBeUndefined();
  await expectRoomSheet(page);
  await clickNode(page, "world.sheet.tools");
  await expect.poll(async () => (await inspect(page, "ui")).texts["world.toolkits"]).toContain("Sign in");
  await page.screenshot({ path: testInfo.outputPath("workspaces.png") });
  await clickNode(page, "world.workspace/design/requirements");
  await expect(page).toHaveURL(/#\/floor\/5\/dest\/design\/requirements$/);
  expect(calls).toEqual([]);
});

test("a population refresh leaves a question being typed over the station sheet alone (fixture)", async ({ page, baseURL }) => {
  const field = "world.colleague.ask.body";
  const tenant = { tenant_id: "ask-tenant", slug: "ask", name: "Ask", role: "member" };
  const principal = { id: "walker", display_name: "Walker", subject: "dev:walker" };
  const outputs: Record<string, unknown> = {
    "positions.list": [{ id: "lily", title: "Design", status: "active", meta: { station: ROOM } }],
    "messages.list": { messages: [], threads: [] },
    "wbs.list": { items: [{ id: "w1", kind: "work_package", title: "Package one", status: "in_progress", card_id: "card-1" }] },
  };
  const grants = [...Object.keys(outputs), "messages.post"];
  // The work packages land after the rest of the population, in a refresh of their own.
  let waiting = false;
  let release = () => {};
  const held = new Promise<void>(resolve => { release = resolve; });
  await sealApi(page);
  await page.context().addCookies([{ name: "conveyor_dev", value: "ask-fixture", url: baseURL! }]);
  await page.route("**/config.json", route => route.fulfill({ json: { dev_auth: true } }));
  await page.route("**/api/me", route => route.fulfill({ json: { principal, memberships: [tenant], active_tenant: tenant } }));
  await page.route("**/api/actions", route => route.fulfill({ json: {
    actions: grants.map(name => ({ name, idempotent: name !== "messages.post" })),
  } }));
  await page.route("**/api/projects*", route => route.fulfill({ json: {
    items: [{ id: "p1", key: "P1", name: "Alpha", status: "active" }], next_cursor: null,
  } }));
  await page.route("**/api/actions/*/invocations", async route => {
    const action = new URL(route.request().url()).pathname.split("/")[3];
    if (action === "wbs.list") {
      waiting = true;
      await held;
    }
    await route.fulfill({ json: { output: outputs[action] ?? { items: [] } } });
  });
  await page.goto("/#/floor/5/room/op9");
  await expect.poll(() => waiting, { timeout: t(30_000) }).toBe(true);
  await expectRoomSheet(page);
  await clickNode(page, "world.sheet.ask");
  await clickNode(page, field);
  await expectFocus(page, field);
  await page.keyboard.type("Which model ");
  release();
  await expect.poll(async () => (await inspect(page, "inventory")).stations.map(station => station.room))
    .toContain("work-package:card-1");
  await page.keyboard.type("is current?");
  await expect.poll(async () => (await inspect(page, "ui")).values[field]).toBe("Which model is current?");
  await expectFocus(page, field);
});

test.describe("compact agent visit", () => {
  test.use({ hasTouch: true, viewport: { width: 390, height: 844 } });

  test("station notebook saves a tenant draft and reopens read-only (fixture)", async ({ page }, testInfo) => {
    const tenant = { tenant_id: "field-office", slug: "field", name: "Field office", role: "member" };
    const principal = { id: "walker", display_name: "Walker", subject: "dev:walker" };
    const grants = ["documents.list", "documents.get", "documents.compose"];
    const unit = "gemba-station-op9";
    const note = { id: "old", unit, meta: { gemba_station: ROOM }, kind: "document", status: "active",
      created_at: "2026-12-20T08:00:00Z", created_by_name: "Mira", body: "Waiting for a drawing." };
    const original = "776b8651-c745-4f4b-8a46-92ad1ebaa084";
    const docs = [note];
    const saveKeys: string[] = [];
    await sealApi(page);
    await page.context().addCookies([{ name: "conveyor_dev", value: "field-fixture", url: "http://127.0.0.1:8977" }]);
    await page.route("**/config.json", route => route.fulfill({ json: { dev_auth: true } }));
    await page.route("**/api/me", route => route.fulfill({ json: { principal, memberships: [tenant], active_tenant: tenant } }));
    await page.route("**/api/actions", route => route.fulfill({ json: {
      actions: grants.map(name => ({ name, idempotent: name !== "documents.compose" })),
    } }));
    await page.route("**/api/actions/*/invocations", route => {
      const request = route.request();
      const action = new URL(request.url()).pathname.split("/")[3];
      const input = request.postDataJSON().input;
      expect(request.headers()["x-active-tenant"]).toBe(tenant.tenant_id);
      const send = (output: unknown) => route.fulfill({ json: { output } });
      if (action === "documents.list") {
        expect(input).toMatchObject({ unit, kind: "document", limit: 1 });
        const index = input.cursor === "more" ? 1 : 0;
        return send({ items: [{ ...docs[index], body: null }], next_cursor: docs.length > index + 1 ? "more" : null });
      }
      if (action === "documents.get") return send(docs.find(doc => doc.id === input.id));
      if (action === "documents.compose") {
        expect(grants).toContain(action);
        if (input.meta.gemba_parent) {
          expect(input).toEqual({ title: expect.stringContaining("Gemba follow-up"), unit, meta: { ...note.meta, gemba_parent: original },
            body: "Revision approved at review.", publishable: false });
          expect(request.headers()["idempotency-key"]).not.toBe(saveKeys[0]);
          docs.unshift({ ...note, ...input, id: "c1819648-f27c-4c75-a23b-d371c1233e98", created_by_name: "Walker" });
          return send(docs[0]);
        }
        expect(input).toEqual({ title: expect.stringContaining("Gemba observation"), unit, meta: note.meta,
          body: "Drawing checked at the desk.", publishable: false });
        const key = request.headers()["idempotency-key"];
        expect(key).toBeTruthy();
        saveKeys.push(key);
        if (saveKeys.length === 1) {
          docs.unshift({ ...note, ...input, id: original, created_by_name: "Walker" });
          return route.fulfill({ status: 503, body: "Lost response" });
        }
        expect(saveKeys[1]).toBe(saveKeys[0]);
        return send(docs[0]);
      }
      return route.abort();
    });
    const text = async (name: string) => (await inspect(page, "ui")).texts["world.notebook." + name];
    const tap = async (key: string) => {
      await expect.poll(async () => (await inspect(page, "ui")).nodes[key]?.[2]).toBeGreaterThan(0);
      const [x, y, w, h] = (await inspect(page, "ui")).nodes[key];
      await page.touchscreen.tap(x + w / 2, y + h / 2);
    };
    const open = async () => {
      await page.waitForFunction(count => (window as unknown as {__walkGame?: Game}).__walkGame?.platform().manifestCount === count, grants.length);
      await expectRoomSheet(page);
      await tap("world.sheet.notebook");
    };
    await page.goto("/#/floor/5/room/op9");
    await open();
    await expect.poll(() => text("entry")).toContain(note.body);
    await tap("world.observation.body");
    await expectFocus(page, "world.observation.body");
    await page.keyboard.type("Drawing checked at the desk.");
    await page.screenshot({ path: testInfo.outputPath("notebook.png") });
    expect(docs).toHaveLength(1);
    await tap("world.observation.submit");
    await expect.poll(() => text("status")).toContain("Save unconfirmed");
    await tap("world.observation.submit");
    await expect.poll(() => text("status")).toContain("Saved to workspace");
    expect(saveKeys).toHaveLength(2);
    await expect.poll(() => text("entry")).toContain("Drawing checked");
    await tap("world.notebook.older");
    await expect.poll(() => text("entry")).toContain(note.body);
    await tap("world.notebook.latest");
    await expect.poll(() => text("entry")).toContain("Drawing checked");
    await tap("world.notebook.close");
    await expect.poll(async () => (await inspect(page, "ui")).nodes["world.notebook"]).toBeUndefined();
    await open();
    await expect.poll(() => text("entry")).toContain("Drawing checked");
    await tap("world.notebook.follow");
    await expect.poll(() => text("status")).toContain("Following up");
    await tap("world.notebook.unlink");
    await expect.poll(() => text("status")).toContain("without a link");
    await tap("world.notebook.follow");
    await expect.poll(() => text("status")).toContain("Following up");
    await tap("world.observation.body");
    await expectFocus(page, "world.observation.body");
    await page.keyboard.type("Revision approved at review.");
    expect(docs).toHaveLength(2);
    await tap("world.observation.submit");
    await expect.poll(() => text("entry")).toContain("Earlier observation");
    expect(await text("entry")).toContain("Drawing checked");
    await page.screenshot({ path: testInfo.outputPath("follow-up.png") });
    grants.pop();
    await page.reload();
    await open();
    await expect.poll(() => text("entry")).toContain("Drawing checked");
    expect((await inspect(page, "ui")).nodes["world.observation.submit"]).toBeUndefined();
    expect(await text("entry")).toContain("Revision approved at review.");
    expect((await inspect(page, "ui")).nodes["world.notebook.follow"]).toBeUndefined();
    expect(docs).toHaveLength(3);
  });

  test("portrait lens keeps the compact conversation active through cancellation", async ({ page }, testInfo) => {
    await page.route("**/config.json", route => route.fulfill({ json: {} }));
    await page.goto("/#/floor/5/room/op9");
    await page.waitForFunction(() => (window as unknown as { __walkGame?: Game }).__walkGame?.platform().status === "signed-out");
    await expectRoomSheet(page);
    const centre = async (key: string) => {
      await expect.poll(async () => (await inspect(page, "ui")).nodes[key]).toBeDefined();
      const [x, y, w, h] = (await inspect(page, "ui")).nodes[key];
      return { x: x + w / 2, y: y + h / 2 };
    };
    const visit = await centre("world.sheet.visit");
    await page.touchscreen.tap(visit.x, visit.y);
    await expectColleagueContext(page);
    await page.waitForTimeout(1200);
    const initial = await inspect(page, "state");
    const cdp = await page.context().newCDPSession(page);
    const point = await centre("hud.touch.lens");
    const lens = () => expect.poll(async () => (await inspect(page, "state")).verticalFov);
    await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [point] });
    await lens().toBeLessThan(initial.verticalFov * 0.8);
    await page.screenshot({ path: testInfo.outputPath("portrait-mobile.png") });
    await cdp.send("Input.dispatchTouchEvent", { type: "touchCancel", touchPoints: [] });
    await lens().toBeCloseTo(initial.verticalFov, 0);
    await expectColleagueContext(page);
    expect((await inspect(page, "state")).avatar).toEqual(initial.avatar);
    const leave = await centre("hud.prompt.Esc");
    await page.touchscreen.tap(leave.x, leave.y);
    await expect.poll(async () => (await inspect(page, "state")).speakingRoom).toBeNull();
  });

  test("cancel a guided walk by tapping the route prompt", async ({ page }, testInfo) => {
    await page.route("**/config.json", route => route.fulfill({ json: {} }));
    await page.goto("/#/floor/5/room/op9");
    await page.waitForFunction(() => (window as unknown as { __walkGame?: Game }).__walkGame?.platform().status === "signed-out");
    await expectRoomSheet(page);
    const tap = async (key: string) => {
      await expect.poll(async () => (await inspect(page, "ui")).nodes[key]).toBeDefined();
      const [x, y, w, h] = (await inspect(page, "ui")).nodes[key];
      await page.touchscreen.tap(x + w / 2, y + h / 2);
    };
    await tap("world.sheet.visit");
    await expect.poll(async () => (await inspect(page, "state")).prompt).toContain("Walking to Lily Banks");
    await expect.poll(async () => (await inspect(page, "ui")).nodes[SEAT_TAKE]).toBeUndefined();
    const cue = async () => (await inspect(page, "ui")).texts["hud.route.cue"];
    await expect.poll(cue).toMatch(/^(Continue|Turn (left|right|back)( in \d+ m)?)\s+\/\s+\d+ m remaining$/);
    await page.waitForTimeout(800);
    await page.screenshot({ path: testInfo.outputPath("compact-route.png") });
    await tap("hud.prompt.Esc");
    await expect.poll(async () => (await inspect(page, "state")).prompt).not.toContain("Walking to");
    await expect.poll(cue).toBeUndefined();
    await page.waitForTimeout(500);
    const stopped = (await inspect(page, "state")).avatar;
    await page.waitForTimeout(400);
    expect((await inspect(page, "state")).avatar).toEqual(stopped);
    expect((await inspect(page, "state")).speakingRoom).toBeNull();
  });

  for (const mode of ["review", "history", "discover", "records", "denied", "notebook"]) {
    const notebook = mode === "notebook";
    const runId = notebook ? "3d68b146-375f-4d40-8ae6-40ff54465428" : "design-1";
    const review = mode === "review";
    const canCall = mode !== "denied" && !review && !notebook;
    const discovery = mode !== "history" && !review && !notebook;
    test(`job activity and seat thread with tool calls ${mode} (fixture)`, async ({ page }, testInfo) => {
      const grants = ["positions.list", "messages.list", "tool_bindings.list", "runs.list", "runs.get", "tool_calls.list"];
      const posts: unknown[] = [];
      if (review) grants.push("messages.post");
      const entries: Record<string, unknown>[] = [];
      if (notebook) grants.push("documents.compose", "documents.list", "documents.get");
      if (canCall) grants.push("tools.call");
      if (discovery) grants.push("tools.list", "tools.get");
      const operation = { toolkit: "models", toolkit_version: 3, tool: "search.by_name", effect: "read", status: "published", summary: "Find models by name." };
      let completed = false;
      let attempt = 1;
      let messageReads = 0;
      const calls: unknown[] = [];
      const tenant = { tenant_id: "visit-tenant", slug: "visit", name: "Visit", role: "member" };
      const principal = { id: "walker", display_name: "Walker", subject: "dev:walker" };
      const reads: unknown[] = [];
      await sealApi(page);
      await page.context().addCookies([{ name: "conveyor_dev", value: "visit-fixture", url: "http://127.0.0.1:8977" }]);
      await page.route("**/config.json", route => route.fulfill({ json: { dev_auth: true } }));
      await page.route("**/api/me", route => route.fulfill({ json: { principal, memberships: [tenant], active_tenant: tenant } }));
      await page.route("**/api/actions", route => route.fulfill({ json: {
        actions: grants.map(name => ({ name, idempotent: !["tools.call", "messages.post", "documents.compose"].includes(name) })),
      } }));
      await page.route("**/api/actions/*/invocations", route => {
        const request = route.request();
        const action = new URL(request.url()).pathname.split("/")[3];
        const input = request.postDataJSON().input;
        expect(request.headers()["x-active-tenant"]).toBe(tenant.tenant_id);
        const send = (output: unknown) => route.fulfill({ json: { output } });
        if (action === "documents.compose") {
          expect(input).toEqual({ title: expect.stringContaining("Gemba observation"), unit: "gemba-station-op9",
            publishable: false, body: "Check the model revision.",
            meta: { gemba_station: ROOM, gemba_call: { run_id: runId, call_id: "f1c0c402-620c-4ded-a478-ef4355fd244d",
              tool: "models.check", toolkit_version: 3 } } });
          entries.push({ ...input, id: "doc1", kind: "document", status: "active", created_by_name: "Walker",
            created_at: "2026-12-21T09:00:00Z" });
          return send(entries[0]);
        }
        if (action === "documents.list") return send({ items: entries, next_cursor: null });
        if (action === "documents.get") return send(entries[0]);
        if (action === "positions.list") return send([
          { id: "reviewer", title: "Quality", status: "active", meta: { station: "op8" } },
          { id: "closed", title: "Archived", status: "closed", meta: { station: "op7" } },
          { id: "lily", title: "Design", status: "active", binding_id: "design-job", meta: { station: ROOM } },
        ]);
        if (action === "decisions.list") return send({ items: [] });
        if (action === "runs.list") {
          expect(input).toEqual({ limit: 200 });
          const run = { status: completed ? "succeeded" : "running", attempt, created_at: "2026-12-16T08:00:00Z", executor_kind: "agent" };
          return send({ items: [
            { ...run, id: "foreign", job_binding_id: "other-job" },
            { ...run, id: runId, job_binding_id: "design-job" },
            { ...run, id: "design-2", job_binding_id: "design-job", status: "succeeded" },
          ] });
        }
        if (action === "tool_calls.list") {
          expect([runId, "design-2"]).toContain(input.run_id);
          if (discovery) return send({ items: [] });
          const call = { id: "call-1", status: "ok", toolkit_version: 3, latency_ms: 28, input: { secret: "never replay" } };
          if (input.page.cursor) {
            expect(input.page).toEqual({limit:5, cursor:"more"});
            expect(input.run_id).toBe(runId);
            return send({items:[{...call, id:"f1c0c402-620c-4ded-a478-ef4355fd244d", run_id:input.run_id, tool:"models.check", status:"check_failed", error_class:"invalid_model"}]});
          }
          return send({ next_cursor: "more", items: [
            { ...call, run_id: "foreign", tool: "foreign.tool", evidence:{proof:"unrelated"} },
            { ...call, run_id: input.run_id, tool: "models.find", evidence:{proof:"checked"} },
          ] });
        }
        if (action === "tools.list") {
          expect(input).toEqual({ page: { limit: 200 } });
          return send({ items: [
            { ...operation, toolkit: "other" },
            { ...operation, toolkit_version: 2 },
            { ...operation, effect: "write" },
            operation,
          ] });
        }
        if (action === "tools.get") {
          expect(input).toEqual({ toolkit: "models", toolkit_version: 3, tool: operation.tool });
          return send({ ...operation, input_schema: { type: "object", properties: { query: { type: "string" } }, required: ["query"] } });
        }
        if (action === "tools.call") {
          calls.push(input);
          return send({ status: "ok", data: mode === "records"
            ? { rows: ["First", "Second", "Third", "Fourth"].map((name, id) => ({ id, name })) }
            : discovery ? { rows: "x".repeat(350), tail: "Finished" } : { count: 2 } });
        }
        if (action === "runs.get") return send({ run: { id: input.id, status: "running" } });
        if (action === "messages.post") {
          posts.push(input);
          return send({ id: "sent" });
        }
        reads.push({ action, input });
        if (action === "tool_bindings.list") return send({ items: [
          { job_binding_id: "design-job", toolkit_key: "models", toolkit_version: 3, enabled: true, effect_ceiling: "read" },
          { job_binding_id: "other-job", toolkit_key: "unrelated", toolkit_version: 1, enabled: true, effect_ceiling: "write" },
        ] });
        if (action === "messages.list") {
          messageReads++;
          if (mode === "denied" && messageReads > 1) {
            const note = { id: "n1", intent: "inform", created_at: "2026-12-16T08:01:00Z" };
            if (input.cursor === "n1") {
              return send({ messages: [{ ...note, id: "n2", to_position_id: "lily", body: "Review ready" }] });
            }
            return send({ messages: [{ ...note, to_position_id: "another-seat", body: "Wrong seat" }], next_cursor: "n1" });
          }
          return send({ messages: [], threads: [] });
        }
        return route.abort();
      });
      await page.goto("/#/floor/5/room/op9");
      await page.waitForFunction(count => (window as unknown as {__walkGame?: Game}).__walkGame?.platform().manifestCount === count, grants.length);
      await expectRoomSheet(page);
      const tap = async (key: string) => {
        await expect.poll(async () => (await inspect(page, "ui")).nodes[key]).toBeDefined();
        const [x, y, w, h] = (await inspect(page, "ui")).nodes[key];
        await page.touchscreen.tap(x + w / 2, y + h / 2);
      };
      const start = (await inspect(page, "state")).avatar;
      await expect.poll(async () => (await inspect(page, "ui")).texts["world.sheet.job"]).toContain("Latest job · running");
      await page.screenshot({ path: testInfo.outputPath("compact-station.png") });
      await tap("world.sheet.tools");
      await expect.poll(async () => (await inspect(page, "ui")).texts["world.toolkits"]).toBe("models v3 · read");
      await page.screenshot({ path: testInfo.outputPath("compact-tools.png") });
      await tap("world.activity.open");
      await expect.poll(async () => (await inspect(page, "ui")).texts["world.activity.run"]).toContain(runId.slice(0, 8));
      await tap("world.activity.older");
      await expect.poll(async () => (await inspect(page, "ui")).texts["world.activity.run"]).toContain("design-2");
      expect((await inspect(page, "ui")).nodes["world.activity.prepare.0"]).toBeUndefined();
      await tap("world.activity.newer");
      await expect.poll(async () => (await inspect(page, "ui")).texts["world.activity.run"]).toContain(runId.slice(0, 8));
      await page.screenshot({ path: testInfo.outputPath("history.png") });
      if (notebook) {
        expect((await inspect(page, "ui")).nodes["world.activity.observe.0"]).toBeUndefined();
        await tap("world.activity.olderCalls");
        await expect.poll(async () => (await inspect(page, "ui")).texts["world.activity.outcome.0"]).toContain("invalid_model");
        await tap("world.activity.observe.0");
        const entry = async () => (await inspect(page, "ui")).texts["world.notebook.entry"];
        await expect.poll(entry).toContain(runId);
        await tap("world.observation.body");
        await expectFocus(page, "world.observation.body");
        await page.keyboard.type("Check the model revision.");
        await page.screenshot({path:testInfo.outputPath("linked-observation.png")});
        expect(entries).toHaveLength(0);
        await tap("world.observation.submit");
        await expect.poll(async () => (await inspect(page, "ui")).texts["world.notebook.status"]).toContain("Saved to workspace");
        await tap("world.notebook.close");
        await expect.poll(async () => (await inspect(page, "ui")).texts["world.activity.outcome.0"]).toContain("invalid_model");
        await tap("world.activity.back");
        await tap("world.toolbox.close");
        await tap("world.sheet.notebook");
        await expect.poll(entry).toContain("Check the model revision.");
        expect(await entry()).toContain(runId);
        await page.screenshot({path:testInfo.outputPath("linked-history.png")});
        await tap("world.notebook.run");
        await expect(page).toHaveURL(new RegExp("/dest/runs/" + runId + "$"));
        expect(entries).toHaveLength(1);
        expect(calls).toEqual([]);
        expect(posts).toEqual([]);
        return;
      }
      expect((await inspect(page, "ui")).nodes["world.activity.observe.0"]).toBeUndefined();
      if (review) {
        await tap("world.activity.ask.0");
        await tap("world.colleague.close");
        expect(posts).toEqual([]);
        await tap("world.activity.olderCalls");
        await expect.poll(async () => (await inspect(page, "ui")).texts["world.activity.outcome.0"]).toContain("invalid_model");
        await tap("world.activity.ask.0");
        await expect.poll(async () => (await inspect(page, "ui")).texts["world.colleague.thread"]).toContain("No messages");
        expect((await inspect(page, "ui")).nodes["world.colleague.ask.body"][3]).toBeGreaterThanOrEqual(140);
        await page.screenshot({ path: testInfo.outputPath("call-question.png") });
        expect(posts).toEqual([]);
        await tap("world.colleague.ask.submit");
        await expect.poll(async () => (await inspect(page, "ui")).texts["world.colleague.posted"]).toContain("Question posted");
        expect(posts).toEqual([{to_position_id:"lily", intent:"ask", body:"What went wrong and what should we check next?\nmodels.check v3 · run design-1 · call f1c0c402-620c-4ded-a478-ef4355fd244d"}]);
        await tap("world.colleague.close");
        await expect.poll(async () => (await inspect(page, "ui")).texts["world.activity.outcome.0"]).toContain("invalid_model");
        await tap("world.activity.consult.0");
        await expect.poll(async () => (await inspect(page, "ui")).nodes["world.activity.recipient.op8"]).toBeDefined();
        const roster = (await inspect(page, "ui")).nodes;
        expect(Object.keys(roster).filter(key => key.startsWith("world.activity.recipient."))).toEqual(["world.activity.recipient.op8"]);
        await page.screenshot({ path: testInfo.outputPath("second-opinion.png") });
        await tap("world.activity.recipient.op8");
        await expect.poll(async () => (await inspect(page, "ui")).texts["world.colleague.thread"]).toContain("No messages");
        expect(posts).toHaveLength(1);
        await tap("world.colleague.ask.submit");
        await expect.poll(() => posts.length).toBe(2);
        expect(posts[1]).toEqual({ ...posts[0] as object, to_position_id: "reviewer" });
        await tap("world.colleague.close");
        await tap("world.activity.ledger");
        await expect.poll(async () => (await inspect(page, "ui")).texts["world.activity.outcome.0"]).toContain("invalid_model");
        expect((await inspect(page, "state")).avatar).toEqual(start);
        expect(calls).toEqual([]);
        return;
      }
      expect((await inspect(page, "ui")).nodes["world.activity.ask.0"]).toBeUndefined();
      expect((await inspect(page, "ui")).nodes["world.activity.consult.0"]).toBeUndefined();
      if (mode === "history") {
        await tap("world.activity.evidence.0");
        await tap("world.activity.result.open.0");
        await expect.poll(async () => (await inspect(page, "ui")).texts["world.activity.result"]).toContain("checked");
        await page.screenshot({path:testInfo.outputPath("evidence.png")});
        await tap("world.activity.ledger");
        await tap("world.activity.olderCalls");
        await expect.poll(async () => (await inspect(page, "ui")).texts["world.activity.outcome.0"]).toContain("invalid_model");
        expect((await inspect(page, "ui")).nodes["world.activity.prepare.0"]).toBeUndefined();
        await tap("world.activity.newerCalls");
        await expect.poll(async () => (await inspect(page, "ui")).nodes["world.activity.evidence.0"]).toBeDefined();
        attempt = 2;
        await tap("world.activity.refresh");
        await expect.poll(async () => (await inspect(page, "ui")).texts["world.activity.run"]).toContain("Attempt 2");
        expect((await inspect(page, "ui")).texts["world.activity.run"]).toContain(runId.slice(0, 8));
        expect(calls).toEqual([]);
      }
      if (canCall) {
        if (discovery) {
          await tap("world.activity.discover");
          await expect.poll(async () => (await inspect(page, "ui")).nodes["world.activity.operation.0"]).toBeDefined();
          expect((await inspect(page, "ui")).nodes["world.activity.operation.1"]).toBeUndefined();
          await page.screenshot({ path: testInfo.outputPath("discovery.png") });
          await tap("world.activity.operation.0");
          await expect.poll(async () => (await inspect(page, "ui")).texts["world.activity.fields"]).toContain("query (string, required)");
        } else {
          await tap("world.activity.prepare.0");
        }
        const field = discovery ? "world.activity.call.query" : "world.activity.call.input";
        await tap(field);
        await expectFocus(page, field);
        await page.keyboard.type(discovery ? "flow" : '{"query":"flow"}');
        await page.screenshot({ path: testInfo.outputPath("prepare.png") });
        expect(calls).toEqual([]);
        await tap("world.activity.call.submit");
        if (mode === "records") {
          await tap("world.activity.result.open.0");
          await tap("world.activity.nextResult");
          await page.screenshot({ path: testInfo.outputPath("rows.png") });
          await tap("world.activity.result.open.3");
          await tap("world.activity.result.open.1");
          await expect.poll(async () => (await inspect(page, "ui")).texts["world.activity.result"]).toContain("Fourth");
          await tap("world.activity.result.up");
          await expect.poll(async () => (await inspect(page, "ui")).texts["world.activity.result.path"]).toContain("Row 4");
          await tap("world.activity.result.up");
          await expect.poll(async () => (await inspect(page, "ui")).nodes["world.activity.result.open.3"]).toBeDefined();
          await tap("world.activity.result.raw");
          await tap("world.activity.result.browse");
        } else if (discovery) {
          await tap("world.activity.nextResult");
          await expect.poll(async () => (await inspect(page, "ui")).texts["world.activity.result"]).toContain("Finished");
          await tap("world.activity.refresh");
          await expect.poll(async () => (await inspect(page, "ui")).texts["world.activity.run"]).toContain(runId.slice(0, 8));
        } else {
          await expect.poll(async () => (await inspect(page, "ui")).texts["world.activity.status"]).toContain('{"count":2}');
        }
        expect(calls).toEqual([{ run_id: "design-1", tool: discovery ? "models.search.by_name" : "models.find", input: { query: "flow" } }]);
      } else {
        expect((await inspect(page, "ui")).nodes["world.activity.prepare.0"]).toBeUndefined();
        await tap("world.activity.discover");
        await expect.poll(async () => (await inspect(page, "ui")).texts["world.activity.status"]).toContain("cannot submit");
        expect((await inspect(page, "ui")).nodes["world.activity.operation.0"]).toBeUndefined();
        expect(calls).toEqual([]);
      }
      await tap("world.activity.back");
      await tap("world.toolbox.close");
      await expect.poll(async () => (await inspect(page, "ui")).nodes["world.toolbox"]).toBeUndefined();
      if (mode === "discover") {
        completed = true;
        await expect.poll(async () => (await inspect(page, "ui")).texts["world.sheet.job"], { timeout: 22_000 }).toContain("Latest job · succeeded");
      }
      await tap("world.sheet.ask");
      await expect.poll(async () => (await inspect(page, "ui")).texts["world.colleague.thread"]).toContain("No messages");
      expect((await inspect(page, "ui")).nodes["world.colleague.ask.submit"]).toBeUndefined();
      expect((await inspect(page, "state")).avatar).toEqual(start);
      expect(reads).toEqual([
        { action: "tool_bindings.list", input: { job_binding_id: "design-job", enabled: true, page: { limit: 200 } } },
        ...(discovery ? [{ action: "tool_bindings.list", input: { job_binding_id: "design-job", enabled: true, page: { limit: 200 } } }] : []),
        { action: "messages.list", input: { to_position_id: "lily" } },
      ]);
      if (mode === "denied") {
        const thread = async () => (await inspect(page, "ui")).texts["world.colleague.thread"];
        await expect.poll(thread, { timeout: 25_000 }).toContain("Review ready");
        expect(await thread()).not.toContain("Wrong seat");
        expect(reads.at(-1)).toEqual({ action: "messages.list", input: { to_position_id: "lily", cursor: "n1" } });
        await page.screenshot({ path: testInfo.outputPath("thread-update.png") });
      }
      await tap("world.colleague.close");
      await tap("world.sheet.tools");
      await tap("world.activity.open");
      // The async run read replaces the loading panel and recentres the dialog.
      // Wait until Open run has the same hit area across two layouts.
      let previous: Rect | undefined;
      await expect.poll(async () => {
        const rect = (await inspect(page, "ui")).nodes["world.activity.detail"];
        const stable = rect && rect[2] > 0 && rect[3] > 0 && rect.every((v, i) => previous?.[i] === v);
        previous = rect;
        return stable;
      }).toBe(true);
      await tap("world.activity.detail");
      await expect(page).toHaveURL(/#\/floor\/5\/dest\/runs\/design-1$/);
      await expect.poll(async () => (await inspect(page, "ui")).texts["dest.read.0.table.row.0.cell.0"]).toBe("running");
    });
  }
});

test("agent visit across floors can be cancelled and resumed from the station", async ({ page }, testInfo) => {
  await page.route("**/config.json", route => route.fulfill({ json: {} }));
  await page.goto("/");
  await page.waitForFunction(() => (window as unknown as {__walkGame?: Game}).__walkGame?.platform().status === "signed-out");
  await page.locator(CANVAS).focus();
  await page.keyboard.press("Control+Shift+P");
  await expectFocus(page, "palette.search");
  await page.keyboard.type("sofia moss");
  await expect.poll(async () => (await inspect(page, "ui")).palette.results).toEqual(["room:2:lead3"]);
  await page.keyboard.press("Enter");
  await expectRoomSheet(page, "lead3", 2);
  expect((await inspect(page, "state")).floor).toBe(2);
  await clickNode(page, "world.sheet.visit");
  await expect.poll(async () => (await inspect(page, "state")).prompt).toContain("Walking to Sofia Moss");
  await page.keyboard.press("Escape");
  await expect.poll(async () => (await inspect(page, "state")).prompt).not.toContain("Walking to");
  expect((await inspect(page, "state")).speakingRoom).toBeNull();
  await page.goBack();
  await expectRoomSheet(page, "lead3", 2);
  await clickNode(page, "world.sheet.visit");
  await expect.poll(async () => (await inspect(page, "state")).speakingRoom, { timeout: t(35_000) }).toBe("lead3");
  await page.screenshot({ path: testInfo.outputPath("it-operations.png") });
  await clickNode(page, "hud.prompt.Q");
  await expect.poll(async () => (await inspect(page, "ui")).texts["world.colleague.thread"]).toContain("Sign in");
  await clickNode(page, "world.colleague.close");
  await expect.poll(async () => (await inspect(page, "ui")).nodes["hud.prompt.Q"]).toBeDefined();
  expect((await inspect(page, "state")).speakingRoom).toBe("lead3");
  await clickNode(page, SEAT_TAKE);
  await expect.poll(async () => (await inspect(page, "ui")).nodes[SEAT_STAND], { timeout: t(20_000) }).toBeDefined();
  await page.locator(CANVAS).focus();
  await page.keyboard.press("KeyV");
  await expect.poll(async () => (await inspect(page, "state")).firstPerson).toBe(true);
  await expect.poll(async () => (await inspect(page, "ui")).nodes["world.reticle"]).toBeDefined();
  await expect.poll(async () => Math.abs((await inspect(page, "state")).devices.lead3?.[0] - 640)).toBeLessThan(12);
  await clickWorldTarget(page, "devices", "lead3");
  await expect(page).toHaveURL(/#\/floor\/2\/dest\/operations$/);
});

test("agent visit on T2 keeps the seated walker on the floor and resets the camera", async ({ page }, testInfo) => {
  await page.route("**/config.json", route => route.fulfill({ json: {} }));
  test.setTimeout(t(100_000));
  await page.goto("/#/floor/2/room/lead3");
  await page.waitForFunction(() => (window as unknown as {__walkGame?: Game}).__walkGame?.platform().status === "signed-out");
  await expectRoomSheet(page, "lead3", 2);
  await clickNode(page, "world.sheet.visit");
  await expect.poll(async () => (await inspect(page, "state")).speakingRoom, { timeout: t(35_000) }).toBe("lead3");
  await clickNode(page, SEAT_TAKE);
  await expect.poll(async () => (await inspect(page, "ui")).nodes[SEAT_STAND], { timeout: t(20_000) }).toBeDefined();
  await expect.poll(async () => {
    const seated = await inspect(page, "state");
    return seated.floorBase - seated.avatarY;
  }).toBeCloseTo(0.35, 2);
  await page.screenshot({ path: testInfo.outputPath("seated.png") });
  await page.locator(CANVAS).focus();
  await page.keyboard.press("KeyV");
  await expect.poll(async () => (await inspect(page, "state")).firstPerson).toBe(true);
  await expect.poll(async () => (await inspect(page, "state")).yaw).toBe(0);
  await expect.poll(async () => (await inspect(page, "ui")).nodes["world.reticle"]).toBeDefined();
  await page.screenshot({ path: testInfo.outputPath("desk-view.png") });
  await page.keyboard.press("KeyV");
  await expect.poll(async () => (await inspect(page, "state")).firstPerson).toBe(false);
  await page.locator(CANVAS).focus();
  await page.keyboard.press("KeyE");
  await expectRoomSheet(page, "lead3", 2);
  await clickNode(page, "world.sheet.close");
  await expect.poll(async () => (await inspect(page, "state")).sheetOpen).toBe(false);
  await clickNode(page, SEAT_STAND);
  await expect.poll(async () => (await inspect(page, "ui")).nodes[SEAT_TAKE]).toBeDefined();
  await page.locator(CANVAS).focus();
  await page.keyboard.press("KeyV");
  await expect.poll(async () => (await inspect(page, "state")).firstPerson).toBe(true);
  const position = (await inspect(page, "state")).avatar;
  await page.keyboard.press("KeyR");
  await expect.poll(async () => (await inspect(page, "state")).yaw).toBe(0);
  expect((await inspect(page, "state")).firstPerson).toBe(true);
  expect((await inspect(page, "state")).avatar).toEqual(position);
  await page.keyboard.press("KeyV");
  await clickNode(page, SEAT_TAKE);
  await expect.poll(async () => (await inspect(page, "ui")).nodes[SEAT_STAND]).toBeDefined();
  await page.keyboard.press("Control+Shift+P");
  await expectFocus(page, "palette.search");
  await page.keyboard.type("lily banks");
  await expect.poll(async () => (await inspect(page, "ui")).palette.results).toEqual(["room:5:op9"]);
  await page.keyboard.press("Enter");
  await expectRoomSheet(page);
  await expect.poll(async () => (await inspect(page, "ui")).nodes[SEAT_STAND]).toBeUndefined();
  expect((await inspect(page, "ui")).texts[SEAT_ROLE]).toBeUndefined();
});
