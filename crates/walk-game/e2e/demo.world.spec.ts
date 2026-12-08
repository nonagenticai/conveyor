import { expect, test, type Page } from "@playwright/test";

type WalkState = {
  avatar: [number, number];
  avatarY: number;
  speed: number;
  floor: number;
  floorBase: number;
  loadedLevels: number[];
  onStairs: boolean;
  liftPhase: string;
  liftTarget: number;
  firstPerson: boolean;
  prompt: string;
  dialogue: string;
  selected: string | null;
  sheetOpen: boolean;
  frame: number;
  look: { gltf: boolean; graph: boolean; targets: number; wired: number };
};
type Person = { name: string; room: string; x: number; z: number; radius: number };
type Game = {
  state: () => WalkState;
  inventory: () => { people: Person[] };
  ui: () => { nodes: Record<string, [number, number, number, number]> };
};

function state(page: Page) {
  return page.evaluate(() => (window as unknown as { __walkGame: Game }).__walkGame.state());
}

async function openGame(page: Page) {
  await page.goto("/");
  await expect.poll(async () => {
    try {
      const current = await state(page);
      return current.frame > 10 && current.look.gltf && current.look.graph
        && current.look.targets > 0 && current.look.targets === current.look.wired;
    } catch {
      return false;
    }
  }, { timeout: 35_000 }).toBe(true);
  const canvas = page.locator("#walk-game-canvas");
  await canvas.click({ position: { x: 90, y: 460 } });
  await page.keyboard.press("Escape");
}

async function walkUntil(page: Page, key: string, reached: (state: WalkState) => boolean, timeout = 9_000) {
  await page.keyboard.down(key);
  try {
    await expect.poll(async () => reached(await state(page)), {
      intervals: [35, 40, 50],
      timeout,
    }).toBe(true);
  } finally {
    await page.keyboard.up(key);
  }
}

