import { expect, test, type Page } from "./fixture";

// S3.2 / D94: a refused SSE subscription (403) is a refusal, not a transient drop. `sse.rs`
// reports it once and stops the retry loop; the screen renders the server's refusal verbatim.
// Only the conversation reads are route doubles (as in surface.spec.ts); the rail, the SSE
// client and the refusal rendering are real.

const CONVERSATION_ID = "0195f48b-d000-7000-8000-0000000000b9";

async function stubConversations(page: Page) {
  await page.route("**/api/copilot/agents", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ agents: [] }),
    }),
  );
  await page.route("**/api/copilot/conversations**", (route) => {
    const request = route.request();
    const url = new URL(request.url());
    if (request.method() === "GET" && url.pathname === "/api/copilot/conversations") {
      return route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({
          items: [
            {
              id: CONVERSATION_ID,
              title: "Refused stream",
              subject_kind: null,
              subject_id: null,
              position_id: null,
              status: "active",
              updated_at: null,
            },
          ],
          next_before: null,
        }),
      });
    }
    if (
      request.method() === "GET" &&
      url.pathname === `/api/copilot/conversations/${CONVERSATION_ID}/turns`
    ) {
      return route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ items: [], next_seq: null }),
      });
    }
    if (
      request.method() === "GET" &&
      url.pathname === `/api/copilot/conversations/${CONVERSATION_ID}/surface`
    ) {
      return route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ surface: null }),
      });
    }
    return route.fallback();
  });
}

test("[four-state][refusal] a 403 SSE subscription stops retrying and shows the refusal", async ({
  page,
}) => {
  await stubConversations(page);
  let conversationStreams = 0;
  await page.route("**/api/events*", (route) => {
    const topics = new URL(route.request().url()).searchParams.get("topics") ?? "";
    if (topics.includes(`conversation:${CONVERSATION_ID}`)) {
      conversationStreams += 1;
    }
    return route.fulfill({
      status: 403,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "scope_denied",
        title: "Forbidden",
        status: 403,
        detail: "the principal is not granted conversations:read",
      }),
    });
  });

  await page.goto("/copilot");
  const rail = page.getByTestId("chat-rail");
  await expect(rail).toBeVisible();
  const item = rail.locator('[data-testid="chat-conversation"]').first();
  await expect(item).toBeVisible();
  await item.click();

  const refusal = page.getByTestId("chat-stream-refusal");
  await expect(refusal).toContainText("Live updates refused");
  await expect(refusal).toContainText("the principal is not granted conversations:read");
  await expect(refusal).toContainText("scope_denied");
  await expect.poll(() => conversationStreams).toBe(1);

  // The first reconnect backoff is 1 s: a retrying client would have made another request
  // inside this bounded window. A stopped client makes none.
  await page.waitForTimeout(2500);
  expect(conversationStreams).toBe(1);
});
