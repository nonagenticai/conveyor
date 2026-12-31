import { expect, test, type Page } from "@playwright/test";
import { t } from "./timeouts";

// The procedural sound (web/audio.js), driven through the real app and read back through its
// read-only snapshot. Nobody listens here: the spec holds the life of the AudioContext, the
// layers the world asked for, and the measured output level.

type Sound = {
  state: string;
  unlocked: boolean;
  muted: boolean;
  layers: string[];
  targets: Record<string, number>;
  footsteps: number;
  voices: number;
  level: number;
};
type Game = {
  state(): { frame: number; speed: number; avatar: [number, number]; look: { rain: number } };
  ui(): { nodes: Record<string, number[]>; texts: Record<string, string> };
  audio(): Sound;
};

const read = <T>(page: Page, name: "state" | "ui" | "audio"): Promise<T> =>
  page.evaluate(
    (name) => (window as unknown as { __walkGame: Game }).__walkGame[name]() as unknown,
    name,
  ) as Promise<T>;
const sound = (page: Page) => read<Sound>(page, "audio");
const state = (page: Page) => read<ReturnType<Game["state"]>>(page, "state");

async function boot(page: Page) {
  await page.waitForFunction(() => {
    const game = (window as unknown as { __walkGame?: Game }).__walkGame;
    return game !== undefined && game.state().frame > 10;
  });
}

/** A first gesture that moves nothing: X only switches the camera's shoulder. */
async function unlock(page: Page) {
  await page.keyboard.press("KeyX", { delay: 80 });
  await expect.poll(async () => (await sound(page)).state).toBe("running");
}

test.beforeEach(async ({ page }) => {
  test.setTimeout(t(90_000));
  await page.goto("/");
  await boot(page);
});

test("no audio context exists before the first gesture", async ({ page }) => {
  await page.waitForTimeout(t(1_000));
  const before = await sound(page);
  expect(before.state).toBe("idle");
  expect(before.unlocked).toBe(false);
  expect(before.layers).toEqual([]);
  expect(before.level).toBe(0);
  // The world has already decided what it would sound like.
  expect(before.targets.room).toBeGreaterThan(0);

  await unlock(page);
  await expect.poll(async () => (await sound(page)).layers).toEqual(
    expect.arrayContaining(["room", "city"]),
  );
  await expect.poll(async () => (await sound(page)).level).toBeGreaterThan(0);
  // The pad is opt-in.
  expect((await sound(page)).layers).not.toContain("music");
});

test("footsteps sound while walking and stop when idle", async ({ page }) => {
  await unlock(page);
  expect((await sound(page)).footsteps).toBe(0);

  const start = (await state(page)).avatar;
  await page.keyboard.down("KeyW");
  await expect.poll(async () => (await sound(page)).footsteps).toBeGreaterThanOrEqual(3);
  await page.keyboard.up("KeyW");
  await expect.poll(async () => (await state(page)).speed).toBeLessThan(0.05);

  // Two footfalls per stride, and a stride is at least 0.85 m: never more steps than ground.
  const [x, z] = (await state(page)).avatar;
  const steps = (await sound(page)).footsteps;
  expect(steps).toBeLessThanOrEqual(Math.ceil(Math.hypot(x - start[0], z - start[1]) / 0.42) + 1);

  await page.waitForTimeout(t(1_200));
  expect((await sound(page)).footsteps).toBe(steps);
  // Every finished voice has released its nodes.
  await expect.poll(async () => (await sound(page)).voices).toBe(0);
});

test("the rain layer follows Y", async ({ page }) => {
  await unlock(page);
  expect((await sound(page)).targets.rain).toBe(0);

  await page.keyboard.press("KeyY", { delay: 80 });
  await expect.poll(async () => (await sound(page)).layers).toContain("rain");
  await expect.poll(async () => (await state(page)).look.rain).toBe(1);

  await page.keyboard.press("KeyY", { delay: 80 });
  await expect.poll(async () => (await state(page)).look.rain).toBe(0);
  await expect.poll(async () => (await sound(page)).targets.rain).toBe(0);
  expect((await sound(page)).layers).not.toContain("rain");
});

test("mute silences the game and survives a reload", async ({ page }) => {
  await unlock(page);
  await expect.poll(async () => (await sound(page)).level).toBeGreaterThan(0);

  await page.keyboard.press("KeyU", { delay: 80 });
  await expect.poll(async () => (await sound(page)).muted).toBe(true);
  // A muted game suspends the context: no output and no audio thread.
  await expect.poll(async () => (await sound(page)).state).toBe("suspended");
  const muted = await sound(page);
  expect(muted.layers).toEqual([]);
  expect(muted.level).toBe(0);

  await page.reload();
  await boot(page);
  await page.keyboard.down("KeyW");
  await page.waitForTimeout(t(1_500));
  await page.keyboard.up("KeyW");
  const reloaded = await sound(page);
  expect(reloaded.muted).toBe(true);
  expect(reloaded.state).not.toBe("running");
  expect(reloaded.layers).toEqual([]);
  expect(reloaded.footsteps).toBe(0);

  await page.keyboard.press("KeyU", { delay: 80 });
  await expect.poll(async () => (await sound(page)).state).toBe("running");
  await expect.poll(async () => (await sound(page)).layers).toContain("room");
});

test("the levels in Controls change the mix and are remembered", async ({ page }) => {
  await unlock(page);
  await page.keyboard.press("KeyH", { delay: 80 });
  const text = (key: string) =>
    expect.poll(async () => (await read<ReturnType<Game["ui"]>>(page, "ui")).texts[key]);
  await text("sound.music").toContain("Off");
  await text("sound.master").toContain("80%");

  await expect
    .poll(async () => (await read<ReturnType<Game["ui"]>>(page, "ui")).nodes["sound.music.up"])
    .toBeDefined();
  // Let the dialog lay out, then press across several frames as a hand does.
  await page.waitForTimeout(140);
  const [x, y, w, h] = (await read<ReturnType<Game["ui"]>>(page, "ui")).nodes["sound.music.up"];
  await page.mouse.move(x + w / 2, y + h / 2);
  await page.waitForTimeout(110);
  await page.mouse.click(x + w / 2, y + h / 2, { delay: 110 });
  await text("sound.music").toContain("10%");
  await expect.poll(async () => (await sound(page)).layers).toContain("music");

  await page.reload();
  await boot(page);
  await page.keyboard.press("KeyH", { delay: 80 });
  await text("sound.music").toContain("10%");
});
