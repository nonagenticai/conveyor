import { expect, test } from "@playwright/test";

// #2342: the /outputs destination — the programme's outputs in one register. The rows are the
// server's reads; each source's absent/empty state and a failure are the app's own, never a
// fixture. The console owns the matrix, coverage and review tab; this proves the walk's read.

const DEV = process.env.DEV_AUTH_TOKEN ?? "";
const auth = { authorization: `Bearer ${DEV}`, "content-type": "application/json" };

test.describe.configure({ mode: "serial" });

test("the register lists a document and a model the server holds", async ({ page, request }) => {
  test.skip(!DEV, "the walk's write fixture uses the dev transport");
  const stamp = Date.now();
  const documentTitle = `walk output document ${stamp}`;
  const modelTitle = `walk output model ${stamp}`;

  const composed = await request.post("/api/actions/documents.compose/invocations", {
    headers: auth,
    data: { input: { title: documentTitle, body: "# walk output", category: "evidence" } },
  });
  expect(composed.ok(), await composed.text()).toBeTruthy();
  const modelled = await request.post("/api/actions/models.create/invocations", {
    headers: auth,
    data: {
      input: { title: modelTitle, language: "uml", language_version: "2.5.1" },
    },
  });
  expect(modelled.ok(), await modelled.text()).toBeTruthy();

  await page.goto("/outputs");
  await expect(page.getByRole("heading", { name: "Outputs", level: 1 })).toBeVisible();
  await expect(page.getByTestId("outputs-register")).toContainText(documentTitle);
  await expect(page.getByTestId("outputs-register")).toContainText(modelTitle);
  await expect(page.getByTestId("outputs-register")).toContainText("UML");
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("an empty tenant is the app's own message", async ({ page }) => {
  for (const action of ["documents.list", "models.list", "architecture.artifacts_list"]) {
    await page.route(`**/api/actions/${action}/invocations`, (route) =>
      route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ output: { items: [], next_cursor: null } }),
      }),
    );
  }
  await page.goto("/outputs");
  await expect(
    page.getByText(
      "No output in this tenant yet. One is composed through documents.compose or authored in Architecture.",
    ),
  ).toBeVisible();
});

test("a read failure is the problem panel and the other sources still render", async ({
  page,
}) => {
  await page.route("**/api/actions/documents.list/invocations", (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({
        title: "Internal Server Error",
        status: 500,
        detail: "the outputs read failed",
      }),
    }),
  );
  await page.goto("/outputs");
  await expect(page.locator(".problem")).toContainText("the outputs read failed");
  await expect(page.getByRole("heading", { name: "Outputs", level: 1 })).toBeVisible();
});
