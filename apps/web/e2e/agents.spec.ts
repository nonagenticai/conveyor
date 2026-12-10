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

// @verify=AGWIRE.5.1 conveyor#1921 P5: the screen reports use, not only configuration — the
// usage report's runs by outcome, last run, bound tool count and principal are rendered columns.
test("the agents screen reports each agent's use", async ({ page }) => {
  await page.goto("/agents");
  await expect(page.getByRole("heading", { name: "Agents", exact: true })).toBeVisible();

  const rows = page.locator('[data-testid="agents-table"] tbody tr');
  const empty = page.getByText("No capability agents in this tenant yet.");
  await expect(rows.first().or(empty)).toBeVisible();
  if ((await rows.count()) === 0) {
    return;
  }
  const head = page.locator('[data-testid="agents-table"] thead');
  await expect(head).toContainText("Runs (30 d)");
  await expect(head).toContainText("Last run");
  await expect(head).toContainText("Bound tools");
  await expect(head).toContainText("Principal");
  await expect(page.locator('[data-testid="agent-runs"]').first()).toBeVisible();
  await expect(page.locator('[data-testid="agent-tools"]').first()).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});
