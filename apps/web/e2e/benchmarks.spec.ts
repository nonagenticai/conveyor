import { expect, test, type Page } from "./fixture";

import { isDevAuth } from "./helpers";

const baseURL = process.env.BASE_URL ?? "http://127.0.0.1:8931";

/** Swap the dev cookie. The file's storageState is alice; fr-test is the platform admin. */
async function as(page: Page, login: string) {
  const host = new URL(baseURL).hostname;
  await page.context().addCookies([
    { name: "conveyor_dev", value: login, domain: host, path: "/" },
  ]);
}

// The seeded suite is the embedded verified50 artifact; the five runs are two controls (`gold`
// resolves all eight seeded case rows, `empty` none), a promoted conveyor baseline and two judged
// candidates. S18's conveyor arm is measurable now; the baseline arm is still refused by the
// action, and the screen must say so.
test("the suite and its control runs render; conveyor is offered and baseline is refused", async ({
  page,
}) => {
  // `/evals/benchmarks` must win over the `/evals/:eval_id` route.
  await page.goto("/evals/benchmarks");
  await expect(page.getByRole("heading", { name: "Benchmarks" })).toBeVisible();
  await expect(page.getByText("verified50-v1").first()).toBeVisible();
  await expect(page.getByText("The conveyor arm measures one pinned capability agent; the baseline arm is still refused by the action (409 arm_not_ready).")).toBeVisible();

  const arm = page.getByLabel("Arm");
  await expect(arm.locator('option[value="baseline"]')).toBeDisabled();
  await expect(arm.locator('option[value="conveyor"]')).toBeEnabled();

  // Five runs are listed for the selected suite: two controls, the baseline, two candidates.
  await expect(page.locator("section.panel", { hasText: "Runs" }).locator("tbody tr")).toHaveCount(5);
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("the run detail shows the paired matrix and calls a control comparison what it is", async ({
  page,
}) => {
  await page.goto("/evals/benchmarks");
  await page.getByRole("link", { name: "gold", exact: true }).click();
  await expect(page).toHaveURL(/\/evals\/benchmarks\/run\//);

  await expect(page.locator(".tile", { hasText: "This run" }).locator(".tv")).toHaveText("8 / 8");

  // The suite seeds five runs, so the detail's default neighbour (newest first) is a judged
  // candidate, not the `empty` control. Pin the pair this assertion is about: the seeded
  // `empty` run. Every option label starts with the same short id, so select by its value.
  await page.getByLabel("Compare with").selectOption("0195f4c0-0000-7000-8000-000000000002");
  await expect(page.locator(".tile", { hasText: "Compared run" }).locator(".tv")).toHaveText("0 / 8");

  // The pair is gold vs empty: a valid comparison of two controls, and the screen says so
  // before anyone reads the delta as a subject improvement.
  await expect(page.getByText("Both runs are controls: this is a suite check, not a subject comparison.")).toBeVisible();
  await expect(page.getByRole("heading", { name: "Paired outcomes" })).toBeVisible();

  // The case table joins the two runs on the instance id.
  await expect(page.locator(".panel", { hasText: "Cases" }).locator("tbody tr")).toHaveCount(8);
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("the screen fits a phone without horizontal page scroll", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("/evals/benchmarks");
  await expect(page.getByRole("heading", { name: "Benchmarks" })).toBeVisible();
  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
  expect(overflow).toBeLessThanOrEqual(1);
});

test("a tenant with no suite sees the screen's own empty state", async ({ page }) => {
  // The suite is dev-a tenant content (`migrate --dev-seed` seeds it there only); fr-test's
  // platform tenants hold no suite, so both panels render their Empty and no row is drawn.
  test.skip(!isDevAuth(), "the deployed suite has one principal; fr-test is a dev seed");
  await as(page, "fr-test");
  await page.goto("/evals/benchmarks");
  await expect(page.getByRole("heading", { name: "Benchmarks" })).toBeVisible();
  await expect(
    page.getByText(
      "No benchmark suite in this tenant. The embedded verified50 artifact seeds with `migrate --dev-seed`.",
    ),
  ).toBeVisible();
  await expect(
    page.getByText("No run for this suite yet. Start a gold control to prove it."),
  ).toBeVisible();
  await expect(page.locator("section.panel", { hasText: "Suites" }).locator("tbody tr")).toHaveCount(0);
  await expect(page.locator("section.panel", { hasText: "Runs" }).locator("tbody tr")).toHaveCount(0);
  await expect(page.locator(".problem")).toHaveCount(0);
});

// conveyor#1641 P4: the run detail was only reached by a link click; the route itself is proven
// here by its own URL, so a direct deep link and the suite's link agree.
test("the benchmark run detail is reachable by its own URL", async ({ page }) => {
  await page.goto("/evals/benchmarks");
  await page.getByRole("link", { name: "gold", exact: true }).click();
  await expect(page).toHaveURL(/\/evals\/benchmarks\/run\//);
  const runId = new URL(page.url()).pathname.split("/").filter(Boolean).pop() ?? "";
  expect(runId).not.toBe("");
  await page.goto(`/evals/benchmarks/run/${runId}`);
  await expect(page.locator(".tile", { hasText: "This run" }).locator(".tv")).toHaveText("8 / 8");
  await expect(page.locator(".problem")).toHaveCount(0);
});
