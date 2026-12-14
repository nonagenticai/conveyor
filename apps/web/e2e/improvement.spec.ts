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

// Screen 14 — Improvement. The fixture is two suites in dev-a, nothing route-mocked: the default
// verified50-v1 (two controls, a promoted conveyor baseline and two judged candidates — one
// significant revert, one inconclusive) and verified8-coverage (a baseline that withholds six
// cases and an all-cases candidate the graded view calls unchanged). The facts this spec holds:
//   * a control is shown with its refusal and never plotted against the baseline;
//   * the improvement job's recorded verdict is rendered, and only a significant negative delta
//     counts as a regression (a one-case negative sign is not one);
//   * a candidate that cannot start says why in the API's own words, never a fake run.

// @verify=S18U1.4 — a comparable candidate row shows its recorded verdict.
// @verify=S18U1.5 — the Regressions tile counts only significant baseline-better points.
// @verify=S18U1.6 — the tile names the significance rule.
test("the seeded suite shows its controls, baseline, verdicts and significance-gated regressions", async ({
  page,
}) => {
  await page.goto("/evals/improvement");
  await expect(page.getByRole("heading", { name: "Improvement", exact: true })).toBeVisible();

  // Five seeded runs: two controls, the promoted baseline, and two judged candidates.
  await expect(page.locator("table tbody tr")).toHaveCount(5);
  await expect(page.locator("table tbody")).toContainText("gold");
  await expect(page.locator("table tbody")).toContainText("empty");
  await expect(page.locator("table tbody")).toContainText("8/8");
  await expect(page.locator("table tbody")).toContainText("0/8");

  // The promoted baseline is read from the suite; the two candidates are plotted against it, the
  // controls are refused, and the baseline is not compared with itself.
  await expect(page.locator(".tile", { hasText: "Baseline" }).first()).not.toContainText("none");
  await expect(page.locator(".tile", { hasText: "Comparable" })).toContainText("2/5");

  // The improvement job's verdict is on the row, and its significance rule is stated.
  await expect(page.locator("table tbody")).toContainText("revert");
  await expect(page.locator("table tbody")).toContainText("inconclusive");
  // Only the significant negative delta is a regression: the inconclusive point keeps its
  // "baseline better" sign but is not counted.
  await expect(page.locator(".tile", { hasText: "Regressions" })).toContainText("1");
  await expect(page.locator(".tile", { hasText: "Regressions" })).toContainText(
    "significant (p<0.05), baseline better",
  );

  // A control is never offered as the subject baseline; only the conveyor runs are.
  await expect(page.getByRole("button", { name: "Promote" })).toHaveCount(2);

  // The trend/candidate controls are live controls: the agent list is the tenant's real rows
  // and the start button is enabled. The start path itself refuses in dev with the API's own
  // 503 (the next test), so an inert button here would hide the refusal behind a dead control.
  await expect(page.getByLabel("Capability agent")).toBeEnabled();
  await expect(page.getByRole("button", { name: "Start a candidate" })).toBeEnabled();
  await expect(page.locator(".problem")).toHaveCount(0);
});

// @verify=S18COV.7 — a run whose recorded verdict used the all-cases metric shows that metric, not
// the graded one. The coverage suite's graded view is unchanged (its baseline grades only 2) while
// its all-cases view is a significant keep; the pill follows the recorded verdict.
test("the coverage suite shows an all-cases keep the graded view cannot see", async ({ page }) => {
  await page.goto("/evals/improvement");
  await expect(page.getByRole("heading", { name: "Improvement", exact: true })).toBeVisible();

  // The second seeded suite is selected explicitly; the picker still defaults to verified50-v1.
  await expect(
    page.getByLabel("Suite").locator("option", { hasText: "verified8-coverage" }),
  ).toHaveCount(1);
  await page.getByLabel("Suite").selectOption({ label: "verified8-coverage · 8 cases" });

  // Two runs: the promoted baseline and the judged candidate.
  await expect(page.locator("table tbody tr")).toHaveCount(2);
  // The improvement pill is the recorded verdict, keep.
  await expect(page.locator("table tbody .pill", { hasText: "keep" })).toHaveCount(1);
  // The "vs baseline" cell is labelled with the metric and carries the all-cases numbers: the
  // candidate resolves all eight, the baseline two, with six cases it never attempted. The exact
  // two-sided McNemar p for that split is 0.03125, rendered as 0.031 (never 0.000).
  await expect(page.locator("table tbody")).toContainText("all-cases 8/8 vs 2/8");
  await expect(page.locator("table tbody")).toContainText(
    "a-only 6 · b-only 0 · p 0.031",
  );
  // The baseline row itself is not plotted; the candidate is the only comparable point.
  await expect(page.locator("table tbody")).toContainText("this is the baseline");
  await expect(page.locator(".tile", { hasText: "Comparable" })).toContainText("1/2");
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("a candidate with no sandbox surfaces the API's 503, never a fabricated run", async ({
  page,
}) => {
  await page.goto("/evals/improvement");
  await expect(page.getByRole("heading", { name: "Improvement", exact: true })).toBeVisible();

  // The first active capability agent is a real row from capability_agents.list.
  await page.getByLabel("Capability agent").selectOption({ index: 1 });
  await page.getByRole("button", { name: "Start a candidate" }).click();

  // The refusal is the action's own sentence (503 benchmark_sandbox_not_configured in dev).
  await expect(page.getByText(/SANDBOX_NAMESPACE is unset/)).toBeVisible();
  await expect(page.locator("table tbody tr")).toHaveCount(5);
});

test("a tenant with no suite sees Improvement's own empty state", async ({ page }) => {
  // The suite is dev-a tenant content; fr-test's platform tenants hold none. The trend read is
  // never sent without a suite, so the screen says that too instead of plotting a fake point.
  test.skip(!isDevAuth(), "the deployed suite has one principal; fr-test is a dev seed");
  await as(page, "fr-test");
  await page.goto("/evals/improvement");
  await expect(page.getByRole("heading", { name: "Improvement", exact: true })).toBeVisible();
  await expect(
    page.getByText("No benchmark suite in this tenant. Seeding a suite is `migrate --seed`."),
  ).toBeVisible();
  await expect(
    page.getByText(
      "This suite has no succeeded run yet. Start a control (gold/empty) on the Benchmarks screen, or a candidate below.",
    ),
  ).toBeVisible();
  await expect(page.locator("table tbody tr")).toHaveCount(0);
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("the improvement screen has no horizontal page scroll at 1280 and 390", async ({ page }) => {
  await page.goto("/evals/improvement");
  await expect(page.getByRole("heading", { name: "Improvement", exact: true })).toBeVisible();
  for (const width of [1280, 390]) {
    await page.setViewportSize({ width, height: 900 });
    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    );
    expect(overflow, `width ${width}`).toBeLessThanOrEqual(0);
  }
});
