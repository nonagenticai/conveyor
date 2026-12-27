import { expect, test } from "@playwright/test";

// CONTENT WP5 (conveyor#2945): the /content route is the console's content workbench; the walk
// route renders the disposition that names the console surface, never a second workbench.
test("the content route is a web-only disposition", async ({ page }) => {
  await page.goto("/content");
  await expect(page.getByRole("heading", { name: "Content workbench", level: 1 })).toBeVisible();
  const panel = page.getByTestId("content-planned");
  await expect(panel).toContainText("web console surface");
  await expect(panel).toContainText("/content");
  await expect(panel).toContainText("content.page_list");
});
