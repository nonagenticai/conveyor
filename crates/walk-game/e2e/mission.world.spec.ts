import { expect, test, type Page } from "@playwright/test";
import { t } from "./timeouts";

// The guest's opening mission: the physical contract board on Operations 1, the objective card
// and the chain from the board to B3. Everything is local sample data, so no test may see a
// tenant API request.

type Rect = [number, number, number, number];
type Game = {
  state(): {
    avatar: [number, number];
    camera: [number, number, number];
    floor: number;
    floorBase: number;
    frame: number;
    prompt: string;
    selected: string | null;
    speakingRoom: string | null;
    verticalFov: number;
    yaw: number;
  };
  ui(): { nodes: Record<string, Rect>; texts: Record<string, string>; focus: string | null };
  collision(): Rect[];
};

// The board's centre on the floor, from src/model/mission.rs.
const BOARD = [-5.9, 2.6];

const read = <K extends keyof Game>(page: Page, name: K) =>
  page.evaluate(
    name => (window as unknown as { __walkGame: Game }).__walkGame[name](),
    name,
  ) as Promise<ReturnType<Game[K]>>;
const visible = async (page: Page, key: string) => {
  const rect = (await read(page, "ui")).nodes[key];
  return rect && rect[2] > 0 && rect[3] > 0 ? rect : undefined;
};
const text = (page: Page, key: string, timeout = 10_000) =>
  expect.poll(async () => (await read(page, "ui")).texts[key], { timeout: t(timeout) });
const step = (page: Page, timeout?: number) => text(page, "hud.mission.state", timeout);

async function boot(page: Page) {
  const calls: string[] = [];
  page.on("request", request => {
    if (new URL(request.url()).pathname.startsWith("/api/")) calls.push(request.url());
  });
  await page.route("**/config.json", route => route.fulfill({ json: {} }));
  await page.goto("/");
  await page.waitForFunction(() =>
    (window as unknown as { __walkGame?: Game }).__walkGame?.ui()?.nodes?.["hud.mission"],
  );
  await page.locator("#walk-game-canvas").focus();
  return calls;
}

async function press(page: Page, key: string, touch = false) {
  await expect.poll(() => visible(page, key), { message: `a visible ${key}` }).toBeDefined();
  await page.waitForTimeout(t(140));
  const [x, y, w, h] = (await visible(page, key))!;
  if (touch) await page.touchscreen.tap(x + w / 2, y + h / 2);
  else {
    await page.mouse.move(x + w / 2, y + h / 2);
    await page.waitForTimeout(t(110));
    await page.mouse.click(x + w / 2, y + h / 2, { delay: 110 });
  }
}

/** Click the middle of the physical board, projected through the resting camera. */
async function clickBoard(page: Page) {
  const s = await read(page, "state");
  const { width, height } = page.viewportSize()!;
  const [dx, dy, dz] = [
    BOARD[0] - s.camera[0],
    s.floorBase + 1.33 - s.camera[1],
    BOARD[1] - s.camera[2],
  ];
  const pitch = 0.1;
  const ahead = -dx * Math.sin(s.yaw) - dz * Math.cos(s.yaw);
  const right = dx * Math.cos(s.yaw) - dz * Math.sin(s.yaw);
  const depth = ahead * Math.cos(pitch) - dy * Math.sin(pitch);
  const up = ahead * Math.sin(pitch) + dy * Math.cos(pitch);
  const scale = height / 2 / Math.tan((s.verticalFov * Math.PI) / 360);
  await page.mouse.move(width / 2 + (right / depth) * scale, height / 2 - (up / depth) * scale);
  await page.waitForTimeout(t(140));
  await page.mouse.down();
  await page.waitForTimeout(t(140));
  await page.mouse.up();
}

/** Visit a colleague from the people directory. The trip rides the lift between floors. */
async function visit(page: Page, floor: string, room: string) {
  await page.keyboard.press("F3");
  await press(page, "directory.people");
  await press(page, `directory.floor.${floor}`);
  for (let i = 0; i < 12 && !(await visible(page, `directory.visit.${room}`)); i++) {
    await press(page, "directory.people.next");
    await page.waitForTimeout(t(200));
  }
  await press(page, `directory.visit.${room}`);
}

function apart(a: Rect, b: Rect) {
  return a[0] + a[2] <= b[0] || b[0] + b[2] <= a[0] || a[1] + a[3] <= b[1] || b[1] + b[3] <= a[1];
}

