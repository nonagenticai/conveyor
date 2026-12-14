import { expect, test } from "@playwright/test";

// #2342: the /projects destination — the tenant's delivery projects and one project's home. The
// list reads `GET /api/projects`, the detail `GET /api/projects/{id}`; the empty and failure
// states are the app's own. The console owns the workspace tabs and the deliverables register.

const DEV = process.env.DEV_AUTH_TOKEN ?? "";
const auth = { authorization: `Bearer ${DEV}`, "content-type": "application/json" };

test.describe.configure({ mode: "serial" });

test("a created project is the row the list shows", async ({ page, request }) => {
  test.skip(!DEV, "the walk's write fixture uses the dev transport");
  const title = `walk project ${Date.now()}`;
  const created = await request.post("/api/actions/projects.create/invocations", {
    headers: auth,
    data: { input: { title, project_type_code: "delivery", test_row: true } },
  });
  expect(created.ok(), await created.text()).toBeTruthy();
  const document = await created.json();
  const project = document.output;

  await page.goto("/projects");
  await expect(page.getByRole("heading", { name: "Projects", level: 1 })).toBeVisible();
  const row = page.getByTestId("projects-register").getByRole("row", { name: new RegExp(title) });
  await expect(row).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);

  // The detail route: the project's home and its boards.
  await page.goto(`/projects/${project.id}`);
  await expect(page.getByRole("heading", { name: title, level: 1 })).toBeVisible();
  await expect(page.getByTestId("project-boards")).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("an empty tenant is the app's own message", async ({ page }) => {
  await page.route("**/api/projects?limit=200", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ items: [], next_cursor: null }),
    }),
  );
  await page.goto("/projects");
  await expect(
    page.getByText("No project in this tenant yet. One is created from the Boards index."),
  ).toBeVisible();
});

test("a read failure is the problem panel", async ({ page }) => {
  await page.route("**/api/projects?limit=200", (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({
        title: "Internal Server Error",
        status: 500,
        detail: "the projects read failed",
      }),
    }),
  );
  await page.goto("/projects");
  await expect(page.locator(".problem")).toContainText("the projects read failed");
});
