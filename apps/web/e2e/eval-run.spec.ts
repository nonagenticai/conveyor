import { expect, test } from "./fixture";

import { invoke } from "./helpers";

// Screen 16 — the eval run tab. The seed's `bug-fix judge` eval carries one completed baseline
// run (six graded cases), and a fresh eval carries none; the run list is the tab's own
// `eval_runs.list` read (`evals.rs::RunsTab`), and its failure is the screen's ErrorPanel.
// `evals.spec.ts` drives the run tab only as part of the report's story; empty and error are
// this tab's own states, asserted here.

test("the seeded eval's completed baseline run renders with its result rows", async ({
  page,
  request,
}) => {
  await page.goto("/evals");
  await expect(page.getByRole("heading", { name: "Evals" })).toBeVisible();
  await page.getByRole("link", { name: "bug-fix judge" }).click();
  await expect(page).toHaveURL(/\/evals\/[0-9a-f-]+\/report/);
  const evalId = page.url().split("/")[4];

  // The row the tab will render is the server's own list, not an assumption about the seed.
  const runs = await invoke<{ items: { id: string; variant: string; status: string }[] }>(
    request,
    "eval_runs.list",
    { eval_id: evalId, limit: 50 },
  );
  const baseline = runs.items.find((row) => row.variant === "baseline");
  if (!baseline) {
    throw new Error("the seeded eval has no baseline run");
  }

  await page.goto(`/evals/${evalId}/runs`);
  await expect(page.getByRole("heading", { name: /bug-fix judge/ })).toBeVisible();

  // The run table prints the variant, mode, status and case count; `baseline` names the
  // seeded run's row (the table does not print the run id).
  const row = page.locator("table.wtbl tbody tr", { hasText: "baseline" });
  await expect(row).toHaveCount(1);
  await expect(row.locator(".pill")).toHaveText(baseline.status);
  await expect(row.locator("td").nth(1)).toHaveText("full");
  await expect(row.locator("td").nth(4)).toHaveText("6");

  // "Results" is the tab's real `eval_results.list`; the baseline run's six rows land under a
  // panel whose header is exactly `Results`.
  await row.getByRole("button", { name: "Results" }).click();
  const resultsPanel = page.locator("section.panel", {
    has: page.locator(".ph span", { hasText: /^Results$/ }),
  });
  await expect(resultsPanel).toHaveCount(1);
  await expect(resultsPanel.locator("tbody tr")).toHaveCount(6);

  await expect(page.locator(".problem")).toHaveCount(0);
});

test("an eval with no run says so instead of drawing a blank runs table", async ({
  page,
  request,
}) => {
  // A fresh eval has no version and no run; `evals.create` is the real action the authoring
  // screen uses. The route says exactly what a run needs (the same shape as eval-report's
  // empty state, on the run tab).
  const created = await invoke<{ id: string }>(request, "evals.create", {
    name: `e2e run empty ${Date.now()}`,
    subject_kind: "completions",
    entry_action: "inference.chat",
  });

  await page.goto(`/evals/${created.id}/runs`);
  await expect(
    page.getByText(
      "No run yet. A run needs both sign-offs and a locked split (see the Sign-off tab).",
    ),
  ).toBeVisible();
  await expect(page.locator("table.wtbl")).toHaveCount(0);
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("a failed run read is the screen's error panel", async ({ page, request }) => {
  // An id from nowhere would fail `evals.get` first, so the failure is injected on the run
  // tab's own read: a real eval resolves, and only `eval_runs.list` answers 503. `evals.rs`'s
  // loader propagates it, and the screen renders the shared ErrorPanel.
  const created = await invoke<{ id: string }>(request, "evals.create", {
    name: `e2e run error ${Date.now()}`,
    subject_kind: "completions",
    entry_action: "inference.chat",
  });

  await page.route("**/api/actions/eval_runs.list/invocations", (route) =>
    route.fulfill({
      status: 503,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "internal",
        title: "Service Unavailable",
        status: 503,
        detail: "the eval run store is unavailable",
      }),
    }),
  );

  await page.goto(`/evals/${created.id}/runs`);
  await expect(page.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(page.locator(".panel.problem")).toContainText(
    "server 503: the eval run store is unavailable",
  );
});
