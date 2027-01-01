import type { Page } from "@playwright/test";

/**
 * Answers the one read the game sends for every signed-in session, whatever its manifest grants:
 * `GET /api/projects?limit=200`, the population read (`src/destinations/population.rs`). The body
 * is the route's own page, `{ items, next_cursor }` (`crates/api/src/board.rs`), with no project.
 *
 * A fixture that signs in with a made-up dev cookie must call this. Without it the read passes
 * the page server's `/api` proxy, the real server answers 401, and a 401 that cannot be renewed
 * ends the session under the test.
 *
 * Only the exact path is answered: `/api/projects/<id>` stays with the spec's own route.
 */
export async function mockProjectsPage(page: Page): Promise<void> {
  await page.route(
    (url) => url.pathname === "/api/projects",
    (route) => route.fulfill({ json: { items: [], next_cursor: null } }),
  );
}
