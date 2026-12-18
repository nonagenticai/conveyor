import { expect, test } from "@playwright/test";

// conveyor#2983: the /governance route is the console's governance and compliance screen; the
// walk route renders the disposition that names the console surface, never a second screen.
test("the governance route is a web-only disposition", async ({ page }) => {
  await page.goto("/governance");
  await expect(
    page.getByRole("heading", { name: "Governance & compliance", level: 1 }),
  ).toBeVisible();
  const panel = page.getByTestId("governance-planned");
  await expect(panel).toContainText("web-only surface");
  await expect(panel).toContainText("/governance");
  await expect(panel).toContainText("governance.dashboard");
  await expect(panel).toContainText("compliance.dashboard");
});