async function expectClearHud(page: Page) {
  const nodes = (await read(page, "ui")).nodes;
  const mission = nodes["hud.mission"];
  const { width, height } = page.viewportSize()!;
  expect(mission[0]).toBeGreaterThanOrEqual(0);
  expect(mission[0] + mission[2]).toBeLessThanOrEqual(width);
  expect(mission[1] + mission[3]).toBeLessThanOrEqual(height);
  for (const [key, rect] of Object.entries(nodes)) {
    if (!/^(hud|platform|world\.seat)\./.test(key) || key.startsWith("hud.mission")) continue;
    if (rect[2] <= 0 || rect[3] <= 0) continue;
    expect(apart(mission, rect), `hud.mission overlaps ${key}`).toBe(true);
  }
}

test("a guest plays the contract mission from the board to street level", async ({ page }, info) => {
  test.setTimeout(t(240_000));
  const calls = await boot(page);
  await step(page).toBe("reach");
  await text(page, "hud.mission.step").toBe("1 / 5");
  await text(page, "hud.mission.distance").toMatch(/^\d+ m$/);
  await expectClearHud(page);
  // The board is a solid on the floor.
  expect(
    (await read(page, "collision")).some(
      ([x0, z0, x1, z1]) => x0 < BOARD[0] && BOARD[0] < x1 && z0 < BOARD[1] && BOARD[1] < z1,
    ),
  ).toBe(true);
  // At the arrival point E still belongs to the floor.
  expect((await read(page, "state")).prompt).not.toContain("Contract 813");
  await page.screenshot({ path: info.outputPath("mission-start.png") });

  // From a distance a click walks over, then opens the contract.
  await clickBoard(page);
  await text(page, "showcase.bdd.progress", 40_000).toContain("3 / 4");
  await step(page).toBe("clear");
  expect((await read(page, "state")).selected).toBeNull();
  await press(page, "showcase.close");
  await expect.poll(() => visible(page, "showcase")).toBeUndefined();

  // In range the standard prompt and E open it again.
  await expect.poll(async () => (await read(page, "state")).prompt).toContain("Open Contract 813");
  await page.screenshot({ path: info.outputPath("mission-board.png") });
  await page.keyboard.press("KeyE");
  await press(page, "showcase.bdd.run");
  await text(page, "showcase.bdd.progress", 15_000).toContain("4 / 4");
  await step(page).toBe("visit");
  await press(page, "showcase.close");
  await expect.poll(() => visible(page, "showcase")).toBeUndefined();
  await text(page, "hud.mission.step").toBe("4 / 5");
  await page.screenshot({ path: info.outputPath("mission-visit.png") });

  await press(page, "hud.mission.walk");
  await step(page, 50_000).toBe("street");
  await visit(page, "B3", "os");
  await step(page, 90_000).toBe("complete");
  expect((await read(page, "state")).floor).toBe(8);
  await expect.poll(() => visible(page, "hud.mission.banner")).toBeDefined();
  await page.screenshot({ path: info.outputPath("mission-passed.png") });
  await expect
    .poll(() => visible(page, "hud.mission.banner"), { timeout: t(20_000) })
    .toBeUndefined();
  await press(page, "hud.mission.resume");
  await step(page).toBe("reach");
  await text(page, "hud.mission.objective").toContain("back to O1");
  expect(calls).toEqual([]);
});

test("the mission can be dismissed, resumed and hidden by clean view", async ({ page }) => {
  test.setTimeout(t(60_000));
  const calls = await boot(page);
  await press(page, "hud.mission.dismiss");
  await step(page).toBe("dismissed");
  await expect.poll(() => visible(page, "hud.mission")).toBeUndefined();
  await press(page, "hud.mission.resume");
  await step(page).toBe("reach");
  await expect.poll(() => visible(page, "hud.mission")).toBeDefined();

  await page.locator("#walk-game-canvas").focus();
  await page.keyboard.press("KeyC");
  await expect.poll(() => visible(page, "world.clean")).toBeDefined();
  // The card is a child of the HUD layer that clean view hides, so its control is dead.
  const [x, y, w, h] = (await read(page, "ui")).nodes["hud.mission.dismiss"];
  await page.mouse.click(x + w / 2, y + h / 2, { delay: 110 });
  await expect.poll(() => visible(page, "world.clean")).toBeUndefined();
  await step(page).toBe("reach");
  expect(calls).toEqual([]);
});

