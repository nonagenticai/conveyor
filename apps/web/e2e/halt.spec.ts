import { expect, test } from "./fixture";

// #2377 U2: the Halt screen exposes the one authority.halt_set control and its audit history.

test("the halt destination renders one control and its history", async ({ page }) => {
  await page.goto("/halt");
  await expect(page.getByRole("heading", { name: "Halt", exact: true })).toBeVisible();

  await expect(page.getByTestId("halt-control")).toBeVisible();
  await expect(page.getByTestId("halt-history")).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});
