import { expect, test, type Page } from "@playwright/test";

// P1.3 (issue #1283): the world moves, picks and changes floor.
//   Given the nine-floor scene
//   When the player moves, picks a room and changes floor
//   Then the camera follows, the room opens its sheet, only the active floor is drawn,
//        and the previous floor is freed.
//
// The suite drives the real wasm app through its canvas and its read-only status surface
// (`window.__walkGame`), never through a test-only backdoor: the desk is clicked at the
// viewport position the app itself computes for it, so the click goes through mesh picking.

type GameState = {
  floor: number;
  floorCode: string;
  floorTitle: string;
  floorName: string;
  levels: number;
  roomsOnFloor: number;
  loadedLevels: number[];
  avatar: [number, number];
  camera: [number, number, number];
  selected: string | null;
  sheetOpen: boolean;
  frame: number;
};

declare global {
  interface Window {
    __walkGame: {
      state: () => GameState;
      roomScreen: (id: string) => { x: number; y: number } | null;
      inventory: () => { stations: Array<{ room: string; kind: string }> };
    };
  }
}

async function waitForFrame(page: Page, minimum = 10): Promise<void> {
  await page.waitForFunction(
    (minimum) => window.__walkGame !== undefined && window.__walkGame.state().frame > minimum,
    minimum,
  );
}

async function snapshot(page: Page): Promise<GameState> {
  return page.evaluate(() => window.__walkGame.state());
}

test("the nine-floor world mounts on the operations floor", async ({ page }) => {
  const errors: string[] = [];
  page.on("console", (message) => {
    if (message.type() === "error") errors.push(message.text());
  });
  page.on("pageerror", (error) => errors.push(String(error)));

  await page.goto("/");
  await waitForFrame(page);

  const state = await snapshot(page);
  expect(state.levels).toBe(9);
  expect(state.floor).toBe(5);
  expect(state.floorCode).toBe("O1");
  expect(state.floorTitle).toBe("Operations floor 1");
  expect(state.loadedLevels).toEqual([5]);
  expect(state.roomsOnFloor).toBe(16);
  expect(state.sheetOpen).toBe(false);
  expect(errors).toEqual([]);
});

test("the avatar moves, a desk opens its sheet, and the floor changes", async ({ page }, testInfo) => {
  await page.goto("/");
  await waitForFrame(page);

  // Give the canvas focus the way a player would: click the empty aisle floor first.
  const canvas = await page.locator("#walk-game-canvas").boundingBox();
  expect(canvas).not.toBeNull();
  await page.mouse.click(canvas!.x + 100, canvas!.y + canvas!.height - 60);
  await page.keyboard.press("Escape");

  const before = await snapshot(page);
  await page.keyboard.down("KeyW");
  await page.waitForTimeout(600);
  await page.keyboard.up("KeyW");
  await page.waitForTimeout(200);

  const moved = await snapshot(page);
  const travelled = Math.hypot(
    moved.avatar[0] - before.avatar[0],
    moved.avatar[1] - before.avatar[1],
  );
  expect(travelled).toBeGreaterThan(0.3);

  // The camera follows: it moved with the avatar (not just stayed on a boom), and its planar
  // distance from the avatar is still the boom's.
  const cameraMoved = Math.hypot(
    moved.camera[0] - before.camera[0],
    moved.camera[2] - before.camera[2],
  );
  expect(cameraMoved).toBeGreaterThan(0.5);
  const boom = Math.hypot(moved.camera[0] - moved.avatar[0], moved.camera[2] - moved.avatar[1]);
  expect(boom).toBeGreaterThan(2.5);
  expect(boom).toBeLessThan(15.5);

  // Pick a desk at the viewport point the app computes for it. The room is chosen from the
  // live inventory and must be clear of the shell's own overlays (the platform panel sits over
  // the top-left), so the click reaches the world, not a UI node. A pointer click must span
  // frames: Bevy computes the hover map between events, so a move+down+up in one frame
  // (Playwright's instant `mouse.click`) never registers a click on the desk.
  const stations = await page.evaluate(() => window.__walkGame.inventory().stations);
  const wanted = { x: canvas!.width * 0.62, y: canvas!.height * 0.62 };
  let room: string | null = null;
  let point: { x: number; y: number } | null = null;
  let score = Number.POSITIVE_INFINITY;
  for (const station of stations) {
    if (station.kind !== "desk") continue;
    const candidate = await page.evaluate(
      (id) => window.__walkGame.roomScreen(id),
      station.room,
    );
    if (!candidate) continue;
    if (candidate.x < 430 || candidate.x > canvas!.width - 60) continue;
    if (candidate.y < 140 || candidate.y > canvas!.height - 40) continue;
    const distance = Math.hypot(candidate.x - wanted.x, candidate.y - wanted.y);
    if (distance < score) {
      score = distance;
      room = station.room;
      point = candidate;
    }
  }
  expect(room).not.toBeNull();
  expect(point).not.toBeNull();
  await page.mouse.move(canvas!.x + point!.x, canvas!.y + point!.y);
  await page.waitForTimeout(100);
  await page.mouse.down();
  await page.waitForTimeout(100);
  await page.mouse.up();
  await page.waitForFunction(() => window.__walkGame.state().selected !== null);

  const picked = await snapshot(page);
  expect(picked.selected).toBe(room);
  expect(picked.sheetOpen).toBe(true);
  await page.screenshot({ path: testInfo.outputPath("world-after-pick.png") });

  // PageDown travels one storey down: the sheet closes and only the new floor is loaded.
  await page.keyboard.press("PageDown");
  await page.waitForFunction(() => window.__walkGame.state().floor === 6);

  const changed = await snapshot(page);
  expect(changed.floorCode).toBe("B1");
  expect(changed.roomsOnFloor).toBe(4);
  expect(changed.loadedLevels).toEqual([6]);
  expect(changed.selected).toBeNull();
  expect(changed.sheetOpen).toBe(false);

  // Back up: one floor root again, and it is the original floor.
  await page.keyboard.press("PageUp");
  await page.waitForFunction(() => window.__walkGame.state().floor === 5);

  const back = await snapshot(page);
  expect(back.loadedLevels).toEqual([5]);
  expect(back.roomsOnFloor).toBe(16);
});
