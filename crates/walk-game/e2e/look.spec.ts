import { expect, test, type Page } from "@playwright/test";

// Issue #1379: the game's collision and its cinematic look, driven through the real app.
//
//   P1.1 a station stops the avatar          P2.2 the look surface reports what was built
//   P1.2 a wall slides instead of sticking   P2.1 the camera stays inside the room
//   P1.3 a floor change rebuilds the solids
//
// The suite uses only the read-only status surface (`window.__walkGame`) and real keyboard
// input; the station positions come from the inventory the renderer publishes, so the tests
// walk into the geometry that was actually spawned.

type Station = { room: string; kind: string; x: number; z: number };
type Inventory = { floor: number; stations: Station[]; figures: number };
type Box = [number, number, number, number];
type Look = {
  textured: number;
  images: number;
  lights: number;
  shadowLights: number;
  bloom: boolean;
  environment: boolean;
  normalMapped: number;
  exposure: number | null;
  tonemapping: string;
  colliders: number;
  character: boolean;
  walking: boolean;
  graph: boolean;
  players: number;
  targets: number;
  wired: number;
  elapsed: number;
  gltf: boolean;
  clip: boolean;
  skySource: string;
  backdrop: string;
  assetTextures: number;
  fonts: number;
  palms: number;
  palmModel: boolean;
  palmsDressed: number;
  palmPosition: [number, number, number];
  neon: boolean;
  fog: boolean;
  vignette: boolean;
  chromaticAberration: boolean;
  lensDistortion: boolean;
};
type GameState = {
  floor: number;
  floorBase: number;
  avatar: [number, number];
  camera: [number, number, number];
  yaw: number;
  look: Look;
  frame: number;
};

