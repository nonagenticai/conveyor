import { expect, test } from "./fixture";

// conveyor#1641 P4: `/project-types` was a real route with no spec opening it. The screen reads
// the tenant's project requests and their promotion path; an empty tenant says so.

test("the project-types destination renders its request read", async ({ page }) => {
  await page.goto("/project-types");
  await expect(page.getByRole("heading", { name: "Project types", exact: true })).toBeVisible();

  const rows = page.locator("table.table tbody tr");
  const empty = page.getByText("No project request in this tenant yet.");
  await expect(rows.first().or(empty)).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});
