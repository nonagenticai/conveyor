import { expect, test } from "./fixture";

// The palette is the guarantee that "simple" never means "you cannot do the thing": it is
// the same role-filtered manifest the server serves, and the payload is the action's input.
test("⌘K finds an action and invokes it", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "Today" })).toBeVisible();

  await page.keyboard.press("ControlOrMeta+k");
  const palette = page.locator(".palette");
  await expect(palette).toBeVisible();

  await page.locator(".palette-input").fill("tenants.get");
  await palette.getByRole("button", { name: "tenants.get" }).click();
  // The payload textarea is gone: the action opens its describe schema as typed controls.
  const sheet = page.getByTestId("action-sheet");
  await expect(sheet).toBeVisible();
  await expect(sheet.getByRole("heading", { name: "tenants.get" })).toBeVisible();
  await sheet.getByRole("button", { name: "Invoke" }).click();
  await expect(page.locator(".palette-result")).toContainText("ok");

  await page.keyboard.press("Escape");
  await expect(palette).toBeHidden();
});

// @verify=SHELL.1 conveyor#1641 P3: the palette lists the shell's own NAV table, not a second hand-written
// seven-screen list. The five destinations that were missing from NAV are the proof.
test("the palette lists every destination from the shell's NAV table", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "Today" })).toBeVisible();

  await page.keyboard.press("ControlOrMeta+k");
  const palette = page.locator(".palette");
  await expect(palette).toBeVisible();

  for (const label of ["Jobs", "Agents", "Project types", "Validation", "Decisions"]) {
    await expect(palette.getByText(label, { exact: true }).first()).toBeAttached();
  }
  await expect(palette.getByRole("heading", { name: "Portfolio & plan" })).toBeAttached();
  await expect(palette.getByRole("heading", { name: "Operations" })).toBeAttached();

  await page.keyboard.press("Escape");
  await expect(palette).toBeHidden();
});

// @verify=SHELL.2 conveyor#1641 P3: the old `take(24)` is a bounded first page now. The 25th action is listed,
// `Show 100 more` pages further, and the query still reaches a name the page cannot carry.
test("the action list pages past the old 24-row cap", async ({ page }) => {
  await page.goto("/");
  // The action list is the served manifest; wait for the shell's manifest load, as the first
  // test does, or the palette can open before there are actions to page.
  await expect(page.getByRole("heading", { name: "Today" })).toBeVisible();
  await page.keyboard.press("ControlOrMeta+k");
  const palette = page.locator(".palette");
  const actions = palette.getByTestId("palette-action");

  await expect(actions).toHaveCount(50);
  await palette.getByTestId("palette-show-more").click();
  await expect(actions).toHaveCount(150);

  await page.locator(".palette-input").fill("wbs.list");
  await expect(actions).toHaveCount(1);
  await expect(palette.getByRole("button", { name: "wbs.list" })).toBeVisible();

  await page.keyboard.press("Escape");
  await expect(palette).toBeHidden();
});