declare global {
  interface Window {
    __walkGame: {
      state: () => GameState;
      inventory: () => Inventory;
      collision: () => Box[];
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

async function inventory(page: Page): Promise<Inventory> {
  return page.evaluate(() => window.__walkGame.inventory());
}

function normalize(angle: number): number {
  let value = angle;
  while (value > Math.PI) value -= Math.PI * 2;
  while (value < -Math.PI) value += Math.PI * 2;
  return value;
}

/// Turns the boom until WASD's forward points along `direction`, using the arrow keys and
/// reading the published yaw back — a closed loop, not a timed guess.
async function face(page: Page, direction: [number, number]): Promise<void> {
  const target = Math.atan2(-direction[0], -direction[1]);
  for (let attempt = 0; attempt < 60; attempt += 1) {
    const yaw = (await snapshot(page)).yaw;
    const delta = normalize(target - yaw);
    if (Math.abs(delta) < 0.045) {
      return;
    }
    const key = delta > 0 ? "ArrowLeft" : "ArrowRight";
    const milliseconds = Math.min(320, Math.max(40, (Math.abs(delta) / 1.8) * 1000 * 0.8));
    await page.keyboard.down(key);
    await page.waitForTimeout(milliseconds);
    await page.keyboard.up(key);
    await page.waitForTimeout(40);
  }
  throw new Error("could not face the target direction");
}

function distanceToStationAvatar(state: GameState, station: Station): number {
  return Math.hypot(state.avatar[0] - station.x, state.avatar[1] - station.z);
}

/// The gap between a point and a box's face (0 inside it).
function boxDistance(x: number, z: number, box: Box): number {
  const clampedX = Math.max(box[0], Math.min(x, box[2]));
  const clampedZ = Math.max(box[1], Math.min(z, box[3]));
  return Math.hypot(x - clampedX, z - clampedZ);
}

/// Whether the avatar's circle overlaps a box when the circle is `margin` wide.
function overlaps(x: number, z: number, box: Box, margin: number): boolean {
  return x > box[0] - margin && x < box[2] + margin && z > box[1] - margin && z < box[3] + margin;
}

/// Walks forward while sampling the published state; the key is always released.
async function sampleWalk(page: Page, milliseconds: number): Promise<GameState[]> {
  const samples: GameState[] = [];
  const started = Date.now();
  await page.keyboard.down("KeyW");
  while (Date.now() - started < milliseconds) {
    await page.waitForTimeout(120);
    samples.push(await snapshot(page));
  }
  await page.keyboard.up("KeyW");
  await page.waitForTimeout(150);
  return samples;
}

/// Gives the canvas the focus a player would give it before driving keys.
async function focusCanvas(page: Page): Promise<void> {
  const canvas = await page.locator("#walk-game-canvas").boundingBox();
  expect(canvas).not.toBeNull();
  await page.mouse.click(canvas!.x + 100, canvas!.y + canvas!.height - 60);
  await page.keyboard.press("Escape");
}

/// LOOK-2 (#1407): the parts this unit adds, each asserted on the published surface.
///
/// `@verify=LOOK.1.1` / `1.2` — the character animates, and stops when it stops.
/// `@verify=LOOK.2.1` — the sky's environment light, the shadowed sun, bloom and the curve.
/// `@verify=LOOK.3.1` — every lit surface reports an albedo and a normal map.
/// `@verify=LOOK.4.1` — the camera sits at eye level, 3–4 m behind the avatar.

test("@verify=LOOK.1.1 every animated target is driven by a player with a graph", async ({
  page,
}) => {
  const expectedModels = [
    "/assets/models/demo-maya.glb",
    "/assets/models/demo-monitor.glb",
    "/assets/models/demo-sam.glb",
  ];
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("Network.setCacheDisabled", { cacheDisabled: true });
  const modelRequests: string[] = [];
  page.on("request", (request) => {
    const path = new URL(request.url()).pathname;
    if (/\/assets\/models\/demo-[^/]+\.glb$/.test(path)) {
      modelRequests.push(`${request.method()} ${path}`);
    }
  });
  const modelResponses = expectedModels.map((path) => page.waitForResponse(
    (response) => new URL(response.url()).pathname === path,
  ));
  const [, ...responses] = await Promise.all([page.goto("/"), ...modelResponses]);
  for (const response of responses) {
    expect(response.status()).toBe(200);
    expect(await response.finished()).toBeNull();
  }
  await page.waitForFunction(() => {
    const game = window.__walkGame;
    const { frame, look } = game.state();
    return frame > 10 && look.players === game.inventory().figures + 1
      && look.targets > 0 && look.targets === look.wired;
  });

  const state = await snapshot(page);
  expect(state.look.gltf).toBe(true);
  expect(state.look.clip).toBe(true);
  expect(state.look.graph).toBe(true);
  // The defect this unit fixed: the glTF's players had no AnimationGraphHandle, so every target
  // was silently skipped and the whole floor stood in the bind pose. Wired === targets is the
  // invariant; `players` proves there is one per animated root.
  expect(state.look.players).toBeGreaterThan(1);
  expect(state.look.targets).toBeGreaterThan(0);
  expect(state.look.wired).toBe(state.look.targets);

  // And the players actually tick.
  const before = state.look.elapsed;
  await page.waitForTimeout(500);
  expect((await snapshot(page)).look.elapsed).toBeGreaterThan(before);
  expect(modelRequests.sort()).toEqual(expectedModels.map((path) => `GET ${path}`));
});

test("@verify=LOOK.1.2 walking engages the avatar and stopping ends it", async ({ page }) => {
  await page.goto("/");
  await waitForFrame(page);
  await focusCanvas(page);

  await page.keyboard.down("KeyW");
  await page.waitForTimeout(600);
  const walking = await snapshot(page);
  expect(walking.look.walking).toBe(true);

  await page.keyboard.up("KeyW");
  await page.waitForTimeout(400);
  const stopped = await snapshot(page);
  expect(stopped.look.walking).toBe(false);
  // The avatar is genuinely still, not merely flagged as such.
  await page.waitForTimeout(400);
  const later = await snapshot(page);
  expect(Math.hypot(later.avatar[0] - stopped.avatar[0], later.avatar[1] - stopped.avatar[1]))
    .toBeLessThan(0.02);
});

test("@verify=LOOK.2.1 the sky, the sun and the filmic curve are all up", async ({ page }) => {
  await page.goto("/");
  await waitForFrame(page);

  const look = (await snapshot(page)).look;
  expect(look.environment).toBe(true);
  expect(look.shadowLights).toBeGreaterThanOrEqual(1);
  expect(look.bloom).toBe(true);
  expect(look.tonemapping).toBe("aces_fitted");
  // The exposure is pinned by name, not left implicit: `Exposure::default()` is EV100 9.7, and
  // an "obvious" 0.0 is 830× brighter and washes the frame out.
  expect(look.exposure).toBeCloseTo(9.7, 1);
});

test("@verify=LOOK.3.1 the lit surfaces carry a normal map", async ({ page }) => {
  await page.goto("/");
  await waitForFrame(page);

  const look = (await snapshot(page)).look;
  // Albedo, metal-roughness and normal maps are separate generated images.
  expect(look.images).toBeGreaterThanOrEqual(12);
  // Floors, walls, columns, timber, metal, fabric, the carpets and the clothing.
  expect(look.normalMapped).toBeGreaterThanOrEqual(15);
  expect(look.textured).toBeGreaterThanOrEqual(15);
});

test("@verify=LOOK.4.1 the camera is at eye level, a short step behind", async ({ page }) => {
  await page.goto("/");
  await waitForFrame(page);

  const state = await snapshot(page);
  const height = state.camera[1] - state.floorBase;
  const behind = Math.hypot(state.camera[0] - state.avatar[0], state.camera[2] - state.avatar[1]);
  // Eye level: a person's, not a floor overview's.
  expect(height).toBeGreaterThan(1.4);
  expect(height).toBeLessThan(1.9);
  // The reference framing's 3–4 m boom, measured on the ground plane.
  expect(behind).toBeGreaterThan(3.0);
  expect(behind).toBeLessThan(4.0);
});

/// Waits for the asynchronous LOOK-3 assets; the world is playable before they land.
async function waitForLookAssets(page: Page): Promise<void> {
  await page.waitForFunction(
    () => {
      const look = window.__walkGame?.state?.().look;
      return (
        !!look &&
        look.skySource === "hdri" &&
        look.backdrop === "hdri" &&
        look.assetTextures >= 9 &&
        look.fonts >= 3 &&
        look.palmModel
      );
    },
    null,
    { timeout: 30_000 },
  );
}

test("@verify=LOOK.3.2 the real CC0 surface sets are loaded", async ({ page }) => {
  await page.goto("/");
  await waitForFrame(page);
  await waitForLookAssets(page);

  const look = (await snapshot(page)).look;
  // Three sets (terrazzo, plaster, wood), three maps each.
  expect(look.assetTextures).toBeGreaterThanOrEqual(9);
  expect(look.skySource).toBe("hdri");
  expect(look.backdrop).toBe("hdri");
  // The generated fallback is still counted; the real maps are additive.
  expect(look.textured).toBeGreaterThanOrEqual(15);
  expect(look.normalMapped).toBeGreaterThanOrEqual(15);
});

test("@verify=LOOK.6.1 the cinematic grade and the real sky are up", async ({ page }) => {
  await page.goto("/");
  await waitForFrame(page);
  await waitForLookAssets(page);

  const look = (await snapshot(page)).look;
  expect(look.environment).toBe(true);
  expect(look.fog).toBe(true);
  expect(look.vignette).toBe(true);
  expect(look.chromaticAberration).toBe(true);
  expect(look.lensDistortion).toBe(true);
  expect(look.bloom).toBe(true);
  expect(look.tonemapping).toBe("aces_fitted");
});

test("@verify=LOOK.6.2 the three look fonts are parsed", async ({ page }) => {
  await page.goto("/");
  await waitForFrame(page);
  await waitForLookAssets(page);

  // Body, condensed HUD and display wordmark; the Bevy default font is the fallback.
  expect((await snapshot(page)).look.fonts).toBe(3);
});

test("@verify=LOOK.6.3 the exterior stays in place across floors", async ({ page }) => {
  await page.goto("/");
  await waitForFrame(page);
  await waitForLookAssets(page);

  const look = (await snapshot(page)).look;
  expect(look.palms).toBeGreaterThanOrEqual(7);
  expect(look.palmModel).toBe(true);
  // The glTF scene actually spawned and its meshes were re-dressed as silhouettes.
  expect(look.palmsDressed).toBeGreaterThanOrEqual(7);
  // The roots stand outside the floor at a real world height, not at the origin.
  expect(look.palmPosition[1]).toBeGreaterThan(0);
  expect(look.neon).toBe(true);

  await focusCanvas(page);
  await page.keyboard.press("PageDown");
  await page.waitForFunction(() => window.__walkGame.state().floor === 6);
  const arrival = await snapshot(page);
  await waitForFrame(page, arrival.frame + 3);

  const nextLook = (await snapshot(page)).look;
  expect(nextLook.palmPosition).toEqual(look.palmPosition);
  expect(nextLook.palms).toBe(look.palms);
});

test("the look is inspectable: textures, lights, bloom and the filmic curve", async ({ page }) => {
  const errors: string[] = [];
  page.on("console", (message) => {
    if (message.type() === "error") errors.push(message.text());
  });
  page.on("pageerror", (error) => errors.push(String(error)));

  await page.goto("/");
  await waitForFrame(page);

  const state = await snapshot(page);
  expect(state.look.textured).toBeGreaterThanOrEqual(6);
  expect(state.look.images).toBeGreaterThanOrEqual(6);
  expect(state.look.lights).toBeGreaterThanOrEqual(4);
  expect(state.look.shadowLights).toBeGreaterThanOrEqual(1);
  expect(state.look.bloom).toBe(true);
  expect(state.look.tonemapping).toBe("aces_fitted");
  expect(state.look.colliders).toBeGreaterThanOrEqual(25);
  expect(errors).toEqual([]);
});

test("the camera never leaves the room", async ({ page }) => {
  await page.goto("/");
  await waitForFrame(page);

  const start = await snapshot(page);
  const inside = (camera: [number, number, number], base: number) =>
    camera[0] > -15.5 &&
    camera[0] < 15.5 &&
    camera[1] - base > 0.45 &&
    camera[1] - base < 3.3 &&
    camera[2] > -8.6 &&
    camera[2] < 12.2;

  // Orbit and pitch to both extremes, sampling the published camera as it goes.
  for (const key of ["ArrowUp", "ArrowDown"]) {
    await page.keyboard.down(key);
    for (let sample = 0; sample < 6; sample += 1) {
      await page.waitForTimeout(120);
      const state = await snapshot(page);
      expect(
        inside(state.camera, state.floorBase),
        `camera ${state.camera} left the room above base ${state.floorBase}`,
      ).toBe(true);
    }
    await page.keyboard.up(key);
  }
  await page.keyboard.down("ArrowLeft");
  for (let sample = 0; sample < 8; sample += 1) {
    await page.waitForTimeout(120);
    const state = await snapshot(page);
    expect(
      inside(state.camera, state.floorBase),
      `camera ${state.camera} left the room above base ${state.floorBase}`,
    ).toBe(true);
  }
  await page.keyboard.up("ArrowLeft");
  expect(start.floorBase).toBeCloseTo(10.8, 2);
});

test("a station stops the avatar: it never enters a solid", async ({ page }) => {
  await page.goto("/");
  await waitForFrame(page);
  await focusCanvas(page);

  const start = await snapshot(page);
  const stations = (await inventory(page)).stations.filter((station) => station.kind === "desk");
  expect(stations.length).toBeGreaterThan(0);
  const target = stations.sort(
    (a, b) => distanceToStationAvatar(start, a) - distanceToStationAvatar(start, b),
  )[0];

  const boxes = await page.evaluate(() => window.__walkGame.collision());
  expect(boxes.length).toBeGreaterThanOrEqual(20);

  // Use the left side of the desk. Colleagues stand at the right-hand approach.
  await face(page, [target.x - 0.7 - start.avatar[0], target.z - start.avatar[1]]);
  const samples = await sampleWalk(page, 3600);
  expect(samples.length).toBeGreaterThan(8);

  // The invariant: at no sample does the avatar's circle overlap a solid. The margin is just
  // under the avatar's radius, so a true penetration could not hide between samples' slack.
  for (const sample of samples) {
    for (const box of boxes) {
      expect(
        overlaps(sample.avatar[0], sample.avatar[1], box, 0.28),
        `avatar at ${sample.avatar} entered [${box.join(", ")}]`,
      ).toBe(false);
    }
  }

  // And it actually reached a face: the closest approach is the avatar's radius, not merely
  // "somewhere in the aisle".
  const closest = Math.min(
    ...samples.map((sample) =>
      Math.min(...boxes.map((box) => boxDistance(sample.avatar[0], sample.avatar[1], box))),
    ),
  );
  expect(closest).toBeLessThan(0.42);
  expect(closest).toBeGreaterThan(0.2);
});

test("a wall slides instead of sticking", async ({ page }) => {
  await page.goto("/");
  await waitForFrame(page);
  await focusCanvas(page);

  // East and south, into the glass wall at an angle.
  await face(page, [1, 0.8]);
  await page.keyboard.down("KeyW");
  try {
    // Sample at contact so the assertion works with acceleration and the
    // slower walking pace as well as a faster render machine.
    await expect.poll(async () => (await snapshot(page)).avatar[1], { timeout: 15_000 })
      .toBeGreaterThan(11.93);
    const contact = await snapshot(page);
    await expect.poll(async () => (await snapshot(page)).avatar[0])
      .toBeGreaterThan(contact.avatar[0] + 0.2);
    const end = await snapshot(page);
    expect(Math.abs(end.avatar[1] - 11.98)).toBeLessThan(0.06);
    expect(end.avatar[1]).toBeGreaterThanOrEqual(contact.avatar[1] - 0.01);
  } finally {
    await page.keyboard.up("KeyW");
  }
});

test("a floor change rebuilds the collision map", async ({ page }) => {
  await page.goto("/");
  await waitForFrame(page);
  await focusCanvas(page);
  const floorFive = await page.evaluate(() => window.__walkGame.collision());
  expect(floorFive.length).toBeGreaterThanOrEqual(20);

  await page.keyboard.press("PageDown");
  await page.waitForFunction(() => window.__walkGame.state().floor === 6);
  await waitForFrame(page, 20);

  const floorSix = await page.evaluate(() => window.__walkGame.collision());
  expect(floorSix.length).toBeGreaterThanOrEqual(10);
  // The new floor's solids are its own — the previous floor's map is gone.
  expect(JSON.stringify(floorSix)).not.toBe(JSON.stringify(floorFive));

  const start = await snapshot(page);
  const stations = (await inventory(page)).stations;
  expect(stations.length).toBeGreaterThan(0);
  const target = stations.sort(
    (a, b) => distanceToStationAvatar(start, a) - distanceToStationAvatar(start, b),
  )[0];

  await face(page, [target.x - start.avatar[0], target.z - start.avatar[1]]);
  const samples = await sampleWalk(page, 2500);
  expect(samples.length).toBeGreaterThan(6);
  for (const sample of samples) {
    for (const box of floorSix) {
      expect(
        overlaps(sample.avatar[0], sample.avatar[1], box, 0.28),
        `avatar at ${sample.avatar} entered [${box.join(", ")}]`,
      ).toBe(false);
    }
  }
});
