import { expect, test } from "./fixture";

// conveyor#1641 P4: `/decisions` was a real route with no spec opening it. The screen reads the
// ladder's recorded decisions and the decision policies; each panel says its own Empty.

test("the decisions destination renders the ladder and policy reads", async ({ page }) => {
  await page.goto("/decisions");
  await expect(page.getByRole("heading", { name: "Decisions", exact: true })).toBeVisible();
  await expect(page.getByRole("heading", { name: "Recorded decisions" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "Decision policies" })).toBeVisible();

  const rows = page.locator('[data-testid="decisions-table"] tbody tr');
  const ladderEmpty = page.getByText("No ladder decision in this tenant yet.");
  const policyEmpty = page.getByText("No decision policy in this tenant yet.");
  await expect(rows.first().or(ladderEmpty)).toBeVisible();
  // The policy panel is its own table (or its own Empty); the ladder's rows are not it.
  await expect(
    page.getByTestId("decisions-policies").or(policyEmpty),
  ).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});
