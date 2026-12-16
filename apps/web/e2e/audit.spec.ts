import { expect, test } from "./fixture";

// #2377 U2: the Audit screen reads one row per action invocation and derives the capability,
// effective mode and declared effect from the tenant's existing reads.

test("the audit destination renders its invocation table", async ({ page }) => {
  await page.goto("/audit");
  await expect(page.getByRole("heading", { name: "Audit", exact: true })).toBeVisible();

  await expect(page.getByTestId("audit-invocations")).toBeVisible();
  const rows = page.locator('[data-testid="audit-table"] tbody tr');
  const empty = page.getByText(/No invocation has been recorded/);
  await expect(rows.first().or(empty).or(page.getByText(/audit\.list is not in this role/))).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});
