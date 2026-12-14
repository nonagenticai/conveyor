import { expect, test } from "./fixture";

// #2377 U2: the autonomy console's Modes screen reads the tenant's domains, capabilities,
// programmes and derived dial state through existing actions. An empty tenant names the
// absence; the screen never renders a static fixture.

test("the modes destination renders the derived dial read", async ({ page }) => {
  await page.goto("/modes");
  await expect(page.getByRole("heading", { name: "Modes", exact: true })).toBeVisible();

  const domains = page.getByTestId("modes-domains");
  const capabilities = page.getByTestId("modes-capabilities");
  await expect(domains).toBeVisible();
  await expect(capabilities).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});
