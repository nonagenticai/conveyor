import { expect, test } from "./fixture";

// @verify=ROUTES.1 conveyor#1641 P4: `/agents` was a real route with no spec opening it. The screen reads
// `capability_agents.list`; a tenant with no agents renders its own Empty, never a fixture.

test("the agents destination renders its read, never a fixture", async ({ page }) => {
  await page.goto("/agents");
  await expect(page.getByRole("heading", { name: "Agents", exact: true })).toBeVisible();

  const rows = page.locator("table.table tbody tr");
  const empty = page.getByText("No capability agents in this tenant yet.");
  await expect(rows.first().or(empty)).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});
