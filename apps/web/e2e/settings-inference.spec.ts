import { expect, test } from "./fixture";

// conveyor#1641 P4: `/settings/inference` was a real route with no spec opening it. The screen
// reads `inference_endpoint.get`; a principal without it sees the named gate, never a blank form.

test("the inference endpoint destination renders the tenant configuration", async ({ page }) => {
  await page.goto("/settings/inference");
  await expect(
    page.getByRole("heading", { name: "Inference endpoint", exact: true }),
  ).toBeVisible();
  await expect(page.getByRole("button", { name: "Save", exact: true })).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});
