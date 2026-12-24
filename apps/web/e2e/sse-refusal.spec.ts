import { expect, test, type Page } from "./fixture";

// S3.2 / D94: a refused SSE subscription (403) is a refusal, not a transient drop. `sse.rs`
// reports it once and stops the retry loop; the screen renders the server's refusal verbatim.
// A transient failure (503 / network drop) is retried by the backoff loop and is never turned
// into a refusal notice; a successful frame bumps `conversation_events`, so the rail and the
// canvas reads refetch with no refusal text. Only the conversation reads are route doubles
// (as in surface.spec.ts); the rail, the SSE client and the refusal rendering are real.

const CONVERSATION_ID = "0195f48b-d000-7000-8000-0000000000b9";

function conversationRow() {
  return {
    id: CONVERSATION_ID,
    title: "Refused stream",
    subject_kind: null,
    subject_id: null,
    position_id: null,
    status: "active",
    updated_at: null,
  };
}

interface StubOptions {
  items?: unknown[];
  /** Counts `GET …/surface` reads: a SSE frame bumps `conversation_events`, which refetches. */
  surfaceReads?: { count: number };
}

async function stubConversations(page: Page, options: StubOptions = {}) {
  const items = options.items ?? [conversationRow()];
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
        body: JSON.stringify({ items, next_before: null }),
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
      if (options.surfaceReads) options.surfaceReads.count += 1;
      return route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ surface: null }),
      });
    }
    return route.fallback();
  });
}

async function openRailConversation(page: Page) {
  await page.goto("/copilot");
  const rail = page.getByTestId("chat-rail");
  await expect(rail).toBeVisible();
  const item = rail.locator('[data-testid="chat-conversation"]').first();
  await expect(item).toBeVisible();
  await item.click();
  return rail;
}

const STREAM_FRAME_BODY =
  'id: 1\nevent: stream.live\ndata: {"last_event_id":0}\n\n' +
  `id: 2\nevent: conversation.updated\ndata: {"conversation_id":"${CONVERSATION_ID}"}\n\n`;

test("@verify=S6.7 [four-state][refusal] a 403 SSE subscription stops retrying and shows the refusal", async ({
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

  await openRailConversation(page);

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

test("@verify=S6.8 [four-state][empty] an empty conversation list shows the empty state and no refusal", async ({
  page,
}) => {
  await stubConversations(page, { items: [] });
  await page.goto("/copilot");
  const rail = page.getByTestId("chat-rail");
  await expect(rail).toBeVisible();
  await expect(rail.getByText("No conversations yet. Start one above.")).toBeVisible();
  await expect(page.getByTestId("chat-stream-refusal")).toHaveCount(0);
});

test("@verify=S6.9 [four-state][error] a transient stream failure retries without becoming a refusal", async ({
  page,
}) => {
  const surfaceReads = { count: 0 };
  await stubConversations(page, { surfaceReads });
  let attempts = 0;
  let recovered = false;
  let releaseRecovery!: () => void;
  const recoveryGate = new Promise<void>((resolve) => {
    releaseRecovery = resolve;
  });
  await page.route("**/api/events*", async (route) => {
    const topics = new URL(route.request().url()).searchParams.get("topics") ?? "";
    if (!topics.includes(`conversation:${CONVERSATION_ID}`)) return route.fallback();
    attempts += 1;
    if (attempts === 1) {
      return route.fulfill({
        status: 503,
        contentType: "application/problem+json",
        body: JSON.stringify({
          type: "overloaded",
          title: "Service Unavailable",
          status: 503,
          detail: "event stream temporarily overloaded",
        }),
      });
    }
    await recoveryGate;
    if (!recovered) {
      recovered = true;
      return route.fulfill({
        status: 200,
        contentType: "text/event-stream",
        body: STREAM_FRAME_BODY,
      });
    }
    // The finite doubled body ends and the client reconnects: keep the reconnect on the route
    // double as a transient 503 instead of falling through to the real server.
    return route.fulfill({
      status: 503,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "overloaded",
        title: "Service Unavailable",
        status: 503,
        detail: "event stream temporarily overloaded",
      }),
    });
  });

  await openRailConversation(page);
  await expect.poll(() => attempts).toBeGreaterThanOrEqual(1);
  await expect.poll(() => surfaceReads.count).toBeGreaterThanOrEqual(1);
  // A transient failure is not a refusal: no refusal text is rendered while the loop backs off.
  await expect(page.getByTestId("chat-stream-refusal")).toHaveCount(0);
  const readsBefore = surfaceReads.count;

  releaseRecovery();
  // The successful frame bumps `conversation_events`, so the canvas/rail reads refetch.
  await expect.poll(() => surfaceReads.count).toBeGreaterThan(readsBefore);
  await expect(page.getByTestId("chat-stream-refusal")).toHaveCount(0);
  expect(attempts).toBeGreaterThanOrEqual(2);
});

test("@verify=S6.10 [four-state][happy] a live SSE frame refreshes the rail reads with no refusal text", async ({
  page,
}) => {
  const surfaceReads = { count: 0 };
  await stubConversations(page, { surfaceReads });
  let framesSent = false;
  let releaseFrame!: () => void;
  const frameGate = new Promise<void>((resolve) => {
    releaseFrame = resolve;
  });
  await page.route("**/api/events*", async (route) => {
    const topics = new URL(route.request().url()).searchParams.get("topics") ?? "";
    if (!topics.includes(`conversation:${CONVERSATION_ID}`)) return route.fallback();
    if (framesSent) {
      // The finite doubled body ends and the client reconnects: keep the reconnect on the route
      // double as a transient 503 instead of falling through to the real server.
      return route.fulfill({
        status: 503,
        contentType: "application/problem+json",
        body: JSON.stringify({
          type: "overloaded",
          title: "Service Unavailable",
          status: 503,
          detail: "event stream temporarily overloaded",
        }),
      });
    }
    framesSent = true;
    await frameGate;
    return route.fulfill({
      status: 200,
      contentType: "text/event-stream",
      body: STREAM_FRAME_BODY,
    });
  });

  await openRailConversation(page);
  await expect.poll(() => surfaceReads.count).toBeGreaterThanOrEqual(1);
  const readsBefore = surfaceReads.count;
  releaseFrame();
  await expect.poll(() => surfaceReads.count).toBeGreaterThan(readsBefore);
  await expect(page.getByTestId("chat-stream-refusal")).toHaveCount(0);
});
