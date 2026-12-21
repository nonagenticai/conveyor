import { expect, test } from "./fixture";

import { invoke, isDevAuth } from "./helpers";

// A recipe version is immutable and its lifecycle is the gate: `create` lands a draft,
// `activate` makes new runs pin it, `retire` stops that without deleting history. The three
// mutations are ordinary actions, so the ordinary audit log is the trail — this test reads it
// back rather than trusting the screen's notice.
// @verify=console-prod-p3.1
test("create_activate_and_retire_a_recipe", async ({ page, request }) => {
  test.skip(
    !isDevAuth(),
    "the deployed suite does not author tenant content; this is the dev suite's proof",
  );
  test.setTimeout(120_000);
  const stamp = Date.now();
  const key = `e2e_recipe_${stamp}`;
  // The audit read is scoped to this test's own window: the dev tenant keeps earlier runs'
  // rows, and an assertion over the last 50 would pass on a previous session's history.
  const since = new Date(Date.now() - 60_000).toISOString();

  await page.goto("/recipes");
  await expect(page.getByRole("heading", { name: "Prompt recipes" })).toBeVisible();

  await page.getByRole("button", { name: "Create", exact: true }).click();
  await page.getByLabel("Recipe key").fill(key);
  await page.getByLabel("Recipe title").fill(`e2e recipe ${stamp}`);
  await page.getByLabel("Section system text").fill("Answer briefly and cite the process.");
  await page.getByRole("button", { name: "Create draft" }).click();
  await expect(page.getByText(`${key} v1 created as a draft.`)).toBeVisible();
  // The notice is raised before the list+get refetch replaces the previously shown detail;
  // wait for the new draft to be the displayed recipe so Activate cannot target another one.
  await expect(page.getByText(`${key} v1`, { exact: true })).toBeVisible();

  // A fresh draft is the selected version; activating it is the second, separate act.
  await page.getByRole("button", { name: "Activate" }).click();
  await expect(page.getByText("v1 activated.")).toBeVisible();
  await page.getByRole("button", { name: "Retire" }).click();
  await expect(page.getByText("v1 retired; history is kept.")).toBeVisible();

  // The trail the actions wrote, read back through the ordinary audit action.
  const audit = await invoke<{
    items: { action: string; status: string; resource_id: string | null }[];
  }>(request, "audit.list", { since, limit: 50 });
  const ours = audit.items
    .filter((row) => row.action.startsWith("prompt_recipes."))
    .map((row) => row.action);
  expect(ours).toContain("prompt_recipes.create");
  expect(ours).toContain("prompt_recipes.activate");
  expect(ours).toContain("prompt_recipes.retire");
  for (const row of audit.items.filter((row) => row.action.startsWith("prompt_recipes."))) {
    expect(row.status).toBe("ok");
  }

  await expect(page.locator(".problem")).toHaveCount(0);
});
