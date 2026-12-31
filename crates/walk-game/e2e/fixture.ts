import type { Page } from "@playwright/test";

/**
 * Keeps a faked session off the live API. The host proxies `/api` to a real server, which
 * answers a fixture's made-up cookie with 401, and the game then rightly ends the session.
 * Call this before the fixture's own routes: Playwright tries the newest route first, so
 * only a request the fixture does not answer ends here.
 */
export async function sealApi(page: Page): Promise<void> {
  await page.route("**/api/**", (route) => {
    const detail = new URL(route.request().url()).pathname;
    return route.fulfill({
      status: 404,
      json: { type: "not-found", status: 404, title: "Not Found", detail },
    });
  });
}

/** The controls in a screen's header, which stays put at the top edge while the screen scrolls. */
export function pinned(key: string): boolean {
  return /^dest\.(close|refresh|walls|sections)$/.test(key);
}
