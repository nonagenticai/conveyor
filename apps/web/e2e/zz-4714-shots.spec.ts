import { expect, test } from "./fixture";
import { invoke } from "./helpers";

// Evidence branch only (conveyor#4714): pictures of the two places where a person gives a project
// its type. The last test fails on purpose, because the workflow keeps the pictures of a red run.
const shot = (page: any, name: string) =>
  page.screenshot({ path: `test-results/shots/${name}.png`, fullPage: true });

test.only("shots: the project page", async ({ page, request }) => {
  const title = `Tool library for our street ${Date.now()}`;
  const created = await invoke<{ id: string }>(request, "projects.draft", { title, test_row: true });
  await page.goto("/projects");
  await expect(page.getByTestId("projects-row").filter({ hasText: title })).toContainText("needs a type", { timeout: 40_000 });
  await shot(page, "1-index");
  await page.goto(`/projects/${created.id}`);
  const save = page.getByTestId("project-type-save");
  await expect(save).toBeDisabled({ timeout: 40_000 });
  await shot(page, "2-project-needs-type");
  await page.getByLabel("Project type").selectOption("delivery");
  await shot(page, "3-type-chosen");
  await save.click();
  const draft = page.getByTestId("project-draft");
  await expect(draft).toBeVisible({ timeout: 30_000 });
  await shot(page, "4-draft-with-type");
  await draft.getByTestId("project-activate").click();
  await expect(draft).toHaveCount(0, { timeout: 30_000 });
  await shot(page, "5-activated");
});

test.only("shots: the question on Approvals", async ({ page, request }) => {
  const title = `Street tools ${Date.now()}`;
  const created = await invoke<{ id: string }>(request, "projects.draft", {
    title,
    description: "I want neighbours to be able to lend each other tools without a long chat thread",
    test_row: true,
  });
  const started = await invoke(request, "projects.activate", { id: created.id }).catch((error) => String(error));
  console.log("activate answered", JSON.stringify(started));
  await page.goto(`/projects/${created.id}`);
  await expect(page.getByTestId("project-waiting")).toBeVisible({ timeout: 40_000 });
  await shot(page, "6-project-waits");
  await page.goto("/approvals");
  const row = page.locator(".approval-row").filter({ hasText: "lend each other tools" });
  await expect(row).toBeVisible({ timeout: 40_000 });
  await row.scrollIntoViewIfNeeded();
  await page.screenshot({ path: "test-results/shots/7-approvals-screen.png" });
  await row.screenshot({ path: "test-results/shots/8-question.png" });
  await row.locator("textarea").fill("1");
  await row.getByRole("button", { name: "Approve" }).click();
  await expect(row).toHaveCount(0, { timeout: 30_000 });
  await page.screenshot({ path: "test-results/shots/9-answered.png" });
  await page.goto(`/projects/${created.id}`);
  await expect(page.getByRole("heading", { name: title }).first()).toBeVisible({ timeout: 40_000 });
  await page.waitForTimeout(3_000);
  await shot(page, "10-project-after-answer");
});

test.only("keeps the pictures: red on purpose", async () => {
  expect(true, "red on purpose, so that the workflow uploads test-results").toBe(false);
});
