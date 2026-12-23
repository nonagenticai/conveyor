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
  ui: () => {
    nodes: Record<string, [number, number, number, number]>;
    texts: Record<string, string>;
    zoom: number;
  };
  platform: () => { status: string; manifestCount: number };
};

function state(page: Page) {
  return page.evaluate(() => (window as unknown as { __walkGame: Game }).__walkGame.state());
}

function ui(page: Page) {
  return page.evaluate(() => (window as unknown as { __walkGame: Game }).__walkGame.ui());
}

async function clickNode(page: Page, key: string) {
  await expect
    .poll(async () => (await ui(page)).nodes[key], { timeout: 15_000 })
    .toBeDefined();
  const [x, y, width, height] = (await ui(page)).nodes[key];
  const canvas = (await page.locator("#walk-game-canvas").boundingBox())!;
  await page.mouse.move(canvas.x + x + width / 2, canvas.y + y + height / 2);
  await page.waitForTimeout(120);
  await page.mouse.down();
  await page.waitForTimeout(120);
  await page.mouse.up();
}

async function openGame(page: Page, url = "/") {
  await page.goto(url);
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

test("map stair directions guide the walker to the open landing", async ({ page }, testInfo) => {
  test.setTimeout(60_000);
  await openGame(page);
  await page.keyboard.press("KeyM");
  await expect.poll(async () => (await ui(page)).nodes["map.stairs.up"]).toBeDefined();
  await page.screenshot({ path: testInfo.outputPath("stair-map.png") });
  await clickNode(page, "map.stairs.down");
  await expect.poll(async () => (await state(page)).prompt, { timeout: 25_000 }).toContain("Walk down to");
  const landing = await state(page);
  expect(landing.floor).toBe(5);
  expect(landing.onStairs).toBe(false);
  expect(landing.avatar[1]).toBeGreaterThan(7.25);
});

test("the top floor guard leaves the lower landing clear for a round trip", async ({ page }, testInfo) => {
  test.setTimeout(75_000);
  await openGame(page, "/#/floor/0");
  await expect.poll(async () => (await state(page)).floor).toBe(0);
  await walkUntil(page, "KeyS", ({ avatar }) => avatar[1] > 7.72);
  await walkUntil(page, "KeyD", ({ avatar }) => avatar[0] > 10.25, 20_000);
  await walkUntil(page, "KeyW", current => current.onStairs);
  await walkUntil(page, "KeyW", current => current.floor === 1 && current.avatar[1] < 1.29, 12_000);
  await expect(page).toHaveURL(/#\/floor\/1$/);
  await page.screenshot({ path: testInfo.outputPath("lower-landing.png") });
  await walkUntil(page, "KeyS", current => current.floor === 0 && current.avatar[1] > 7.72, 12_000);
  await expect(page).toHaveURL(/#\/floor\/0$/);
});

test("walk beside the customer chair to the edge of the desk", async ({ page }, testInfo) => {
  await openGame(page);
  await walkUntil(page, "KeyA", ({ avatar }) => avatar[0] < -6.25);
  await walkUntil(page, "KeyW", ({ avatar, speed }) => avatar[1] < 1.2 && speed < 0.06);
  const contact = await state(page);
  expect(contact.avatar[1]).toBeCloseTo(1.113, 2);
  await page.screenshot({ path: testInfo.outputPath("desk-edge.png") });
  await clickNode(page, "world.seat.take");
  await clickNode(page, "world.seat.stand");
  await expect.poll(async () => (await ui(page)).nodes["world.seat.take"]).toBeDefined();
  await page.locator("#walk-game-canvas").focus();
  await walkUntil(page, "KeyS", ({ avatar }) => avatar[1] > 3);
});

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
  await expect.poll(async () => Object.keys((await ui(page)).nodes)
    .filter(key => key.startsWith("world.label.") && key !== "world.label.you")).toEqual([]);
  await page.screenshot({ path: testInfo.outputPath("stairs.png") });

  // The shared rail band pins an on-flight lateral push: for the 0.32 body radius the flight
  // admits x in 9.22..=11.78, the same clamp the native `stairs` and `fixed_traversal` suites
  // assert. Pressing into the right-hand rail must stop the body there and keep it on the
  // flight, never let it leave sideways.
  const railEnd = 12.1 - 0.32;
  const entryX = onStairs.avatar[0];
  expect(entryX).toBeLessThan(railEnd);
  await page.keyboard.down("KeyD");
  await page.waitForTimeout(1_200);
  await page.keyboard.up("KeyD");
  const pinned = await state(page);
  expect(pinned.onStairs).toBe(true);
  expect(pinned.avatar[0]).toBeLessThanOrEqual(railEnd + 0.001);
  expect(pinned.avatar[0]).toBeGreaterThan(railEnd - 0.3);
  // Restore the pre-push x so the rest of the route is the measured one: the corridor legs
  // below are x-sensitive (a landing 0.4 m to the right blocked the final approach).
  await walkUntil(page, "KeyA", current => current.avatar[0] <= entryX + 0.05, 6_000);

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
  await expect.poll(async () => Object.keys((await ui(page)).nodes)
    .filter(key => key.startsWith("world.label.") && key !== "world.label.you")).toEqual([]);
  await page.screenshot({path:testInfo.outputPath("riding.png")});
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
  // Staff now walk between the desk and the aisle. Measure contact
  // against the same colleague's live body on the same frame as the player.
  const approach = await state(page);
  await page.keyboard.down("KeyW");
  try {
    await expect.poll(() => page.evaluate(({ room, start }) => {
      const game = (window as unknown as { __walkGame: Game }).__walkGame;
      const { avatar, speed, prompt } = game.state();
      const current = game.inventory().people.find(other => other.room === room)!;
      const distance = Math.hypot(current.x - avatar[0], current.z - avatar[1]);
      return prompt.includes("Talk to " + current.name) && speed < 0.06
        && start - avatar[1] > 0.2 && distance < 0.68 && distance >= current.radius + 0.30;
    }, { room: person.room, start: approach.avatar[1] })).toBe(true);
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

// The dev sign-in goes through the panel's own button (the dev cookie, then the reload)
// exactly like inbox.world.spec.ts::signIn — against the live proxied server, whose dev
// licence the running keeper holds fresh.
async function signIn(page: Page) {
  await clickNode(page, "platform.signin");
  // The dev sign-in reloads the page: the game is briefly absent, so the predicate must
  // tolerate it (the inbox spec's rule).
  await page.waitForFunction(
    () => {
      const game = (window as unknown as { __walkGame?: { platform?: () => { status: string; manifestCount: number } } })
        .__walkGame;
      const bridge = game?.platform?.();
      return bridge !== undefined && bridge.status === "signed-in" && bridge.manifestCount > 0;
    },
    undefined,
    { timeout: 30_000 },
  );
}

// The boot gate after the sign-in reload: a published frame and the canvas focused, so keys
// land on the game (the passing specs' `ready()` rule).
async function bootedAfterReload(page: Page) {
  await page.waitForFunction(
    () => {
      const game = (window as unknown as { __walkGame?: { state?: () => { frame?: number } } }).__walkGame;
      return (game?.state?.().frame ?? 0) > 10;
    },
    undefined,
    { timeout: 35_000 },
  );
  await page.locator("#walk-game-canvas").click({ position: { x: 90, y: 460 } });
}

// @verify=W1970.P3.1 Given the player stands within conversation range of a colleague, when the
// player opens the colleague and asks a question, then a thread opens for that colleague and
// the question is posted into it. The thread is the seat's message history: the question goes
// out as a `messages.post` ask and the history line then shows it.
test("@verify=W1970.P3.1 a colleague within range opens a thread and the typed question posts into the record", async ({ page }, testInfo) => {
  test.setTimeout(180_000);
  const posts: { input?: { to_position_id?: string; intent?: string; body?: string } }[] = [];
  page.on("request", request => {
    if (
      request.method() === "POST"
      && new URL(request.url()).pathname === "/api/actions/messages.post/invocations"
    ) {
      try {
        posts.push(request.postDataJSON());
      } catch {
        // A non-JSON body is not the ask; the history assertion below is the verdict.
      }
    }
  });
  await openGame(page);
  await signIn(page);
  await bootedAfterReload(page);

  // The same colleague the WALK-DEMO.1 scenario walks to; the dev seed holds one seat per
  // agent room, so the card names the seat on record once positions.list has answered.
  const person = await page.evaluate(() => {
    const { people } = (window as unknown as { __walkGame: Game }).__walkGame.inventory();
    return people
      .filter(person => person.z < 4.2 && person.x < 1.0)
      .sort((a, b) => b.z - a.z || Math.abs(a.x + 3) - Math.abs(b.x + 3))[0];
  });
  expect(person).toBeDefined();
  await walkUntil(page, person.x < -3 ? "KeyA" : "KeyD", ({ avatar }) =>
    Math.abs(avatar[0] - person.x) < 0.23,
  );
  await walkUntil(page, "KeyW", ({ prompt }) => prompt.includes("Talk to"));
  await page.keyboard.press("KeyE");
  await expect
    .poll(async () => (await state(page)).dialogue, { timeout: 30_000 })
    .toContain("seat on record");
  await page.screenshot({ path: testInfo.outputPath("colleague-card.png") });

  // Q opens the colleague's thread: the question form and the seat's message history.
  await page.keyboard.press("KeyQ");
  const threadText = async () =>
    (await ui(page)).texts["world.colleague.thread"] ?? "";
  await expect
    .poll(threadText, { timeout: 20_000 })
    .not.toContain("Loading");
  const question = "Which release should I verify first?";
  await clickNode(page, "world.colleague.ask.body");
  await page.keyboard.type(question);
  await clickNode(page, "world.colleague.ask.submit");

  // The ask lands on the live server with the typed body...
  await expect.poll(() => posts.length, { timeout: 20_000 }).toBe(1);
  expect(posts[0].input?.intent).toBe("ask");
  expect(posts[0].input?.body).toBe(question);
  expect(posts[0].input?.to_position_id).toBeTruthy();
  // ...and the history then shows it.
  await expect.poll(threadText, { timeout: 30_000 }).toContain(question);
  await expect
    .poll(async () => (await ui(page)).texts["world.colleague.posted"] ?? "", {
      timeout: 20_000,
    })
    .toBe("Question posted.");
  await page.screenshot({ path: testInfo.outputPath("colleague-thread.png") });
});

// P3.2 (#1970): a colleague is named in world space. The plates are UI text keyed by room
// (`world.label.<room>`, the player's `world.label.you`), projected over each figure's head —
// `Text2d` does not render under `Camera3d`, so the label module places UI nodes at the
// projection. A plate the camera cannot see (behind it, off screen) hides and leaves the
// bridge's surface, so what is asserted here is what the player sees.
test("@verify=W1970.P3.2 a colleague is named in world space and the player is marked", async ({ page }) => {
  test.setTimeout(120_000);
  await openGame(page);
  await signIn(page);
  await bootedAfterReload(page);
  await expect
    .poll(
      async () =>
        Object.keys((await ui(page)).nodes).filter((key) =>
          key.startsWith("world.label."),
        ).length,
      { timeout: 30_000 },
    )
    .toBeGreaterThan(0);
  const texts = (await ui(page)).texts;
  expect(texts["world.label.you"]).toBe("YOU");
  const named = Object.entries(texts).filter(
    ([key, value]) => key.startsWith("world.label.") && key !== "world.label.you" && value.length > 0,
  );
  expect(named.length, "the floor's colleagues are named in world space").toBeGreaterThan(0);
});

test("world labels avoid overlap and the first-person reticle stays centred at UI zoom", async ({ page }, testInfo) => {
  await openGame(page);
  const labels = async () => Object.entries((await ui(page)).nodes).filter(([key]) => key.startsWith("world.label."));
  await expect.poll(async () => (await labels()).length).toBeGreaterThan(1);
  const plates = await labels();
  for (const [i, [key, [x, y, w, h]]] of plates.entries()) {
    for (const [other, [a, b, u, v]] of plates.slice(i + 1)) {
      expect(x + w <= a || a + u <= x || y + h <= b || b + v <= y, key + " overlaps " + other).toBe(true);
    }
  }
  await page.keyboard.press("KeyV");
  await expect.poll(async () => (await ui(page)).nodes["world.reticle"]).toBeDefined();
  const centre = async () => {
    const {nodes, zoom} = await ui(page);
    const [x,y,w,h] = nodes["world.reticle"];
    return [(x + w / 2) * zoom, (y + h / 2) * zoom];
  };
  const [x, y] = await centre();
  await page.keyboard.press("BracketRight");
  await expect.poll(async () => (await ui(page)).zoom).toBeGreaterThan(1.05);
  await page.keyboard.press("BracketRight");
  await expect.poll(async () => (await ui(page)).zoom).toBeGreaterThan(1.15);
  await expect.poll(async () => {
    const [a,b] = await centre();
    return Math.hypot(a-x, b-y);
  }).toBeLessThan(2);
  expect((await ui(page)).nodes["world.label.you"]).toBeUndefined();
  await page.screenshot({path:testInfo.outputPath("zoomed-first-person.png")});
});
