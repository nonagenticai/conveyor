// conveyor#2725 — GEMBA-WALK-SPEC §8: an action sheet is a modal dialog (focus capture,
// Escape closes, focus returns to the opener), the shell renders a visible-on-focus skip link
// to #main, and primary controls meet the 44 px target.

import { expect, test } from "./fixture";
import { invoke } from "./helpers";

test("@verify=A11Y1.1 an action sheet is a modal dialog: focus enters, Escape closes, focus returns to the opener", async ({
  page,
  request,
}) => {
  const title = `sheet a11y ${Date.now()}`;
  const composed = await invoke<{ id: string }>(request, "documents.compose", {
    title,
    body: `# ${title}\n\na11y body`,
    publishable: false,
  });
  await page.goto("/documents");
  const row = page.getByTestId("documents-list").locator("tr", { hasText: title });
  await row.getByRole("button", { name: "Open" }).click();
  await expect(page.getByTestId("documents-body")).toContainText("a11y body");

  const opener = page.getByTestId("document-update");
  await opener.click();
  const dialog = page.getByRole("dialog", { name: "documents.update" });
  await expect(dialog).toBeVisible();
  await expect(dialog).toHaveAttribute("aria-modal", "true");
  await expect(dialog.getByRole("heading", { name: "documents.update" })).toBeVisible();
  // Opening moves focus inside the dialog (its host, then its first control).
  await expect
    .poll(async () => dialog.evaluate((node) => node.contains(document.activeElement)))
    .toBe(true);

  await page.keyboard.press("Escape");
  await expect(dialog).toHaveCount(0);
  await expect(opener).toBeFocused();
  // The record the sheet opened from is still shown.
  await expect(page.getByTestId("documents-body")).toContainText("a11y body");
  expect(composed.id).toBeTruthy();
});

test("@verify=A11Y1.2 the skip link is first, visible on focus and moves focus to the main region", async ({
  page,
}) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "Today" })).toBeVisible();

  // The first Tab lands on the skip link; focusing it brings it into the viewport.
  await page.keyboard.press("Tab");
  const skip = page.getByRole("link", { name: "Skip to content" });
  await expect(skip).toBeFocused();
  await expect(skip).toHaveAttribute("href", "#main");
  const box = await skip.boundingBox();
  expect(box).not.toBeNull();
  expect(box!.y).toBeGreaterThanOrEqual(0);
  expect(box!.height).toBeGreaterThanOrEqual(44);

  await page.keyboard.press("Enter");
  await expect(page.locator("#main")).toBeFocused();

  // Primary controls meet the 44 px target at 390 px / 200 % zoom.
  const heights = await page.evaluate(() => {
    const controls = Array.from(
      document.querySelectorAll(".topbar button, .sidebar a.nav-link, .skip-link"),
    ) as HTMLElement[];
    return controls.map((control) => control.getBoundingClientRect().height);
  });
  expect(heights.length).toBeGreaterThan(0);
  for (const height of heights) expect(height).toBeGreaterThanOrEqual(44);
});
