import { expect, test } from "@playwright/test";

// conveyor#2122: the /review destination — the cross-project review queue. The read is the
// server's; the empty and failure states are the app's own, never a fixture.

test.describe.configure({ mode: "serial" });

const ITEM = {
  kind: "document",
  project_id: "00000000-0000-0000-0000-000000000001",
  project_name: "Atlas",
  title: "Q4 report",
  created_at: "2026-12-11T00:00:00Z",
  age_seconds: 3600,
  document_id: "00000000-0000-0000-0000-000000000002",
  run_id: null,
  item_id: null,
  stage_id: null,
};

test("the review queue renders the server's rows", async ({ page }) => {
  await page.route("**/api/actions/review.artifacts/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items: [ITEM] } }),
    }),
  );
  await page.goto("/review");
  await expect(page.getByRole("heading", { name: "Review", level: 1 })).toBeVisible();
  await expect(page.getByTestId("review-queue")).toContainText("Atlas");
  await expect(page.getByTestId("review-queue")).toContainText("Q4 report");
});

test("an empty queue is the app's own message", async ({ page }) => {
  await page.route("**/api/actions/review.artifacts/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items: [] } }),
    }),
  );
  await page.goto("/review");
  await expect(
    page.getByText(
      "No artefact is waiting for review. A pending-publish document, a delivery manifest, an open run review or an open annotation puts an item here.",
    ),
  ).toBeVisible();
});

test("a read failure is the problem panel", async ({ page }) => {
  await page.route("**/api/actions/review.artifacts/invocations", (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({
        title: "Internal Server Error",
        status: 500,
        detail: "the review read failed",
      }),
    }),
  );
  await page.goto("/review");
  await expect(page.locator(".problem")).toContainText("the review read failed");
});
