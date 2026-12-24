import { expect, test } from "@playwright/test";

// conveyor#2965: the /risks route is the console's risk dashboard; the walk route renders the
// disposition that names the console surface, never a second dashboard.
test("the risk route is a web-only disposition", async ({ page }) => {
  await page.goto("/risks");
  await expect(page.getByRole("heading", { name: "Risk management", level: 1 })).toBeVisible();
  const panel = page.getByTestId("risks-planned");
  await expect(panel).toContainText("web-only surface");
  await expect(panel).toContainText("/risks");
  await expect(panel).toContainText("risks.dashboard");
});
