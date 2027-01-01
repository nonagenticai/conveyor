import type { Page, Route } from "@playwright/test";

/**
 * Answers the two reads the game sends on its own for a signed-in session, whatever its manifest
 * grants:
 *
 * - `GET /api/projects?limit=200`, the population read (`src/destinations/population.rs`). The
 *   body is the route's own page, `{ items, next_cursor }` (`crates/api/src/board.rs`), with no
 *   project.
 * - `GET /api/events?topics=…`, the live stream a board opens (`src/destinations/state.rs`). The
 *   body is empty, so the stream ends at once. The game does not reconnect and the session stays;
 *   the HUD's connection line reads "Stream error", so a spec about that line or about live
 *   updates needs a stream of its own.
 *
 * A fixture that signs in with a made-up dev cookie must call this. Without it these reads pass
 * the page server's `/api` proxy, the real server answers 401, and a 401 that cannot be renewed
 * ends the session under the test.
 *
 * Only a GET of exactly these paths is answered. `/api/projects/<id>` and every other method go
 * on to the spec's own routes.
 */
export async function mockBackgroundReads(page: Page): Promise<void> {
  const answerGet = (path: string, answer: Parameters<Route["fulfill"]>[0]) =>
    page.route(
      (url) => url.pathname === path,
      (route) => (route.request().method() === "GET" ? route.fulfill(answer) : route.fallback()),
    );
  await answerGet("/api/projects", { json: { items: [], next_cursor: null } });
  await answerGet("/api/events", { status: 200, contentType: "text/event-stream", body: "" });
}
