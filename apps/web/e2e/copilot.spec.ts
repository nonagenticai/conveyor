import { expect, test, type Page } from "./fixture";
import { LLM_MEDIUM_FIXTURE, seedServiceEndpoint } from "./service-fixtures";

const baseURL = process.env.BASE_URL ?? "http://127.0.0.1:8931";

/**
 * Run as the platform admin in a platform tenant (kata/execution), not dev-a:
 * a copilot turn writes an `inference_call` ledger row, and dev-a's exact ledger is a
 * baseline assertion in 00-usage.spec.ts. A third tenant keeps the seeded counts intact.
 */
async function asPlatformAdmin(page: Page) {
  const host = new URL(baseURL).hostname;
  await page.context().addCookies([
    { name: "conveyor_dev", value: "fr-test", domain: host, path: "/" },
  ]);
}

// The provider double is `e2e/model-stub.mjs` on 8940 (see the file's header). The platform
// tenants' canonical `llm_medium` rows and sealed tokens are seeded into the e2e database (no
// environment default is consulted); the conversation, turn rows, run and SSE event under test
// are all real.

test.beforeEach(async ({ request }) => {
  await seedServiceEndpoint(request, "fr-test", ["kata", "execution"], LLM_MEDIUM_FIXTURE);
  // The removed env default applied to every tenant; dev-a's own row keeps later specs' worker
  // and eval runs resolving the same provider double.
  await seedServiceEndpoint(request, "alice", ["dev-a"], LLM_MEDIUM_FIXTURE);
});

test("a conversation is created and the copilot answers through the provider", async ({ page }) => {
  await asPlatformAdmin(page);
  await page.goto("/copilot");
  await expect(page.getByRole("heading", { name: "Copilot" })).toBeVisible();
  await expect(page.getByText("No conversation open")).toBeVisible();

  await page.getByRole("button", { name: "Start a conversation" }).first().click();
  const rail = page.getByTestId("chat-rail");
  const composer = rail.getByPlaceholder("Ask the copilot to do something in this tenant.");
  await expect(composer).toBeVisible();

  await composer.fill("hello copilot");
  await rail.getByRole("button", { name: "Send" }).click();

  // The user turn and the assistant answer are two real rows, read back by GET …/turns.
  await expect(rail.getByText("hello copilot")).toBeVisible();
  await expect(rail.getByText("Stub answer: the copilot path works.")).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("a refused turn is the screen's callout, not a silent draft", async ({ page }) => {
  await asPlatformAdmin(page);
  // The refusal is the turn route's own 422 problem document. The route is real; only this one
  // response is injected, so the conversation above it is created and read through the API. The
  // server's `detail` is what `ApiError::Invalid` renders, and the rail puts it in the
  // `callout warn` status region (`chat.rs`: `notice.set(Some(error.to_string()))`).
  await page.route("**/api/copilot/conversations/*/turns", (route) =>
    route.request().method() === "POST"
      ? route.fulfill({
          status: 422,
          contentType: "application/problem+json",
          body: JSON.stringify({
            type: "turn_refused",
            title: "Unprocessable",
            status: 422,
            detail:
              "the copilot refused this turn: the model proposed an action outside your surface",
          }),
        })
      : route.fallback(),
  );

  await page.goto("/copilot");
  await page.getByRole("button", { name: "Start a conversation" }).first().click();
  const rail = page.getByTestId("chat-rail");
  const composer = rail.getByPlaceholder("Ask the copilot to do something in this tenant.");
  await expect(composer).toBeVisible();

  await composer.fill("do something outside the surface");
  await rail.getByRole("button", { name: "Send" }).click();

  const refusal = rail.getByTestId("chat-notice");
  await expect(refusal).toContainText(
    "the copilot refused this turn: the model proposed an action outside your surface",
  );
  // The refusal is shown, not swallowed: the draft is still there for the person to amend.
  await expect(composer).toHaveValue("do something outside the surface");
});

test("the surface lists what the copilot may propose", async ({ page }) => {
  await asPlatformAdmin(page);
  await page.goto("/copilot");
  await expect(page.getByText("Surface", { exact: true })).toBeVisible();
  await expect(page.locator(".chips .chip").first()).toBeVisible();
});

test("an empty conversation list is stated, not filled with a fixture", async ({ page }) => {
  await page.route("**/api/copilot/conversations**", (route) => {
    const request = route.request();
    const url = new URL(request.url());
    if (request.method() === "GET" && url.pathname === "/api/copilot/conversations") {
      return route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ items: [], next_before: null }),
      });
    }
    return route.fallback();
  });
  await page.goto("/copilot");
  const rail = page.getByTestId("chat-rail");
  await expect(rail).toBeVisible();
  await expect(rail.getByText("No conversations yet. Start one above.")).toBeVisible();
  await expect(rail.locator('[data-testid="chat-conversation"]')).toHaveCount(0);
});

test("a failed conversation list shows the server's refusal", async ({ page }) => {
  await page.route("**/api/copilot/conversations**", (route) => {
    const request = route.request();
    const url = new URL(request.url());
    if (request.method() === "GET" && url.pathname === "/api/copilot/conversations") {
      return route.fulfill({
        status: 500,
        contentType: "application/problem+json",
        body: JSON.stringify({
          type: "internal",
          title: "Internal Server Error",
          status: 500,
          detail: "the conversation list could not be read",
        }),
      });
    }
    return route.fallback();
  });
  await page.goto("/copilot");
  const error = page.getByTestId("chat-list-error");
  await expect(error).toBeVisible();
  await expect(error).toContainText("the conversation list could not be read");
});

test("the copilot screen has no horizontal page scroll at 1280 and 390", async ({ page }) => {
  await asPlatformAdmin(page);
  await page.goto("/copilot");
  await expect(page.getByRole("heading", { name: "Copilot" })).toBeVisible();
  // Measure after the surface has loaded, not while the first fetch is still settling.
  await expect(page.getByText("Surface", { exact: true })).toBeVisible();
  for (const width of [1280, 390]) {
    await page.setViewportSize({ width, height: 900 });
    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    );
    expect(overflow, `width ${width}`).toBeLessThanOrEqual(0);
  }
});
