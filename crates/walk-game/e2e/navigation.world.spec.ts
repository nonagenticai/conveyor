import { expect, test, type Page } from "@playwright/test";
import { t } from "./timeouts";

type Rect = [number, number, number, number];
type Walk = {
  look: { twilight: number; rain: number };
  avatar: [number, number];
  avatarY: number;
  speed: number;
  yaw: number;
  camera: [number, number, number];
  verticalFov: number;
  firstPerson: boolean;
  floor: number;
  floorBase: number;
  frame: number;
  liftPhase: string;
  liftTarget: number;
  prompt: string;
  selected: string | null;
};
type Game = {
  state: () => Walk;
  ui: () => { nodes: Record<string, Rect>; texts: Record<string, string>; focus: string | null };
  platform: () => {
    status: string;
    authMode: string;
    manifestCount: number;
    tenant: { id: string; slug: string } | null;
  };
};

const CANVAS = "#walk-game-canvas";
const FLOORS = ["S2", "S1", "T2", "T1", "O2", "O1", "B1", "B2", "B3"];

function read<K extends keyof Game>(page: Page, name: K): Promise<ReturnType<Game[K]>> {
  return page.evaluate((name) =>
    (window as unknown as { __walkGame: Game }).__walkGame[name](), name,
  ) as Promise<ReturnType<Game[K]>>;
}

async function node(page: Page, name: string) {
  return (await read(page, "ui")).nodes?.[name];
}

async function click(page: Page, name: string) {
  await expect.poll(() => node(page, name)).toBeDefined();
  const [x, y, w, h] = (await node(page, name))!;
  const canvas = (await page.locator(CANVAS).boundingBox())!;
  await page.mouse.move(canvas.x + x + w / 2, canvas.y + y + h / 2);
  await page.waitForTimeout(t(140));
  await page.mouse.down();
  await page.waitForTimeout(t(140));
  await page.mouse.up();
}

async function ready(page: Page) {
  await page.waitForFunction(() => {
    const game = (window as unknown as { __walkGame?: Game }).__walkGame;
    return (game?.state().frame ?? 0) > 10;
  });
  await page.locator(CANVAS).focus();
}

async function walkUntil(page: Page, key: string, reaches: (state: Walk) => boolean) {
  await page.keyboard.down(key);
  try {
    await expect.poll(async () => reaches(await read(page, "state")), {
      intervals: [35, 40, 50],
      timeout: t(12_000),
    }).toBe(true);
  } finally {
    await page.keyboard.up(key);
  }
}

test("night lighting reverses during film orbit and restores dusk", async ({ page }, testInfo) => {
  await page.goto("/");
  await ready(page);
  const state = () => read(page, "state");
  const light = () => expect.poll(async () => (await state()).look.twilight);
  const start = await state();
  expect(start.look.twilight).toBe(0);
  await page.keyboard.press("KeyB");
  await page.keyboard.press("KeyL");
  await light().toBeGreaterThan(0.1);
  await page.keyboard.press("KeyL");
  await light().toBe(0);
  await page.keyboard.press("KeyL");
  await light().toBe(1);
  await page.keyboard.press("KeyY");
  await expect.poll(async () => (await state()).look.rain).toBe(1);
  expect((await state()).look.twilight).toBe(1);
  expect((await state()).yaw).toBeGreaterThan(start.yaw + 0.3);
  expect((await state()).avatar).toEqual(start.avatar);
  await page.screenshot({ path: testInfo.outputPath("night.png") });
  await page.keyboard.press("KeyL");
  await light().toBe(0);
});

test("film wheel zoom holds through inspection and keeps orbiting", async ({ page }, testInfo) => {
  await page.goto("/");
  await ready(page);
  const state = () => read(page, "state");
  const fov = () => expect.poll(async () => (await state()).verticalFov);
  await page.keyboard.press("KeyB");
  await expect.poll(() => node(page, "world.clean")).toBeDefined();
  await page.mouse.move(640, 345);
  await page.mouse.wheel(0, -160);
  await fov().toBeLessThan(35);
  const shot = await state();
  await page.keyboard.down("KeyZ");
  await fov().toBeLessThan(25);
  await page.keyboard.up("KeyZ");
  await fov().toBeGreaterThan(30);
  await expect.poll(async () => (await state()).yaw).toBeGreaterThan(shot.yaw + 0.15);
  expect((await state()).verticalFov).toBeLessThan(35);
  await page.screenshot({ path: testInfo.outputPath("film-wheel.png") });
  await page.keyboard.press("KeyC");
  await fov().toBeCloseTo(55, 1);
});

