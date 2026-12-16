import { expect, test } from "./fixture";

// #2377 U2: the Spend screen reads programme budgets and compares them against the declared
// billing.rollup action. An unavailable roll-up is named, never drawn as zero.

test("the spend destination renders programme budget against the roll-up", async ({ page }) => {
  await page.goto("/spend");
  await expect(page.getByRole("heading", { name: "Spend", exact: true })).toBeVisible();

  await expect(page.getByTestId("spend-programmes")).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});
