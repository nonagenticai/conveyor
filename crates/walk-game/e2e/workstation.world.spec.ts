import { expect, test, type Page, type Response, type TestInfo } from "@playwright/test";
import { t } from "./timeouts";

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
    prompt: string;
    dialogue: string;
    speakingRoom: string | null;
    colleagues: Record<string, [number, number]>;
    devices: Record<string, [number, number]>;
    selected: string | null;
    sheetOpen: boolean;
    look: { gltf: boolean; graph: boolean; targets: number; wired: number };
  };
  inventory: () => {
    code: string;
    people: { room: string; name: string; role: string; x: number }[];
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
  await expect.poll(async () => (await inspect(page, "ui")).nodes?.[key], {
    timeout: t(10_000),
  }).toBeDefined();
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

async function expectRoomSheet(page: Page, room = ROOM) {
  await expect(page).toHaveURL(room === ROOM ? ROOM_URL : new RegExp(`#\\/floor\\/5\\/room\\/${room}$`));
  await expect.poll(async () => {
    const state = await inspect(page, "state");
    return { selected: state.selected, sheetOpen: state.sheetOpen };
  }).toEqual({ selected: room, sheetOpen: true });
}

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
  await walkUntil(page, "KeyA", ({ avatar }) => Math.abs(avatar[0] - x) < 0.23);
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
  await walkUntil(page, "KeyA", ({ avatar }) => Math.abs(avatar[0] - x) < 0.23);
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
  // The same physical entry as WALK-O1.1: an O1 colleague's workstation. Signed out, both
  // reads must be refused and no portfolio row may render.
  await approachColleague(page);
  await clickNode(page, WORKSTATION);
  await expect(page).toHaveURL(TODAY_URL);
  await expect.poll(async () => {
    const { reads } = await inspect(page, "destinations");
    return (reads ?? []).map((read) => [read.action, read.status]);
  }).toEqual([[PORTFOLIOS, "denied"], [PROGRAMMES, "denied"]]);
  const { nodes, texts } = await inspect(page, "ui");
  expect(nodes["dest.read.0.table.row.0.cell"]).toBeUndefined();
  expect(texts["dest.read.0.table.row.0.cell.0"]).toBeUndefined();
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
    after = await inspect(page, "state");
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
