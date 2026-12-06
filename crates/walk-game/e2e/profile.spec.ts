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