test.describe("guest phone", () => {
  test.use({ hasTouch: true, viewport: { width: 390, height: 844 } });

  test("the objective fits the phone header and is dismissed by touch", async ({ page }, info) => {
    const calls = await boot(page);
    await step(page).toBe("reach");
    await expectClearHud(page);
    expect((await visible(page, "hud.mission.dismiss"))![3]).toBeGreaterThanOrEqual(44);
    await page.screenshot({ path: info.outputPath("mission-phone.png") });
    await press(page, "hud.mission.dismiss", true);
    await step(page).toBe("dismissed");
    expect(await visible(page, "hud.mission.walk")).toBeUndefined();
    await press(page, "hud.mission.resume", true);
    await step(page).toBe("reach");
    expect((await visible(page, "hud.mission.walk"))![3]).toBeGreaterThanOrEqual(44);
    await press(page, "hud.mission.walk", true);
    await step(page, 40_000).toBe("open");
    await expect.poll(() => visible(page, "hud.mission.walk")).toBeUndefined();
    await expect.poll(async () => (await read(page, "state")).prompt).toContain("Open Contract 813");
    expect(await visible(page, "showcase")).toBeUndefined();
    expect(calls).toEqual([]);
  });
});

test.describe("small guest phone", () => {
  const SMALL = { width: 360, height: 640 };
  test.use({ hasTouch: true, viewport: SMALL });

  test("the objective gives way to a conversation and returns with the next step", async ({ page }, info) => {
    test.setTimeout(t(120_000));
    const calls = await boot(page);
    const settled = () => expect(async () => {
      expect(await visible(page, "hud.mission")).toBeDefined();
      await expectClearHud(page);
    }).toPass({ timeout: t(10_000) });
    await step(page).toBe("reach");
    await settled();
    await page.screenshot({ path: info.outputPath("mission-small-phone.png") });

    // The sample and the directory scroll at this height. Use them on a taller screen.
    await page.setViewportSize({ width: 390, height: 844 });
    await press(page, "hud.demo");
    await press(page, "showcase.bdd.run");
    await step(page, 15_000).toBe("visit");
    await press(page, "showcase.close");
    await expect.poll(() => visible(page, "showcase")).toBeUndefined();
    await visit(page, "O1", "op4");
    await page.setViewportSize(SMALL);
    await settled();

    // Arriving opens the conversation while the keyboard is on Hide.
    const focus = async () => (await read(page, "ui")).focus;
    for (let i = 0; i < 20 && (await focus()) !== "hud.mission.dismiss"; i++) {
      await page.keyboard.press("Tab");
      await page.waitForTimeout(t(80));
    }
    expect(await focus()).toBe("hud.mission.dismiss");
    await expect
      .poll(async () => (await read(page, "state")).speakingRoom, { timeout: t(50_000) })
      .toBe("op4");
    await expect.poll(() => visible(page, "hud.mission")).toBeUndefined();
    expect(await visible(page, "hud.mission.dismiss")).toBeUndefined();
    await expect.poll(focus).not.toBe("hud.mission.dismiss");
    // The mission still moves on behind the conversation.
    await step(page).toBe("street");
    await page.screenshot({ path: info.outputPath("mission-conversation.png") });

    await press(page, "hud.prompt.Esc", true);
    await expect.poll(async () => (await read(page, "state")).speakingRoom).toBeNull();
    await settled();
    await text(page, "hud.mission.objective").toContain("B3");
    expect(calls).toEqual([]);
  });
});

test.describe("smallest guest phone", () => {
  test.use({ hasTouch: true, viewport: { width: 320, height: 568 } });

  test("no HUD, account or seat control covers another", async ({ page }, info) => {
    const calls = await boot(page);
    const within = (a: Rect, b: Rect) =>
      a[0] >= b[0] - 1 && a[1] >= b[1] - 1 &&
      a[0] + a[2] <= b[0] + b[2] + 1 && a[1] + a[3] <= b[1] + b[3] + 1;
    await expect(async () => {
      for (const key of ["platform.signin", "hud.demo", "hud.settings", "hud.map", "hud.touch.use"]) {
        expect(await visible(page, key), key).toBeDefined();
      }
      // The marks inside the minimap may cross each other.
      const shown = Object.entries((await read(page, "ui")).nodes).filter(
        ([key, rect]) =>
          /^(hud|platform|world\.seat)\./.test(key) && !key.startsWith("hud.minimap.") &&
          rect[2] > 0 && rect[3] > 0,
      );
      const covered = shown.flatMap(([key, a], i) =>
        shown.slice(i + 1)
          // A control sits inside its own panel. The pads are round, so their corners may meet.
          .filter(([other, b]) => !apart(a, b) && !within(a, b) && !within(b, a) &&
            !(key.startsWith("hud.touch.") && other.startsWith("hud.touch.")))
          .map(([other]) => `${key} and ${other}`),
      );
      expect(covered).toEqual([]);
    }).toPass({ timeout: t(10_000) });
    await page.screenshot({ path: info.outputPath("smallest-phone.png") });
    // There is no room for the objective at this height.
    expect(await visible(page, "hud.mission")).toBeUndefined();
    expect(calls).toEqual([]);
  });
});