test("film orbit holds position and hands the camera back to drag, jog and first person", async ({ page }, testInfo) => {
  await page.goto("/");
  await ready(page);
  const state = () => read(page, "state");
  const start = await state();
  await page.keyboard.press("KeyB");
  await expect.poll(() => node(page, "world.clean")).toBeDefined();
  await expect.poll(async () => (await state()).yaw).toBeGreaterThan(start.yaw + 0.65);
  expect((await state()).avatar).toEqual(start.avatar);
  await page.screenshot({ path: testInfo.outputPath("orbit.png") });
  await page.mouse.move(640, 345);
  await page.mouse.down();
  const before = await state();
  await page.mouse.move(750, 345, { steps: 8 });
  await page.mouse.up();
  await expect.poll(async () => (await state()).yaw).toBeLessThan(before.yaw - 0.3);
  const held = await state();
  await expect.poll(async () => (await state()).frame).toBeGreaterThan(held.frame + 8);
  expect((await state()).yaw).toBeCloseTo(held.yaw, 3);
  await page.keyboard.press("KeyR");
  await page.keyboard.down("Shift");
  await walkUntil(page, "KeyA", s => s.verticalFov > 58);
  await page.keyboard.up("Shift");
  await expect.poll(async () => (await state()).verticalFov).toBeCloseTo(55, 1);
  await page.keyboard.press("KeyB");
  await expect.poll(async () => (await state()).yaw).toBeGreaterThan(0.1);
  await page.keyboard.press("KeyV");
  await expect.poll(async () => (await state()).firstPerson).toBe(true);
  await page.keyboard.press("KeyC");
  await expect.poll(() => node(page, "world.clean")).toBeUndefined();
});

test("clean view keeps the camera and walk live, consumes the restoring click and yields to maps", async ({ page }, testInfo) => {
  await page.goto("/");
  await ready(page);
  const state = () => read(page, "state");
  const clean = () => expect.poll(() => node(page, "world.clean"));
  const start = await state();
  await page.keyboard.press("KeyC");
  await clean().toBeDefined();
  await page.waitForTimeout(500);
  await page.screenshot({path: testInfo.outputPath("clean-floor.png")});
  await page.keyboard.down("KeyZ");
  await expect.poll(async () => (await state()).verticalFov).toBeLessThan(25);
  await page.screenshot({path: testInfo.outputPath("clean-jacket.png")});
  await page.mouse.move(640, 320);
  await page.mouse.down();
  await page.mouse.move(525, 335, {steps: 10});
  await page.mouse.up();
  await expect.poll(async () => (await state()).yaw).toBeGreaterThan(start.yaw + 0.15);
  await clean().toBeDefined();
  await page.keyboard.up("KeyZ");
  await page.keyboard.press("KeyR");
  await walkUntil(page, "KeyA", s => s.avatar[0] < start.avatar[0] - 0.6);
  await expect.poll(async () => (await state()).speed).toBeLessThan(0.01);
  const stopped = await state();
  await clean().toBeDefined();
  await click(page, "hud.settings");
  await clean().toBeUndefined();
  expect(await node(page, "controls.close")).toBeUndefined();
  await expect.poll(async () => (await state()).frame).toBeGreaterThan(stopped.frame + 5);
  expect((await state()).avatar).toEqual(stopped.avatar);
  expect((await state()).selected).toBeNull();
  await page.keyboard.press("KeyC");
  await clean().toBeDefined();
  await page.keyboard.press("KeyM");
  await expect.poll(() => node(page, "map.plan")).toBeDefined();
  await clean().toBeUndefined();
});

test("inspection lens and shoulder swap preserve player position and restore framing", async ({ page }, testInfo) => {
  await page.goto("/");
  await ready(page);
  const state = () => read(page, "state");
  const start = await state();
  const fov = () => expect.poll(async () => (await state()).verticalFov);
  expect(start.verticalFov).toBeCloseTo(55, 1);
  await page.keyboard.press("KeyX");
  await expect.poll(async () => (await state()).camera[0]).toBeLessThan(start.avatar[0] - 0.35);
  await page.keyboard.down("KeyZ");
  await fov().toBeLessThan(25);
  await expect.poll(() => node(page, "world.label.you")).toBeUndefined();
  expect((await state()).camera[0]).toBeLessThan(start.avatar[0] - 0.55);
  await page.screenshot({ path: testInfo.outputPath("shoulder.png") });
  await page.mouse.move(640, 345);
  await page.mouse.down();
  await page.mouse.move(740, 345, { steps: 6 });
  await page.mouse.up();
  await expect.poll(async () => (await state()).yaw).toBeCloseTo(-0.21, 1);
  await page.keyboard.up("KeyZ");
  await fov().toBeCloseTo(55, 1);
  await page.keyboard.press("KeyR");
  await expect.poll(async () => (await state()).camera[0]).toBeCloseTo(start.camera[0], 2);
  await expect.poll(() => node(page, "world.label.you")).toBeDefined();
  await page.keyboard.press("KeyV");
  await expect.poll(async () => (await state()).firstPerson).toBe(true);
  await page.keyboard.down("KeyZ");
  await fov().toBeLessThan(25);
  await page.screenshot({ path: testInfo.outputPath("first-person.png") });
  await page.keyboard.up("KeyZ");
  await fov().toBeCloseTo(55, 1);
  expect((await state()).avatar).toEqual(start.avatar);
});

