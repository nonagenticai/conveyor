import { expect, test } from "@playwright/test";

// Prompt recipes: the plan gate, the catalogue with its version statuses, the empty tenant and a
// read failure. The walk shows the catalogue; create/activate/retire are the console's writes.

const RECIPE = {
  key: "copilot_system",
  version: 2,
  title: "Copilot system prompt",
  status: "active",
  created_at: "2026-12-04T10:00:00Z",
  updated_at: "2026-12-04T10:05:00Z",
};

const RETIRED = {
  key: "copilot_system",
  version: 1,
  title: "Copilot system prompt",
  status: "retired",
  created_at: "2026-12-03T10:00:00Z",
  updated_at: "2026-12-04T10:05:00Z",
};

function json(route: any, body: unknown) {
  return route.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify({ output: body }) });
}

test("without prompt_recipes.list the screen is the plan gate naming it", async ({ page }) => {
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = await response.json();
    body.actions = (body.actions ?? []).filter((entry: any) => entry.name !== "prompt_recipes.list");
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await page.goto("/recipes");
  await expect(page.getByRole("heading", { name: "Prompt recipes are planned" })).toBeVisible();
  await expect(page.getByText(/prompt_recipes\.list is not in this role's manifest/)).toBeVisible();
});

// The list answer is fixed here: this proves what the screen renders, not the server's catalogue.
test("@verify=PPSUR.2 the catalogue renders its versions and statuses", async ({ page }) => {
  await page.route("**/api/actions/prompt_recipes.list/invocations", (route: any) =>
    json(route, { items: [RECIPE, RETIRED] }),
  );
  await page.goto("/recipes");
  await expect(page.getByRole("heading", { name: "Prompt recipes", level: 1 })).toBeVisible();
  const table = page.getByTestId("prompt-recipes");
  await expect(table).toContainText("copilot_system");
  await expect(table).toContainText("active");
  await expect(table).toContainText("retired");
  await expect(table).toContainText("Copilot system prompt");
});

test("an empty catalogue is the app's own message", async ({ page }) => {
  await page.route("**/api/actions/prompt_recipes.list/invocations", (route: any) =>
    json(route, { items: [] }),
  );
  await page.goto("/recipes");
  await expect(page.getByText("No recipe has been created in this tenant yet.")).toBeVisible();
});

test("a read failure is the problem panel", async ({ page }) => {
  await page.route("**/api/actions/prompt_recipes.list/invocations", (route: any) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ title: "Internal Server Error", status: 500, detail: "the recipes read failed" }),
    }),
  );
  await page.goto("/recipes");
  await expect(page.locator(".problem")).toContainText("the recipes read failed");
});