// @verify=BEVY-TICK.3 Both signed-out scenarios below exercise the packaged controller.
// @verify=WALK-STAIR-ADAPTER.2
test("@verify=WALK-DEMO.2 the published game walks down the stairwell and physically rides the lift back", async ({ page }, testInfo) => {
  test.setTimeout(85_000);
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  await openGame(page);
  const start = await state(page);
  expect(start.floor).toBe(5);
  await page.screenshot({ path: testInfo.outputPath("lobby.png") });

  // Use the aisle between the stair entrance and the row of glazing columns.
  await walkUntil(page, "KeyS", ({ avatar }) => avatar[1] > 7.72);
  await walkUntil(page, "KeyD", ({ avatar }) => avatar[0] > 10.25, 20_000);
  await walkUntil(page, "KeyW", current => current.onStairs && current.avatarY < start.floorBase - 0.9);
  const onStairs = await state(page);
  expect(onStairs.floor).toBe(5);
  expect(onStairs.loadedLevels).toContain(6);
  expect(onStairs.avatarY).toBeGreaterThan(start.floorBase - 3.6);
  await page.screenshot({ path: testInfo.outputPath("stairs.png") });
  await walkUntil(page, "KeyS", current => current.onStairs && current.avatarY > onStairs.avatarY + 0.45);
  await walkUntil(page, "KeyW", current => current.floor === 6 && current.avatar[1] < 1.29, 15_000);
  await expect(page).toHaveURL(/#\/floor\/6$/);

  // Circle the shaft on the window side, leaving space for the rails and planters.
  await walkUntil(page, "KeyD", ({ avatar }) => avatar[0] > 14.15);
  await walkUntil(page, "KeyS", ({ avatar }) => avatar[1] > 7.72);
  await walkUntil(page, "KeyA", ({ avatar }) => avatar[0] < 6.58);
  await walkUntil(page, "KeyW", ({ avatar }) => avatar[1] < 5.55);
  await expect.poll(async () => (await state(page)).prompt).toContain("Call lift");
  // Pressing into the closed leaf stops the body before its centre reaches the door plane.
  const approach = await state(page);
  await walkUntil(page, "KeyW", current => current.speed < 0.06
    && current.avatar[1] < approach.avatar[1] - 0.15);
  expect((await state(page)).avatar[1]).toBeCloseTo(5.01, 2);
  await page.keyboard.press("KeyE");
  await expect.poll(async () => (await state(page)).liftPhase, { timeout: 6_000 }).toBe("open");
  await walkUntil(page, "KeyW", ({ avatar }) => avatar[1] < 3.77);
  await page.keyboard.press("PageUp");
  await expect.poll(async () => (await state(page)).liftTarget).toBe(5);
  const board = await state(page);
  await page.keyboard.press("KeyE");
  await expect.poll(async () => {
    const current = await state(page);
    return current.liftPhase === "riding" && current.avatarY > board.floorBase + 0.3;
  }).toBe(true);
  await expect.poll(async () => (await state(page)).floor).toBe(5);
  await expect.poll(async () => (await state(page)).liftPhase).toBe("open");
  await page.screenshot({ path: testInfo.outputPath("lift.png") });
  await walkUntil(page, "KeyS", ({ avatar }) => avatar[1] > 5.20);
  expect((await state(page)).floor).toBe(5);
  await expect(page).toHaveURL(/#\/floor\/5$/);
  expect(errors).toEqual([]);
});

test("@verify=WALK-DEMO.1 a colleague stops the avatar, opens their workstation and supports both camera views", async ({ page }, testInfo) => {
  test.setTimeout(55_000);
  const apiRequests: string[] = [];
  page.on("request", request => {
    const path = new URL(request.url()).pathname;
    if (path === "/api" || path.startsWith("/api/")) apiRequests.push(path);
  });
  await openGame(page);
  await page.keyboard.press("KeyV");
  await expect.poll(async () => (await state(page)).firstPerson).toBe(true);
  await page.keyboard.press("KeyV");
  await expect.poll(async () => (await state(page)).firstPerson).toBe(false);

  const person = await page.evaluate(() => {
    const { people } = (window as unknown as { __walkGame: Game }).__walkGame.inventory();
    return people.filter(person => person.z < 4.2 && person.x < 1.0)
      .sort((a, b) => b.z - a.z || Math.abs(a.x + 3) - Math.abs(b.x + 3))[0];
  });
  expect(person).toBeDefined();
  await walkUntil(page, person.x < -3 ? "KeyA" : "KeyD", ({ avatar }) =>
    Math.abs(avatar[0] - person.x) < 0.23);
  await walkUntil(page, "KeyW", ({ prompt }) => prompt.includes("Talk to"));
  const approach = await state(page);
  await page.keyboard.down("KeyW");
  try {
    await expect.poll(async () => {
      const { avatar, speed } = await state(page);
      return speed < 0.06
        && approach.avatar[1] - avatar[1] > 0.2
        && Math.hypot(person.x - avatar[0], person.z - avatar[1]) < 0.68;
    }).toBe(true);
    const stopped = await state(page);
    expect(Math.hypot(person.x - stopped.avatar[0], person.z - stopped.avatar[1]))
      .toBeGreaterThanOrEqual(person.radius + 0.30);
  } finally {
    await page.keyboard.up("KeyW");
  }
  await page.keyboard.press("KeyE");
  await expect.poll(async () => (await state(page)).dialogue).toContain("workstation");
  await page.screenshot({ path: testInfo.outputPath("conversation.png") });
  await page.keyboard.press("KeyE");
  await expect.poll(async () => (await state(page)).sheetOpen).toBe(true);
  expect((await state(page)).selected).toBe(person.room);
  const workstation = () => page.evaluate(() =>
    (window as unknown as { __walkGame: Game }).__walkGame.ui().nodes["world.workstation"]);
  await expect.poll(workstation).toBeDefined();
  const [x, y, width, height] = await workstation();
  const canvas = (await page.locator("#walk-game-canvas").boundingBox())!;
  await page.mouse.move(canvas.x + x + width / 2, canvas.y + y + height / 2);
  await page.waitForTimeout(140);
  await page.mouse.down();
  await page.waitForTimeout(140);
  await page.mouse.up();
  await expect(page).toHaveURL(/#\/floor\/5\/dest\//);
  await page.screenshot({ path: testInfo.outputPath("workstation.png") });
  await page.keyboard.press("Escape");
  await expect(page).not.toHaveURL(/\/dest\//);
  const closedAt = (await state(page)).avatar[1];
  await walkUntil(page, "KeyS", ({ avatar }) => avatar[1] > closedAt + 0.25);
  expect(apiRequests).toEqual([]);
});