test("a jogging walker can reverse across the lobby and settle to rest", async ({ page }) => {
  await page.route("**/config.json", route => route.fulfill({ json: {} }));
  await page.goto("/");
  await ready(page);
  const [start] = (await read(page, "state")).avatar;
  await page.keyboard.down("Shift");
  try {
    await walkUntil(page, "KeyA", ({ avatar, speed }) => avatar[0] < start - 2 && speed > 2.9);
    await walkUntil(page, "KeyD", ({ avatar, speed }) => avatar[0] >= start && speed > 2.9);
  } finally {
    await page.keyboard.up("Shift");
  }
  await expect.poll(async () => (await read(page, "state")).speed).toBeLessThan(0.01);
  const stopped = await read(page, "state");
  await expect.poll(async () => (await read(page, "state")).frame).toBeGreaterThan(stopped.frame + 5);
  expect((await read(page, "state")).avatar).toEqual(stopped.avatar);
});

test("the building map previews floors and opens a room record", async ({ page }, testInfo) => {
  await page.goto("/");
  await ready(page);
  await page.keyboard.press("KeyM");
  await expect.poll(async () => (await read(page, "ui")).focus).toBe("map.floors");
  const keys = Object.keys((await read(page, "ui")).nodes);
  expect(keys.filter((key) => key.startsWith("map.floor.")).sort())
    .toEqual(FLOORS.map((code) => "map.floor." + code).sort());

  await page.keyboard.press("Home");
  await page.keyboard.press("Enter");
  await expect.poll(async () => (await read(page, "ui")).texts["map.preview"])
    .toContain("S2");
  expect((await read(page, "state")).floor).toBe(5);
  await expect(page).toHaveURL(/#\/floor\/5$/);
  await testInfo.attach("building-map", { body: await page.screenshot(), contentType: "image/png" });
  await click(page, "map.room.ceo");
  await expect(page).toHaveURL(/#\/floor\/0\/room\/ceo$/);
  await expect.poll(async () => (await read(page, "state")).selected).toBe("ceo");
  await page.keyboard.press("Escape");

  await click(page, "hud.map");
  await expect.poll(async () => (await read(page, "ui")).focus).toBe("map.floors");
  await page.keyboard.press("End");
  await page.keyboard.press("Enter");
  await expect.poll(async () => (await read(page, "ui")).texts["map.preview"]).toContain("B3");
  expect((await read(page, "state")).floor).toBe(0);
  await click(page, "map.travel");
  await expect(page).toHaveURL(/#\/floor\/8$/);
});

test("the building map walks to the lift and the andon cord from its landmarks", async ({ page }, testInfo) => {
  await page.goto("/");
  await ready(page);
  await page.keyboard.press("KeyM");
  await expect.poll(() => node(page, "map.lift")).toBeDefined();
  await expect.poll(() => node(page, "map.andon")).toBeDefined();
  await click(page, "map.lift");
  await expect.poll(() => node(page, "map.plan")).toBeUndefined();
  await expect.poll(async () => (await read(page, "state")).prompt, { timeout: t(30_000) })
    .toContain("Call lift");
  await testInfo.attach("map-lift-walk", { body: await page.screenshot(), contentType: "image/png" });
  await page.keyboard.press("KeyM");
  await expect.poll(() => node(page, "map.andon")).toBeDefined();
  await click(page, "map.andon");
  await expect.poll(() => node(page, "map.plan")).toBeUndefined();
  await expect.poll(async () => (await read(page, "state")).prompt, { timeout: t(30_000) })
    .toContain("Inspect the andon cord");
});

function watchRenderer(page: Page) {
  const faults: string[] = [];
  page.on("pageerror", error => faults.push(error.message));
  page.on("console", message => {
    if (/panicked at|wasm trap|shader.*error|webgl.*(?:invalid|lost)|unreachable executed/i.test(message.text())) {
      faults.push(message.text());
    }
  });
  return faults;
}

test("street traffic passes the B3 windows at dusk and in rain", async ({ page }, testInfo) => {
  const faults = watchRenderer(page);
  await page.route("**/config.json", route => route.fulfill({ json: {} }));
  await page.goto("/#/floor/8");
  await ready(page);
  const state = () => read(page, "state");
  await expect.poll(async () => (await state()).floor).toBe(8);
  await walkUntil(page, "KeyS", s => s.avatar[1] > 9.5);
  await page.keyboard.press("KeyV");
  await expect.poll(async () => (await state()).firstPerson).toBe(true);
  await page.mouse.move(295, 350);
  await page.mouse.down();
  await page.mouse.move(923, 408, { steps: 12 });
  await page.mouse.up();
  await expect.poll(async () => Math.cos((await state()).yaw)).toBeLessThan(-0.98);
  await page.keyboard.press("KeyC");
  await expect.poll(() => node(page, "world.clean")).toBeDefined();
  await expect.poll(async () => (await state()).speed).toBeLessThan(0.01);
  const still = await state();
  await page.screenshot({ path: testInfo.outputPath("street-dusk.png") });
  // Below the horizon, with rain and HUD off, only the cars cross the road.
  const clip = { x: 255, y: 350, width: 770, height: 190 };
  const before = await page.screenshot({ clip });
  await expect.poll(async () => !(await page.screenshot({ clip })).equals(before)).toBe(true);
  await page.keyboard.press("KeyL");
  await expect.poll(async () => (await state()).look.twilight).toBe(1);
  await page.keyboard.press("KeyY");
  await expect.poll(async () => (await state()).look.rain).toBe(1);
  await page.screenshot({ path: testInfo.outputPath("street-rain.png") });
  expect((await state()).avatar).toEqual(still.avatar);
  expect((await state()).yaw).toEqual(still.yaw);
  expect(faults).toEqual([]);
});

test("skyline train crosses the vista with the camera at rest", async ({ page }, testInfo) => {
  const faults = watchRenderer(page);
  await page.route("**/config.json", route => route.fulfill({ json: {} }));
  await page.goto("/");
  await ready(page);
  await page.keyboard.down("Shift");
  try {
    await walkUntil(page, "KeyS", ({ avatar }) => avatar[1] > 10.1);
  } finally {
    await page.keyboard.up("Shift");
  }
  await page.keyboard.press("KeyV");
  await expect.poll(async () => (await read(page, "state")).firstPerson).toBe(true);
  // A half-turn toward the curtain wall, with the horizon near mid-frame.
  await page.mouse.move(295, 400);
  await page.mouse.down();
  await page.mouse.move(923, 383, { steps: 12 });
  await page.mouse.up();
  await expect.poll(async () => Math.cos((await read(page, "state")).yaw)).toBeLessThan(-0.98);
  await expect.poll(async () => (await read(page, "state")).speed).toBeLessThan(0.01);
  // The train crosses the central gap at 4.5 simulated seconds. Isolate
  // the glass from the changing clock, avatar and all world controls.
  const seconds = async () => Number((await read(page, "ui")).texts["hud.clock"]?.match(/\d+/)?.[0]);
  await expect.poll(seconds).toBeGreaterThanOrEqual(4);
  const still = await read(page, "state");
  const clip = { x: 410, y: 300, width: 460, height: 140 };
  const before = await page.screenshot({ clip });
  const path = testInfo.outputPath("skyline-train.png");
  await page.screenshot({ path });
  await testInfo.attach("skyline-train", { path, contentType: "image/png" });
  await expect.poll(seconds).toBeGreaterThanOrEqual((await seconds()) + 2);
  const after = await page.screenshot({ clip });
  expect((await read(page, "state")).avatar).toEqual(still.avatar);
  expect((await read(page, "state")).yaw).toEqual(still.yaw);
  expect(after.equals(before)).toBe(false);
  expect(faults).toEqual([]);
});

test("the in-car floor selector rides directly to a nonadjacent stop", async ({ page }, testInfo) => {
  test.setTimeout(t(95_000));
  const faults = watchRenderer(page);
  await page.goto("/");
  await ready(page);

  // Route to a pin between the planter and the lift door and board the car on foot.
  await page.keyboard.press("KeyM");
  await expect.poll(() => node(page, "map.plan")).toBeDefined();
  const [x, y, width, height] = (await node(page, "map.plan"))!;
  await page.mouse.move(x + width * (6.35 + 16) / 32, y + height * (5.55 + 9) / 21.6);
  await page.waitForTimeout(t(140));
  await page.mouse.down();
  await page.waitForTimeout(t(140));
  await page.mouse.up();
  await expect.poll(async () => (await read(page, "state")).prompt).toContain("Call lift");
  const landing = async (name: string) => {
    const path = testInfo.outputPath(name + ".png");
    await page.screenshot({ path });
    await testInfo.attach(name, { path, contentType: "image/png" });
  };
  await expect.poll(async () => (await read(page, "state")).speed).toBeLessThan(0.01);
  expect((await read(page, "state")).liftPhase).toBe("closed");
  // The guided camera follows the final aisle east. Face north toward the
  // lift before taking the landing shots and boarding with camera-relative W.
  await page.keyboard.press("KeyR");
  await expect.poll(async () => (await read(page, "state")).yaw).toBe(0);
  await landing("lift-closed");
  await click(page, "hud.prompt.E");
  await expect.poll(async () => (await read(page, "state")).liftPhase).toBe("open");
  await landing("lift-open");
  expect(faults).toEqual([]);
  const frame = (await read(page, "state")).frame;
  await page.keyboard.press("KeyF");
  await expect.poll(async () => (await read(page, "state")).frame).toBeGreaterThan(frame + 2);
  expect(await node(page, "lift-panel")).toBeUndefined();

  await walkUntil(page, "KeyW", ({ avatar }) => avatar[1] < 3.70);
  const base = (await read(page, "state")).floorBase;
  await click(page, "hud.prompt.F");
  await expect.poll(() => node(page, "lift.stop.S2")).toBeDefined();
  const keys = Object.keys((await read(page, "ui")).nodes);
  expect(keys.filter((key) => key.startsWith("lift.stop.")).sort())
    .toEqual(FLOORS.map((code) => "lift.stop." + code).sort());
  await testInfo.attach("lift-selector", { body: await page.screenshot(), contentType: "image/png" });
  await click(page, "lift.stop.S2");
  await expect.poll(async () => {
    const live = await read(page, "state");
    return live.floor === 5 && live.liftTarget === 0 && live.liftPhase === "riding"
      && live.avatarY > base + 0.3;
  }).toBe(true);
  await expect(page).toHaveURL(/#\/floor\/0$/);
  await expect.poll(async () => (await read(page, "state")).liftPhase).toBe("open");
});

test("the physical Andon cord confirms a reason and displays a tenant refusal (controlled fixture)", async ({ page }, testInfo) => {
  test.setTimeout(t(95_000));
  const requests: { action: string; tenant: string | undefined; input: unknown }[] = [];
  const history: { kind: string; at: string; actor: string; reason: string | null }[] = [];
  const at = "2026-12-08T10:00:00Z";
  let engaged = false;
  let reason = "";
  let refuseRelease = true;
  // The actual dev sign-in supplies the manifest and active-tenant header. All cord invocations
  // are fulfilled here so the test cannot stop any real tenant's queue.
  await page.route(/\/api\/actions\/andon\.(state|history|engage|release)\/invocations$/, async (route) => {
    const request = route.request();
    const action = new URL(request.url()).pathname.split("/")[3];
    const { input } = request.postDataJSON();
    requests.push({ action, tenant: request.headers()["x-active-tenant"], input });
    if (action === "andon.release" && refuseRelease) {
      await route.fulfill({
        status: 403,
        contentType: "application/problem+json",
        body: JSON.stringify({
          status: 403,
          type: "person_required",
          title: "Forbidden",
          detail: "The controlled fixture requires a person to release the cord.",
          request_id: "fixture-release",
        }),
      });
      return;
    }
    if (action === "andon.engage" || action === "andon.release") {
      engaged = action === "andon.engage";
      if (engaged) reason = input.reason;
      history.push({ kind: engaged ? "andon.engaged" : "andon.released", at,
        actor: "Fixture operator", reason: engaged ? reason : null });
    }
    const output = action === "andon.history" ? { transitions: history } : {
      scope_kind: "tenant", scope_id: null, engaged, reason,
      version: history.length, engaged_at: history.length > 0 ? at : null,
    };
    await route.fulfill({ json: { output } });
  });

  await page.goto("/");
  await ready(page);
  await expect.poll(async () => (await read(page, "platform")).status).toBe("signed-out");
  await click(page, "platform.signin");
  await page.waitForFunction(() => {
    const game = (window as unknown as { __walkGame?: Game }).__walkGame;
    const platform = game?.platform();
    return platform?.status === "signed-in" && platform.manifestCount > 0;
  });
  await ready(page);
  const { tenant, authMode } = await read(page, "platform");
  expect(authMode).toBe("dev");
  expect(tenant?.id).toBeTruthy();

  await walkUntil(page, "KeyD", ({ avatar }) => avatar[0] > -0.5);
  await expect.poll(async () => (await read(page, "state")).prompt).toContain("Inspect the andon cord");
  await page.keyboard.press("KeyE");
  const text = async (name: string) => (await read(page, "ui")).texts[name];
  await expect.poll(() => text("andon.state")).toBe("Released");
  await expect.poll(() => text("andon.scope")).toContain(tenant!.slug);
  await click(page, "andon.review");
  await expect.poll(() => text("andon.outcome")).toContain("Enter a reason");
  await click(page, "andon.reason");
  await page.keyboard.type("Controlled fixture drill");
  await click(page, "andon.review");
  await expect.poll(() => text("andon.confirm.summary")).toContain("Controlled fixture drill");
  await click(page, "andon.cancel");
  await expect.poll(() => node(page, "andon-confirm")).toBeUndefined();
  expect(requests.some(({ action }) => action === "andon.engage")).toBe(false);
  await click(page, "andon.review");
  await click(page, "andon.confirm");
  await expect.poll(() => text("andon.state")).toContain("Engaged");
  await expect.poll(() => node(page, "andon.history")).toBeDefined();
  await click(page, "andon.review");
  await click(page, "andon.confirm");
  await expect.poll(() => text("andon.outcome")).toContain("person_required");
  await expect.poll(() => text("andon.state")).toContain("Controlled fixture drill");
  await testInfo.attach("andon-refusal", { body: await page.screenshot(), contentType: "image/png" });

  refuseRelease = false;
  await click(page, "andon.review");
  await click(page, "andon.confirm");
  await expect.poll(() => text("andon.state")).toBe("Released");
  const writes = requests.filter(({ action }) => action === "andon.engage" || action === "andon.release");
  expect(writes).toEqual([
    { action: "andon.engage", tenant: tenant!.id, input: { scope_kind: "tenant", reason: "Controlled fixture drill" } },
    { action: "andon.release", tenant: tenant!.id, input: { scope_kind: "tenant" } },
    { action: "andon.release", tenant: tenant!.id, input: { scope_kind: "tenant" } },
  ]);
  expect(requests.every(({ tenant: active }) => active === tenant!.id)).toBe(true);
});

test.describe("narrow touch play", () => {
  test.use({ hasTouch: true, viewport: { width: 390, height: 844 } });

  test("offline sign-in stays above the navigation row", async ({ page }, testInfo) => {
    await page.route("**/config.json", route => route.fulfill({ status: 503, body: "" }));
    await page.goto("/");
    await ready(page);
    await expect.poll(async () => (await read(page, "platform")).status).toBe("error");
    const [x, y, w, h] = (await node(page, "platform.signin"))!;
    const [, top] = (await node(page, "hud.settings"))!;
    const [floorX, , floorWidth] = (await node(page, "hud.floor"))!;
    expect(x).toBeGreaterThan(floorX + floorWidth);
    expect(x + w).toBeLessThanOrEqual(390);
    expect(h).toBeGreaterThanOrEqual(44);
    const [, activityTop, , activityHeight] = (await node(page, "hud.journal"))!;
    expect(y + h).toBeLessThanOrEqual(activityTop);
    expect(activityTop + activityHeight).toBeLessThanOrEqual(top);
    await page.screenshot({ path: testInfo.outputPath("mobile-hud.png") });
  });

  test("night lighting can be changed by touch without picking", async ({ page }, testInfo) => {
    await page.goto("/");
    await ready(page);
    for (const key of ["hud.settings", "hud.lighting"]) {
      await expect.poll(() => node(page, key)).toBeDefined();
      const [x, y, w, h] = (await node(page, key))!;
      await page.touchscreen.tap(x + w / 2, y + h / 2);
    }
    await expect.poll(async () => (await read(page, "state")).look.twilight).toBe(1);
    expect((await read(page, "state")).selected).toBeNull();
    await expect.poll(() => node(page, "hud.lighting")).toBeUndefined();
    await page.screenshot({ path: testInfo.outputPath("night-mobile.png") });
  });

  test("film orbit starts from Controls and a tap stops it without picking", async ({ page }) => {
    await page.goto("/");
    await ready(page);
    for (const key of ["hud.settings", "hud.orbit"]) {
      await expect.poll(() => node(page, key)).toBeDefined();
      const [x, y, w, h] = (await node(page, key))!;
      await page.touchscreen.tap(x + w / 2, y + h / 2);
    }
    await expect.poll(async () => (await read(page, "state")).yaw).toBeGreaterThan(0.2);
    await page.touchscreen.tap(195, 420);
    await expect.poll(() => node(page, "world.clean")).toBeUndefined();
    const held = await read(page, "state");
    await expect.poll(async () => (await read(page, "state")).frame).toBeGreaterThan(held.frame + 8);
    const after = await read(page, "state");
    expect(after.yaw).toBeCloseTo(held.yaw, 3);
    expect(after.avatar).toEqual(held.avatar);
    expect(after.selected).toBeNull();
  });

  test("film pinch holds zoom without picking and releases both fingers", async ({ page }, testInfo) => {
    await page.goto("/");
    await ready(page);
    const cdp = await page.context().newCDPSession(page);
    const state = () => read(page, "state");
    const start = await state();
    const pair = (radius: number) => [
      { x: 195 - radius, y: 430, id: 1 }, { x: 195 + radius, y: 430, id: 2 },
    ];
    await page.keyboard.press("KeyB");
    await expect.poll(() => node(page, "world.clean")).toBeDefined();
    for (const type of ["touchCancel", "touchEnd"] as const) {
      await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: pair(55) });
      await cdp.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: pair(125) });
      await expect.poll(async () => (await state()).verticalFov).toBeLessThan(28);
      await cdp.send("Input.dispatchTouchEvent", { type, touchPoints: [] });
      const held = await state();
      await expect.poll(async () => (await state()).yaw).toBeGreaterThan(held.yaw + 0.1);
      expect((await state()).verticalFov).toBeLessThan(28);
      expect(await node(page, "world.clean")).toBeDefined();
      if (type === "touchCancel") {
        await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: pair(125) });
        await cdp.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: pair(50) });
        await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
        await expect.poll(async () => (await state()).verticalFov).toBeGreaterThan(38);
      }
    }
    await page.screenshot({ path: testInfo.outputPath("film-pinch.png") });
    await page.touchscreen.tap(195, 420);
    await expect.poll(() => node(page, "world.clean")).toBeUndefined();
    await expect.poll(async () => (await state()).verticalFov).toBeCloseTo(55, 1);
    expect((await state()).avatar).toEqual(start.avatar);
    expect((await state()).selected).toBeNull();
  });

  test("clean view on touch ignores hidden pads and restores with one tap", async ({ page }, testInfo) => {
    await page.goto("/");
    await ready(page);
    const tap = async (key: string) => {
      await expect.poll(() => node(page, key)).toBeDefined();
      const [x,y,w,h] = (await node(page, key))!;
      await page.touchscreen.tap(x+w/2, y+h/2);
    };
    const [x,y,w,h] = (await node(page, "hud.touch.stick"))!;
    await tap("hud.settings");
    await tap("hud.clean");
    await expect.poll(() => node(page, "world.clean")).toBeDefined();
    const before = await read(page, "state");
    const cdp = await page.context().newCDPSession(page);
    const point = {x:x+w/2, y:y+h/2};
    await cdp.send("Input.dispatchTouchEvent", {type:"touchStart", touchPoints:[point]});
    await cdp.send("Input.dispatchTouchEvent", {type:"touchMove", touchPoints:[{...point, x:point.x-85}]});
    await expect.poll(async () => (await read(page, "state")).yaw).toBeGreaterThan(before.yaw+0.25);
    await cdp.send("Input.dispatchTouchEvent", {type:"touchEnd",touchPoints:[]});
    await page.waitForTimeout(350);
    expect(await node(page, "world.clean")).toBeDefined();
    await page.screenshot({path:testInfo.outputPath("clean-mobile.png")});
    await page.touchscreen.tap(195,420);
    await expect.poll(() => node(page, "world.clean")).toBeUndefined();
    expect((await read(page,"state")).avatar).toEqual(before.avatar);
    expect((await read(page,"state")).selected).toBeNull();
    await tap("hud.settings");
    await expect.poll(() => node(page,"controls.close")).toBeDefined();
  });

  test("inspection lens drags without picking and releases on cancellation or blur", async ({ page }, testInfo) => {
    await page.goto("/");
    await ready(page);
    const state = () => read(page, "state");
    const cdp = await page.context().newCDPSession(page);
    const [x, y, w, h] = (await node(page, "hud.touch.lens"))!;
    const point = { x: x + w / 2, y: y + h / 2 };
    const fov = () => expect.poll(async () => (await state()).verticalFov);
    const start = await state();
    for (const end of ["touchCancel", "blur", "touchEnd"] as const) {
      await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [point] });
      await fov().toBeLessThan(25);
      const before = await state();
      await cdp.send("Input.dispatchTouchEvent", {
        type: "touchMove", touchPoints: [{ ...point, x: point.x - 80 }],
      });
      await expect.poll(async () => (await state()).yaw).toBeGreaterThan(before.yaw + 0.13);
      if (end === "blur") {
        await page.screenshot({ path: testInfo.outputPath("lens-mobile.png") });
        await page.evaluate(() => window.dispatchEvent(new Event("blur")));
        await fov().toBeCloseTo(55, 1);
      }
      await cdp.send("Input.dispatchTouchEvent", {
        type: end === "blur" ? "touchEnd" : end, touchPoints: [],
      });
      await fov().toBeCloseTo(55, 1);
      expect((await state()).selected).toEqual(start.selected);
      expect((await state()).avatar).toEqual(start.avatar);
    }
  });

  test("one thumb steers from a slow step to a jog and recenters", async ({ page }, testInfo) => {
    await page.goto("/");
    await ready(page);
    const cdp = await page.context().newCDPSession(page);
    const [x, y, w, h] = (await node(page, "hud.touch.stick"))!;
    const point = (dx: number, dy: number) => ({ x: x + w / 2 + dx, y: y + h / 2 + dy });
    const move = (dx: number, dy: number) => cdp.send("Input.dispatchTouchEvent", {
      type: "touchMove", touchPoints: [point(dx, dy)],
    });
    const state = () => read(page, "state");
    const speed = () => expect.poll(async () => (await state()).speed, { intervals: [50, 80, 100] });
    await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [point(0, 0)] });
    await move(-16, 0);
    await speed().toBeCloseTo(0.56, 1);
    const start = await state();
    await move(-30, 20);
    await speed().toBeCloseTo(1.62, 1);
    const diagonal = await state();
    expect(diagonal.avatar[0]).toBeLessThan(start.avatar[0]);
    expect(diagonal.avatar[1]).toBeGreaterThan(start.avatar[1]);
    await move(-75, 0);
    await speed().toBeGreaterThan(2.9);
    await expect.poll(async () => (await state()).verticalFov).toBeGreaterThan(57);
    const path = testInfo.outputPath("jog.png");
    await page.screenshot({ path });
    await testInfo.attach("jog", { path, contentType: "image/png" });
    await move(2, 1);
    await speed().toBeLessThan(0.01);
    await move(65, 0);
    await speed().toBeGreaterThan(2.9);
    await cdp.send("Input.dispatchTouchEvent", { type: "touchCancel", touchPoints: [] });
    await speed().toBeLessThan(0.01);
    await expect.poll(async () => (await state()).verticalFov).toBeCloseTo(55, 1);
    const [left, top, width, height] = (await node(page, "hud.thumb"))!;
    expect(Math.abs(left + width / 2 - point(0, 0).x)).toBeLessThan(2);
    expect(Math.abs(top + height / 2 - point(0, 0).y)).toBeLessThan(2);
  });

  test("@verify=GEMBA-TOUCH.1 walk and look independently, cancel, then tap and use desktop input", async ({ page }, testInfo) => {
    await page.goto("/");
    await ready(page);
    const state = () => read(page, "state");
    const centre = async (name: string) => {
      const [x, y, w, h] = (await node(page, name))!;
      if (name.startsWith("hud.touch.")) {
        expect(Math.min(w, h)).toBeGreaterThanOrEqual(44);
      }
      return { x: x + w / 2, y: y + h / 2 };
    };
    const cdp = await page.context().newCDPSession(page);
    type Point = { x: number; y: number; id: number };
    const touch = (type: "touchStart" | "touchMove" | "touchEnd" | "touchCancel", ...touchPoints: Point[]) =>
      cdp.send("Input.dispatchTouchEvent", { type, touchPoints });
    const still = async () => {
      const before = await state();
      await expect.poll(async () => (await state()).frame).toBeGreaterThan(before.frame + 5);
      const after = await state();
      expect(after.avatar).toEqual(before.avatar);
      expect(after.yaw).toEqual(before.yaw);
    };
    const stick = await centre("hud.touch.stick");
    const up = { ...stick, y: stick.y - 36, id: 1 };
    const look = { x: 110, y: 380, id: 2 };
    const start = await state();
    await touch("touchStart", up);
    await expect.poll(async () => (await state()).avatar[1]).toBeLessThan(start.avatar[1] - 0.1);
    await touch("touchStart", up, look);
    await touch("touchMove", up, { ...look, x: 175 });
    await expect.poll(async () => (await state()).yaw).toBeLessThan(start.yaw - 0.2);
    const path = testInfo.outputPath("walking.png");
    await page.screenshot({ path });
    await testInfo.attach("walking", { path, contentType: "image/png" });
    await touch("touchEnd", look);
    const walking = await state();
    await expect.poll(async () => (await state()).avatar).not.toEqual(walking.avatar);
    await touch("touchCancel");
    await page.waitForTimeout(t(250));
    await still();

    const back = { ...stick, y: stick.y + 36, id: 3 };
    for (const event of ["blur", "pagehide"]) {
      const stopped = await state();
      await touch("touchStart", back);
      await expect.poll(async () => (await state()).avatar).not.toEqual(stopped.avatar);
      await page.evaluate((name) => {
        if (name === "blur") {
          window.dispatchEvent(new Event("blur"));
        } else {
          // A non-persisted pagehide permanently unloads the game.
          window.dispatchEvent(new PageTransitionEvent("pagehide", { persisted: true }));
          window.dispatchEvent(new PageTransitionEvent("pageshow", { persisted: true }));
        }
      }, event);
      await page.waitForTimeout(t(250));
      await still();
      await touch("touchEnd");
    }

    // Release movement first this time. The remaining finger still owns look.
    const left = { ...stick, x: stick.x - 36, id: 5 };
    const turn = { ...look, id: 6 };
    await touch("touchStart", left);
    await touch("touchStart", left, turn);
    await touch("touchEnd", left);
    await page.waitForTimeout(t(250));
    const stationary = await state();
    await touch("touchMove", { ...turn, x: 185 });
    await expect.poll(async () => (await state()).yaw).toBeLessThan(stationary.yaw - 0.2);
    expect((await state()).avatar).toEqual(stationary.avatar);
    await touch("touchEnd");

    const map = await centre("hud.map");
    // Even when the drag ends over its original target, it must not click.
    const drag = { ...map, id: 7 };
    await touch("touchStart", drag);
    await page.waitForTimeout(t(140));
    await touch("touchMove", { ...drag, x: map.x + 25 });
    await touch("touchEnd");
    const released = await state();
    await expect.poll(async () => (await state()).frame).toBeGreaterThan(released.frame + 4);
    expect(await node(page, "map.plan")).toBeUndefined();
    await page.touchscreen.tap(map.x, map.y);
    await expect.poll(() => node(page, "map.plan")).toBeDefined();
    await page.keyboard.press("Escape");
    await expect.poll(() => node(page, "map.plan")).toBeUndefined();
    const before = await state();
    await walkUntil(page, "KeyS", ({ avatar }) => avatar[1] > before.avatar[1] + 0.1);
    await page.mouse.move(110, 380);
    await page.mouse.down();
    await page.mouse.move(215, 380, { steps: 6 });
    await page.mouse.up();
    await expect.poll(async () => (await state()).yaw).not.toEqual(before.yaw);
  });

  test("@verify=GEMBA-TOUCH.2 hold directions to reach the Andon cord and tap Use", async ({ page }, testInfo) => {
    await page.goto("/");
    await ready(page);
    const cdp = await page.context().newCDPSession(page);
    const holdUntil = async (direction: "right" | "down", reached: (state: Walk) => boolean) => {
      const [x, y, w, h] = (await node(page, "hud.touch.stick"))!;
      await cdp.send("Input.dispatchTouchEvent", {
        type: "touchStart",
        touchPoints: [{
          x: x + w / 2 + (direction === "right" ? 36 : 0),
          y: y + h / 2 + (direction === "down" ? 36 : 0),
        }],
      });
      try {
        await expect.poll(async () => reached(await read(page, "state")), {
          intervals: [30, 40, 50], timeout: t(12_000),
        }).toBe(true);
      } finally {
        await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
      }
    };
    await holdUntil("down", ({ avatar }) => avatar[1] > 5.2);
    await holdUntil("right", ({ avatar }) => avatar[0] > -1.2);
    await expect.poll(async () => (await read(page, "state")).prompt).toContain("Inspect the andon cord");
    await testInfo.attach("touch-prompt", { body: await page.screenshot(), contentType: "image/png" });
    const [x, y, w, h] = (await node(page, "hud.touch.use"))!;
    await cdp.send("Input.dispatchTouchEvent", {
      type: "touchStart", touchPoints: [{ x: x + w / 2, y: y + h / 2 }],
    });
    await cdp.send("Input.dispatchTouchEvent", { type: "touchCancel", touchPoints: [] });
    const frame = (await read(page, "state")).frame;
    await expect.poll(async () => (await read(page, "state")).frame).toBeGreaterThan(frame + 4);
    expect(await node(page, "andon.close")).toBeUndefined();
    await page.touchscreen.tap(x + w / 2, y + h / 2);
    await expect.poll(() => node(page, "andon.close")).toBeDefined();
    await testInfo.attach("touch-andon", { body: await page.screenshot(), contentType: "image/png" });
  });
});
