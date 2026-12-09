import { expect, test } from "./fixture";

// conveyor#1641 P4 / M5T P6: `/settings/inference` was the single-purpose endpoint page. It now
// redirects to `/settings/services`, which carries every registrable service; the old URL must
// never land on a dead end.

test("the retired inference route redirects to the services screen", async ({ page }) => {
  await page.goto("/settings/inference");
  await expect(page.getByRole("heading", { name: "Services", exact: true })).toBeVisible();
  await expect(page).toHaveURL(/\/settings\/services$/);
  await expect(page.locator(".problem")).toHaveCount(0);
});
