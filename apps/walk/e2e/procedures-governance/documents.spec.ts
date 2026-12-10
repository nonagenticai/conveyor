import { expect, test } from "@playwright/test";

// conveyor#1702: the /documents destination — the tenant's document library. The list is the
// server's read; the empty and failure states are the app's own, never a fixture.

const DEV = process.env.DEV_AUTH_TOKEN ?? "";

test.describe.configure({ mode: "serial" });

test("the documents list renders the server's row", async ({ page, request }) => {
  test.skip(!DEV, "the walk's write fixture uses the dev transport");
  const title = `walk document ${Date.now()}`;
  const created = await request.post("/api/actions/documents.compose/invocations", {
    headers: { authorization: `Bearer ${DEV}`, "content-type": "application/json" },
    data: { input: { title, body: "# walk document" } },
  });
  expect(created.ok()).toBeTruthy();
  await page.goto("/documents");
  await expect(page.getByRole("heading", { name: "Documents", level: 1 })).toBeVisible();
  await expect(page.getByTestId("documents-library")).toContainText(title);
});

test("an empty list is the app's own message", async ({ page }) => {
  await page.route("**/api/actions/documents.list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items: [], next_cursor: null } }),
    }),
  );
  await page.goto("/documents");
  await expect(
    page.getByText("No document in this tenant yet. One is composed through documents.compose."),
  ).toBeVisible();
});

test("a read failure is the problem panel", async ({ page }) => {
  await page.route("**/api/actions/documents.list/invocations", (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({
        title: "Internal Server Error",
        status: 500,
        detail: "the documents read failed",
      }),
    }),
  );
  await page.goto("/documents");
  await expect(page.locator(".problem")).toContainText("the documents read failed");
});
