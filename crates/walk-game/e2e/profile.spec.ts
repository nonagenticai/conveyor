import { expect, test, type Page } from "@playwright/test";

// #1581: the render-profile transport. The interaction Playwright project sends
// `x-walk-profile: low`; `e2e/server.mjs` turns it into the page global the bridge passes to
// `run()`, and a request without the header boots the product's full quality. This file runs
// in the render project, so its default context sends no header — the low case opts in below.

declare global {
  interface Window {
    __walkGame: {
      profile: () => { profile: string };
      state: () => { look: { bloom: boolean; shadowLights: number } };
    };
  }
}

async function boot(page: Page): Promise<{ profile: string }> {
  await page.goto("/");
  await page.waitForFunction(
    () => window.__walkGame !== undefined && window.__walkGame.profile().profile !== undefined,
    undefined,
    { timeout: 300_000 },
  );
  return page.evaluate(() => window.__walkGame.profile());
}

test("a request without the profile header boots full quality", async ({ page }) => {
  const profile = await boot(page);
  expect(profile.profile).toBe("full");
  // The full path still draws the LOOK effects; the low profile would have removed them.
  const look = await page.evaluate(() => window.__walkGame.state().look);
  expect(look.bloom).toBe(true);
  expect(look.shadowLights).toBeGreaterThanOrEqual(1);
});

test.describe("the interaction header", () => {
  test.use({ extraHTTPHeaders: { "x-walk-profile": "low" } });

  test("boots the low profile", async ({ page }) => {
    const profile = await boot(page);
    expect(profile.profile).toBe("low");
  });
});

test("failed Wasm download can be retried and graphics loss restores recovery controls", async ({ page }) => {
  let requests = 0;
  await page.route("**/pkg/walk_game_bg.wasm", route => {
    requests++;
    return requests === 1 ? route.fulfill({ status: 503 }) : route.continue();
  });
  await page.goto("/");
  const retry = page.locator("#game-retry");
  await expect(retry).toBeVisible();
  expect(requests).toBe(1);
  await retry.click();
  await expect(page.locator("#game-loading")).toBeHidden({timeout: 60_000});
  expect(requests).toBe(2);
  await page.locator("canvas").dispatchEvent("webglcontextlost");
  await expect(retry).toBeVisible();
  await expect(page.locator("#game-loading-status")).toContainText("graphics");
});

test("missing platform module exposes a reload button", async ({ page }) => {
  await page.route("**/platform.js", route => route.fulfill({status:404}));
  await page.goto("/");
  await expect(page.locator("#game-retry")).toBeVisible();
});

test("slow download offers retry and recovers when the original request completes", async ({ page }) => {
  await page.clock.install();
  let resume!: () => void;
  const delayed = new Promise<void>(resolve => { resume = resolve; });
  await page.route("**/pkg/walk_game_bg.wasm", async route => {
    await delayed;
    await route.continue();
  });
  await page.goto("/");
  await expect(page.locator("#game-loading-status")).toHaveText("Loading the game");
  await page.clock.fastForward(61_000);
  await expect(page.locator("#game-retry")).toBeVisible();
  resume();
  await expect(page.locator("#game-loading")).toBeHidden({timeout:60_000});
});

test("deep links keep assets at the game root and late characters recover", async ({ page }, testInfo) => {
  let resume!: () => void;
  const delayed = new Promise<void>(resolve => { resume = resolve; });
  let count = 0;
  await page.route("**/assets/models/demo-sam.glb", async route => {
    count++;
    expect(new URL(route.request().url()).pathname).toBe("/assets/models/demo-sam.glb");
    await delayed;
    await route.continue();
  });
  await page.goto("/board/example");
  await expect(page.locator("#game-loading")).toBeHidden({timeout:60_000});
  const notice = page.locator("#game-characters");
  await expect(notice).toBeVisible({timeout:20_000});
  await page.screenshot({path:testInfo.outputPath("characters-loading.png")});
  resume();
  await expect(notice).toBeHidden({timeout:60_000});
  expect(count).toBe(1);
  await expect(page.locator("#game-retry")).toBeHidden();
  await page.screenshot({path:testInfo.outputPath("ready.png")});
});
